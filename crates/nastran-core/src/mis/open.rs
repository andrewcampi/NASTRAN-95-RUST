//! Port of `mds/open.f` — the intermediary to entry point `QOPEN` in GINO.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE OPEN(*,NAMFIL,BUFF,OP)
//!       INTEGER BUFF(1), OP, XOP, XNAME
//!       COMMON /SYSTEM/ ISYSTM(157)
//!       INCLUDE 'DSIOF.COM'
//!       DATA INIT / 0 /
//!       IF ( INIT .NE. 0 ) GO TO 5
//!       CALL DSIODD
//!       INIT = 1
//!    5  CONTINUE
//!       XNAME = NAMFIL
//!       IFILEX = 0
//!       CALL GETURN( XNAME )
//!       IF(IFILEX.EQ.0)RETURN 1
//!    10 IF( OP.EQ.1 .OR. OP.EQ.3 ) GO TO 80
//!       IF( NBLOCK+NLR .GT. 7 ) GO TO 12
//!    11 IF( OP .EQ. -2 ) RETURN
//!       GO TO 80
//!    12 IF( IPRVOP .EQ. 0 ) GO TO 11
//!       CALL QOPEN(*88,NAMFIL,BUFF,3)
//!       CALL EOF( NAMFIL )
//!       XOP = 2
//!       IF( OP .EQ. -2 ) XOP = 1
//!       CALL CLOSE( NAMFIL, XOP )
//!       IF( OP .EQ. -2 ) RETURN
//!       LASNAM = 0
//!       CALL GETURN( NAMFIL )
//!       CALL QOPEN(*88,NAMFIL,BUFF,OP)
//!       IF( OP .EQ. 2 ) CALL BCKREC( NAMFIL )
//!       RETURN
//!    80 CALL QOPEN(*88,NAMFIL,BUFF,OP)
//!       IF ( OP .NE. 1 ) GO TO 70
//!       FCB( 16, IFILEX ) = 0
//!       FCB( 17, IFILEX ) = 0
//!    70 CONTINUE
//!       RETURN
//!    88 RETURN 1
//!       END
//! ```
//!
//! The alternate return becomes the `i32` return value: `0` for the plain
//! `RETURN`, `1` for `RETURN 1`. `QOPEN`'s own alternate return is folded
//! into the `OpenCalls::qopen` result, which is `true` when `QOPEN` took its
//! `*88` arm.
//!
//! The `DATA INIT / 0 /` first-call flag is modelled by
//! [`OpenState::init`], which the caller owns so the `DSIODD` call happens
//! exactly once per program, as in the Fortran.
//!
//! The Fortran remains the oracle; `parity/golden/open.txt` is captured from
//! `parity/drivers/open.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// The `COMMON /DSIO/` words `OPEN` reads, plus the `DATA INIT` flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenState {
    /// `COMMON /DSIO/ NLR` — the number of logical records in the buffer.
    pub nlr: i32,
    /// `DATA INIT / 0 /` — the first-call flag for `DSIODD`.
    pub init: i32,
}

impl OpenState {
    /// A state with `NLR` zeroed and the first-call flag clear.
    pub fn new() -> Self {
        Self { nlr: 0, init: 0 }
    }
}

impl Default for OpenState {
    fn default() -> Self {
        Self::new()
    }
}

/// The routines `OPEN` calls, in source order.
pub trait OpenCalls {
    /// `CALL DSIODD` — initialise the `/DSIO/` markers and masks.
    fn dsiodd(&mut self, st: &mut DsiofState);
    /// `CALL GETURN( XNAME )` — resolve a dataset name to an `FCB` column.
    /// Returns the `IFILEX` the Fortran leaves in `/DBM/`.
    fn geturn(&mut self, st: &mut DsiofState, xname: i32) -> i32;
    /// `CALL QOPEN( *88, NAMFIL, BUFF, IOP )` — the real open. Returns
    /// `true` when `QOPEN` took its `*88` alternate return.
    fn qopen(&mut self, st: &mut DsiofState, namfil: i32, buff: &mut [i32], iop: i32) -> bool;
    /// `CALL EOF( NAMFIL )` — write an end-of-file record.
    fn eof(&mut self, namfil: i32);
    /// `CALL CLOSE( FILE, IOP )` — close the dataset.
    fn close(&mut self, file: i32, iop: i32);
    /// `CALL BCKREC( NAMFIL )` — back up one record.
    fn bckrec(&mut self, namfil: i32);
}

