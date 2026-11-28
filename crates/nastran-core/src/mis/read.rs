//! Port of `mds/read.f` — read `N` words from a GINO file into `IDATA`.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE READ ( *, *, FILE, IDATA, N, IEORFL, M )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER           FILE, IDATA( 2 )
//!         NAME   = FILE
//!         NWORDS = N
//!         IEOR   = IEORFL
//!         IRETRN = 0
//!         CALL DSGEFL
//!         IF ( IPRVOP .EQ. 0 ) GO TO 10
//!         CALL DSMSG ( 4 )
//! 10      ID = IAND( IBASE( INDCLR ), MASKQ1 )
//!         IF ( ID .NE. IDSEB ) GO TO 30
//!         CALL DBMLBK( LASBLK )
//!         IF ( LASBLK .GT. NBLOCK ) GO TO 20
//!         IRETRN = 1
//!         GO TO 7000
//! 20      CALL DSRDNB
//!         ID = IAND( IBASE( INDCLR ), MASKQ1 )
//! 30      IF ( ID .EQ. IDSRH ) GO TO 50
//!         IF ( ID .EQ. IDSEF ) GO TO 40
//!         CALL DSMSG ( 105 )
//! 40      INDCLR = INDCLR + 1
//!         INDCBP = INDCLR
//!         IRETRN = 1
//!         GO TO 7000
//! 50      IWORDS = IAND( IBASE( INDCLR ), MASKH2 )
//!         IDIFF  = INDCBP - INDCLR
//!         IWORDS = IWORDS - IDIFF
//!         IREQ   = IABS( NWORDS )
//!         IF ( IREQ .GT. IWORDS ) GO TO 80
//!         IF ( NWORDS .LE. 0 ) GO TO 70
//!         L = 1
//!         ILIM = INDCBP + NWORDS - 1
//!         DO 60 K = INDCBP, ILIM
//!         IDATA( L ) = IBASE( K+1 )
//!         L = L + 1
//! 60      CONTINUE
//! 70      INDCBP = INDCBP + IREQ
//!         GO TO 90
//! 80      CALL DSRDMB ( IDATA, M )
//! 90      IF ( IEOR .EQ. 0 ) GO TO 7000
//!         CALL DSSKRC
//! 7000    CALL DSSDCB
//!         IF ( IRETRN .EQ. 2 ) RETURN 2
//!         IF ( IRETRN .EQ. 1 ) RETURN 1
//!         RETURN
//!         END
//! ```
//!
//! The two alternate returns become the `i32` return value: `0` for the
//! plain `RETURN`, `1` for `RETURN 1`, `2` for `RETURN 2`. `IRETRN` is only
//! ever set to `1` in this routine, so `2` is unreachable from `READ`
//! itself; the arm is kept because the source has it.
//!
//! `IDATA` is `INTEGER IDATA(2)` in the source but the copy loop writes
//! `NWORDS` entries, so the port takes a slice and the caller sizes it.
//!
//! The Fortran remains the oracle; `parity/golden/read.txt` is captured
//! from `parity/drivers/read.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// The `COMMON /DSIO/` words `READ` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadState {
    /// `COMMON /DSIO/ MASKQ1` — the top-byte marker mask.
    pub maskq1: i32,
    /// `COMMON /DSIO/ MASKQ2` — the second-byte flag mask.
    pub maskq2: i32,
    /// `COMMON /DSIO/ MASKH2` — the low-half length mask.
    pub maskh2: i32,
    /// `COMMON /DSIO/ IDSRH` — the record-header marker.
    pub idsrh: i32,
    /// `COMMON /DSIO/ IDSRT` — the record-trailer marker.
    pub idsrt: i32,
    /// `COMMON /DSIO/ IDSSB` — the string-begin marker.
    pub idssb: i32,
    /// `COMMON /DSIO/ IDSEF` — the end-of-file marker.
    pub idsef: i32,
    /// `COMMON /DSIO/ IDSEB` — the end-of-block marker.
    pub idseb: i32,
    /// `COMMON /DSIO/ IDSC` — the "first call" interim marker.
    pub idsc: i32,
}

impl ReadState {
    /// The `/DSIO/` image `DSIODD` leaves behind.
    pub fn new() -> Self {
        Self {
            maskq1: 0xFF00_0000_u32 as i32,
            maskq2: 0x00FF_0000,
            maskh2: 0x0000_FFFF,
            idsrh: 0x1100_0000,
            idsrt: 0x7700_0000,
            idssb: 0x2200_0000,
            idsef: 0xEF00_0000_u32 as i32,
            idseb: 0xEB00_0000_u32 as i32,
            idsc: 0x000C_0000,
        }
    }
}

impl Default for ReadState {
    fn default() -> Self {
        Self::new()
    }
}

/// The routines `READ` calls, in source order.
pub trait ReadCalls {
    /// `CALL DSGEFL` — load `/DBM/` from the file-control block of `NAME`.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSMSG ( MSGID )` — report a diagnostic.
    fn dsmsg(&mut self, msgid: i32);
    /// `CALL DBMLBK ( LASBLK )` — last block number allocated to `IFILEX`.
    fn dbmlbk(&mut self, st: &DsiofState) -> i32;
    /// `CALL DSRDNB` — read the next block into the buffer.
    fn dsrdnb(&mut self, st: &mut DsiofState);
    /// `CALL DSRDMB ( IDATA, M )` — read across a block boundary.
    fn dsrdmb(&mut self, st: &mut DsiofState, idata: &mut [i32], m: &mut i32);
    /// `CALL DSSKRC` — resynchronise to the next record header.
    fn dsskrc(&mut self, st: &mut DsiofState);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE READ ( *, *, FILE, IDATA, N, IEORFL, M )`.
///
/// Reads `n` words from the GINO file `file` into `idata`, advancing the
/// buffer pointers. Returns the Fortran alternate-return selector: `0` for
/// the plain `RETURN`, `1` for `RETURN 1`, `2` for `RETURN 2`.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state.
/// * `rs` — the `/DSIO/` words.
/// * `file` — the `FILE` argument, the dataset name.
/// * `idata` — the `IDATA` output array.
/// * `n` — the `N` argument, the word count (may be negative).
/// * `ieorfl` — the `IEORFL` argument, the resync flag.
/// * `m` — the `M` argument, set by `DSRDMB`.
/// * `calls` — the callees, supplied by the caller.
///
/// The statements are in the exact source order of `mds/read.f`.
pub fn read<S: ReadCalls>(
    st: &mut DsiofState,
    rs: &ReadState,
    file: i32,
    idata: &mut [i32],
    n: i32,
    ieorfl: i32,
    m: &mut i32,
    calls: &mut S,
) -> i32 {
    // NAME = FILE
    st.name = file;
    // NWORDS = N
    let nwords = n;
    // IEOR = IEORFL
    let ieor = ieorfl;
    // IRETRN = 0
    let mut iretrn = 0;
    // CALL DSGEFL
    calls.dsgefl(st);
    // IF ( IPRVOP .EQ. 0 ) GO TO 10
    if st.iprvop != 0 {
        // CALL DSMSG ( 4 )
        calls.dsmsg(4);
    }

    // 10 ID = IAND( IBASE( INDCLR ), MASKQ1 )
    let mut id = st.ibase(st.indclr) & rs.maskq1;
    // IF ( ID .NE. IDSEB ) GO TO 30
    if id == rs.idseb {
        // CALL DBMLBK( LASBLK )
        let lasblk = calls.dbmlbk(st);
        // IF ( LASBLK .GT. NBLOCK ) GO TO 20
        if lasblk > st.nblock {
            // 20 CALL DSRDNB
            calls.dsrdnb(st);
            // ID = IAND( IBASE( INDCLR ), MASKQ1 )
            id = st.ibase(st.indclr) & rs.maskq1;
        } else {
            // IRETRN = 1
            iretrn = 1;
            // GO TO 7000
            return finish(st, rs, iretrn, ieor, calls);
        }
    }

    // 30 IF ( ID .EQ. IDSRH ) GO TO 50
    if id != rs.idsrh {
        // IF ( ID .EQ. IDSEF ) GO TO 40
        if id != rs.idsef {
            // CALL DSMSG ( 105 )
            calls.dsmsg(105);
        }
        // 40 INDCLR = INDCLR + 1
        st.indclr += 1;
        // INDCBP = INDCLR
        st.indcbp = st.indclr;
        // IRETRN = 1
        iretrn = 1;
        // GO TO 7000
        return finish(st, rs, iretrn, ieor, calls);
    }

    // 50 IWORDS = IAND( IBASE( INDCLR ), MASKH2 )
    let mut iwords = st.ibase(st.indclr) & rs.maskh2;
    // IDIFF = INDCBP - INDCLR
    let idiff = st.indcbp - st.indclr;
    // IWORDS = IWORDS - IDIFF
    iwords -= idiff;
    // IREQ = IABS( NWORDS )
    let ireq = nwords.abs();
    // IF ( IREQ .GT. IWORDS ) GO TO 80
    if ireq > iwords {
        // 80 CALL DSRDMB ( IDATA, M )
        calls.dsrdmb(st, idata, m);
    } else {
        // IF ( NWORDS .LE. 0 ) GO TO 70
        if nwords > 0 {
            // L = 1
            let mut l = 0_usize;
            // ILIM = INDCBP + NWORDS - 1
            let ilim = st.indcbp + nwords - 1;
            // DO 60 K = INDCBP, ILIM
            for k in st.indcbp..=ilim {
                // IDATA( L ) = IBASE( K+1 )
                idata[l] = st.ibase(k + 1);
                // L = L + 1
                l += 1;
            }
        }
        // 70 INDCBP = INDCBP + IREQ
        st.indcbp += ireq;
    }

    // 90 IF ( IEOR .EQ. 0 ) GO TO 7000
    if ieor != 0 {
        // CALL DSSKRC
        calls.dsskrc(st);
    }

    finish(st, rs, iretrn, ieor, calls)
}

/// The `7000` tail: `CALL DSSDCB` then the alternate-return dispatch.
fn finish<S: ReadCalls>(
    st: &mut DsiofState,
    _rs: &ReadState,
    iretrn: i32,
    _ieor: i32,
    calls: &mut S,
) -> i32 {
    // 7000 CALL DSSDCB
    calls.dssdcb(st);
    // IF ( IRETRN .EQ. 2 ) RETURN 2
    if iretrn == 2 {
        return 2;
    }
    // IF ( IRETRN .EQ. 1 ) RETURN 1
    if iretrn == 1 {
        return 1;
    }
    // RETURN
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `DSGEFL` / `DSMSG` / `DBMLBK` / `DSRDNB` / `DSRDMB` stubs from
    /// `parity/drivers/read.f`, plus the real `DSSKRC` and `DSSDCB`.
    struct DriverCalls {
        gebas: i32,
        gecbp: i32,
        gecir: i32,
        gefil: i32,
        geblk: i32,
        gelas: i32,
        nmsg: i32,
        nrdnb: i32,
        nrdmb: i32,
    }

    impl DriverCalls {
        fn new(gebas: i32, gecbp: i32, gecir: i32) -> Self {
            Self {
                gebas,
                gecbp,
                gecir,
                gefil: 1,
                geblk: 1,
                gelas: 1,
                nmsg: 0,
                nrdnb: 0,
                nrdmb: 0,
            }
        }
    }

    impl ReadCalls for DriverCalls {
        fn dsgefl(&mut self, st: &mut DsiofState) {
            st.ifilex = self.gefil;
            st.indbas = self.gebas;
            st.indcbp = self.gecbp;
            st.indclr = self.gecir;
            st.nblock = self.geblk;
            st.lasnam = st.name;
        }

        fn dsmsg(&mut self, _msgid: i32) {
            self.nmsg += 1;
        }

        fn dbmlbk(&mut self, _st: &DsiofState) -> i32 {
            self.gelas
        }

        fn dsrdnb(&mut self, st: &mut DsiofState) {
            // The real mds/dsrdnb.f body, with DBMMGR(5) reduced to the one
            // FCB(4,IFILEX) read READ depends on. The stub also plants the
            // next record header so the driver's case 2 reaches the copy arm.
            self.nrdnb += 1;
            st.nblock = st.fcb(4, st.ifilex);
            st.indclr = st.indbas + 5;
            st.indcbp = st.indclr;
            let _lcw = st.ibase(st.indbas + 4);
            let _iblk = st.ibase(st.indbas + 3);
            st.set_ibase(st.indclr, 0x1100_0000 + 2);
        }

        fn dsrdmb(&mut self, _st: &mut DsiofState, _idata: &mut [i32], m: &mut i32) {
            self.nrdmb += 1;
            *m = 1;
        }

        fn dsskrc(&mut self, st: &mut DsiofState) {
            // The real mds/dsskrc.f body. DSSKRC is a separate module and is
            // not part of this ticket, so its statements are inlined here
            // rather than called through a port.
            let rs = ReadState::new();
            loop {
                let id = st.ibase(st.indclr) & rs.maskq1;
                if id == rs.idsrh || id == rs.idssb {
                    break;
                }
                if id == rs.idsef {
                    st.indclr += 1;
                    st.indcbp = st.indclr;
                    return;
                }
                if id != rs.idseb {
                    self.nmsg += 1;
                }
                self.dsrdnb(st);
            }
            let len = st.ibase(st.indclr) & rs.maskh2;
            let iclr = st.indclr + len + 1;
            let id = st.ibase(iclr) & rs.maskq1;
            if id != rs.idsrt {
                self.nmsg += 1;
            }
            let iflg = st.ibase(iclr) & rs.maskq2;
            if iflg != rs.idsc {
                self.dsrdnb(st);
                return;
            }
            st.indclr = iclr + 1;
            st.indcbp = st.indclr;
        }

        fn dssdcb(&mut self, st: &mut DsiofState) {
            crate::mis::dssdcb::dssdcb(st);
        }
    }

    /// `Z8.8` of a 32-bit word, as gfortran prints it.
    fn z8(v: i32) -> String {
        format!("{:08X}", v as u32)
    }

    #[test]
    fn read_parity() {
        let golden = include_str!("../../../../parity/golden/read.txt");
        let mut out = String::new();

        for case in 1..=8 {
            let mut st = DsiofState::new();
            let rs = ReadState::new();
            // IDATA is INTEGER IDATA(2) in the source but the copy loop
            // writes NWORDS entries; the driver sizes it 3 so the overrun
            // is contained, and only the first two are printed.
            let mut idata = [0_i32; 3];
            let mut m = 0_i32;

            st.ifilex = 1;
            st.nblock = 1;
            st.iprvop = 0;

            let mut calls = DriverCalls::new(201, 206, 206);

            let file = 300;
            let mut n = 3;
            let mut ieorfl = 0;

            st.set_ibase(207, 111);
            st.set_ibase(208, 222);
            st.set_ibase(209, 333);

            match case {
                1 => {
                    st.iprvop = 1;
                    st.set_ibase(206, rs.idsrh + 3);
                }
                2 => {
                    st.set_ibase(206, rs.idseb);
                    calls.gelas = 5;
                    n = 2;
                }
                3 => {
                    st.set_ibase(206, rs.idseb);
                    calls.gelas = 1;
                }
                4 => {
                    st.set_ibase(206, rs.idsef);
                }
                5 => {
                    st.set_ibase(206, 0x5500_0000);
                }
                6 => {
                    st.set_ibase(206, rs.idsrh + 2);
                    n = 5;
                }
                7 => {
                    st.set_ibase(206, rs.idsrh + 2);
                    n = 0;
                }
                8 => {
                    st.set_ibase(206, rs.idsrh + 2);
                    n = 2;
                    ieorfl = 1;
                    st.set_ibase(209, rs.idsrt + rs.idsc);
                }
                _ => unreachable!(),
            }

            let iret = read(
                &mut st,
                &rs,
                file,
                &mut idata,
                n,
                ieorfl,
                &mut m,
                &mut calls,
            );

            out.push_str(&format!(
                "CASE{:2} {:8}{:8}{:8}{:8}{:8}\n",
                case, iret, st.indclr, st.indcbp, st.nblock, st.ifilex
            ));
            out.push_str(&format!(
                "CNT {:8}{:8}{:8}{:8}\n",
                calls.nmsg, calls.nrdnb, calls.nrdmb, m
            ));
            out.push_str(&format!("DAT {:8}{:8}\n", idata[0], idata[1]));
            out.push_str("IB  ");
            for i in 201..=215 {
                out.push_str(&format!(" {}", z8(st.ibase(i))));
            }
            out.push('\n');
        }

        assert_eq!(out, golden, "READ output differs from Fortran golden");
    }
}