/// Port of `SUBROUTINE OPEN(*,NAMFIL,BUFF,OP)`.
///
/// Ensures that data blocks written and closed off the load point have an
/// end-of-file before they are read, then opens according to `op`.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state.
/// * `os` — the `/DSIO/` words and the `DATA INIT` flag.
/// * `namfil` — the `NAMFIL` argument, the dataset name.
/// * `buff` — the `BUFF` argument, the caller's buffer.
/// * `op` — the `OP` argument, the open mode.
/// * `calls` — the callees, supplied by the caller.
///
/// Returns the Fortran alternate-return selector: `0` for the plain
/// `RETURN`, `1` for `RETURN 1`.
pub fn open<S: OpenCalls>(
    st: &mut DsiofState,
    os: &mut OpenState,
    namfil: i32,
    buff: &mut [i32],
    op: i32,
    calls: &mut S,
) -> i32 {
    // IF ( INIT .NE. 0 ) GO TO 5
    if os.init == 0 {
        // CALL DSIODD
        calls.dsiodd(st);
        // INIT = 1
        os.init = 1;
    }

    // 5  CONTINUE
    // XNAME = NAMFIL
    let xname = namfil;
    // IFILEX = 0
    st.ifilex = 0;
    // CALL GETURN( XNAME )
    st.ifilex = calls.geturn(st, xname);
    // IF(IFILEX.EQ.0)RETURN 1
    if st.ifilex == 0 {
        return 1;
    }

    // 10 IF( OP.EQ.1 .OR. OP.EQ.3 ) GO TO 80
    if op != 1 && op != 3 {
        // IF( NBLOCK+NLR .GT. 7 ) GO TO 12
        if st.nblock + os.nlr <= 7 {
            // 11 IF( OP .EQ. -2 ) RETURN
            if op == -2 {
                return 0;
            }
            // GO TO 80
            return normal_open(st, os, namfil, buff, op, calls);
        }

        // 12 IF( IPRVOP .EQ. 0 ) GO TO 11
        if st.iprvop == 0 {
            // 11 IF( OP .EQ. -2 ) RETURN
            if op == -2 {
                return 0;
            }
            // GO TO 80
            return normal_open(st, os, namfil, buff, op, calls);
        }

        // The data block was previously opened to write and is now off the
        // load point. Write an end-of-file. If a special call, return.
        //
        // CALL QOPEN(*88,NAMFIL,BUFF,3)
        if calls.qopen(st, namfil, buff, 3) {
            // 88 RETURN 1
            return 1;
        }
        // CALL EOF( NAMFIL )
        calls.eof(namfil);
        // XOP = 2
        let mut xop = 2;
        // IF( OP .EQ. -2 ) XOP = 1
        if op == -2 {
            xop = 1;
        }
        // CALL CLOSE( NAMFIL, XOP )
        calls.close(namfil, xop);
        // IF( OP .EQ. -2 ) RETURN
        if op == -2 {
            return 0;
        }

        // Now open according to OP. If necessary, position prior to EOF.
        //
        // LASNAM = 0
        st.lasnam = 0;
        // CALL GETURN( NAMFIL )
        st.ifilex = calls.geturn(st, namfil);
        // CALL QOPEN(*88,NAMFIL,BUFF,OP)
        if calls.qopen(st, namfil, buff, op) {
            // 88 RETURN 1
            return 1;
        }
        // IF( OP .EQ. 2 ) CALL BCKREC( NAMFIL )
        if op == 2 {
            calls.bckrec(namfil);
        }
        // RETURN
        return 0;
    }

    // 80 CALL QOPEN(*88,NAMFIL,BUFF,OP)
    normal_open(st, os, namfil, buff, op, calls)
}

/// The `80` arm: the normal open call, plus the `NCL93007` string/term
/// counter reset when the file is opened for write.
fn normal_open<S: OpenCalls>(
    st: &mut DsiofState,
    _os: &mut OpenState,
    namfil: i32,
    buff: &mut [i32],
    op: i32,
    calls: &mut S,
) -> i32 {
    // 80 CALL QOPEN(*88,NAMFIL,BUFF,OP)
    if calls.qopen(st, namfil, buff, op) {
        // 88 RETURN 1
        return 1;
    }
    // Set the count for the total number of strings and terms to zero if
    // the file is being opened for write.
    //
    // IF ( OP .NE. 1 ) GO TO 70
    if op == 1 {
        // FCB( 16, IFILEX ) = 0
        st.set_fcb(16, st.ifilex, 0);
        // FCB( 17, IFILEX ) = 0
        st.set_fcb(17, st.ifilex, 0);
    }
    // 70 CONTINUE
    // RETURN
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `DSIODD` / `GETURN` / `QOPEN` / `EOF` / `CLOSE` / `BCKREC` stubs
    /// from `parity/drivers/open.f`.
    struct DriverCalls {
        fail: bool,
        nget: i32,
        nqop: i32,
        neof: i32,
        ncls: i32,
        nbck: i32,
        qop: [[i32; 4]; 8],
        qn: usize,
        clop: [i32; 8],
        cln: usize,
    }

    impl DriverCalls {
        fn new(fail: bool) -> Self {
            Self {
                fail,
                nget: 0,
                nqop: 0,
                neof: 0,
                ncls: 0,
                nbck: 0,
                qop: [[0; 4]; 8],
                qn: 0,
                clop: [0; 8],
                cln: 0,
            }
        }
    }

    impl OpenCalls for DriverCalls {
        fn dsiodd(&mut self, _st: &mut DsiofState) {}

        fn geturn(&mut self, _st: &mut DsiofState, _xname: i32) -> i32 {
            self.nget += 1;
            if self.fail {
                0
            } else {
                1
            }
        }

        fn qopen(
            &mut self,
            st: &mut DsiofState,
            namfil: i32,
            _buff: &mut [i32],
            iop: i32,
        ) -> bool {
            self.nqop += 1;
            if self.qn < 8 {
                self.qop[self.qn] = [namfil, iop, st.ifilex, st.nblock];
                self.qn += 1;
            }
            false
        }

        fn eof(&mut self, _namfil: i32) {
            self.neof += 1;
        }

        fn close(&mut self, _file: i32, iop: i32) {
            self.ncls += 1;
            if self.cln < 8 {
                self.clop[self.cln] = iop;
                self.cln += 1;
            }
        }

        fn bckrec(&mut self, _namfil: i32) {
            self.nbck += 1;
        }
    }

    #[test]
    fn open_parity() {
        let golden = include_str!("../../../../parity/golden/open.txt");
        let mut out = String::new();

        for case in 1..=9 {
            let mut st = DsiofState::new();
            let mut os = OpenState::new();
            let mut buff = [0_i32; 10];

            st.ifilex = 0;
            st.nblock = 1;
            st.iprvop = 0;
            st.lasnam = 0;
            st.set_fcb(16, 1, 41);
            st.set_fcb(17, 1, 42);

            let namfil = 300;

            let (op, fail) = match case {
                1 => (1, true),
                2 => (1, false),
                3 => (3, false),
                4 => {
                    st.nblock = 3;
                    os.nlr = 4;
                    (0, false)
                }
                5 => {
                    st.nblock = 3;
                    os.nlr = 4;
                    (-2, false)
                }
                6 => {
                    st.nblock = 5;
                    os.nlr = 4;
                    st.iprvop = 0;
                    (0, false)
                }
                7 => {
                    st.nblock = 5;
                    os.nlr = 4;
                    st.iprvop = 1;
                    (0, false)
                }
                8 => {
                    st.nblock = 5;
                    os.nlr = 4;
                    st.iprvop = 1;
                    (-2, false)
                }
                9 => {
                    st.nblock = 5;
                    os.nlr = 4;
                    st.iprvop = 1;
                    (2, false)
                }
                _ => unreachable!(),
            };

            let mut calls = DriverCalls::new(fail);
            let iret = open(&mut st, &mut os, namfil, &mut buff, op, &mut calls);

            out.push_str(&format!(
                "CASE{:2} {:8}{:8}{:8}{:8}{:8}{:8}\n",
                case, iret, st.ifilex, st.nblock, os.nlr, st.iprvop, st.lasnam
            ));
            out.push_str(&format!(
                "CNT {:8}{:8}{:8}{:8}{:8}\n",
                calls.nget, calls.nqop, calls.neof, calls.ncls, calls.nbck
            ));
            out.push_str(&format!(
                "FCB {:8}{:8}\n",
                st.fcb(16, 1),
                st.fcb(17, 1)
            ));
            out.push_str("QOP ");
            for j in 0..8 {
                for i in 0..4 {
                    out.push_str(&format!("{:8}", calls.qop[j][i]));
                }
            }
            out.push('\n');
            out.push_str("CLO ");
            for j in 0..8 {
                out.push_str(&format!("{:8}", calls.clop[j]));
            }
            out.push('\n');
        }

        assert_eq!(out, golden, "OPEN output differs from Fortran golden");
    }
}
