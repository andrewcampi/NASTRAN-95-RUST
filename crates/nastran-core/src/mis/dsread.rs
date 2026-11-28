//! Port of `mds/dsread.f` — read one direct-access record.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSREAD ( IUNIT, BUFF, LEN, IREC )
//!       INTEGER           BUFF( LEN )
//!       COMMON / SYSTEM / SYSBUF, IWR
//!       INCLUDE          'DSIOF.COM'
//!       IF ( IREC  .LT. 0 ) GO TO 701
//!       ISTAT=0
//!       READ ( IUNIT, REC=IREC, ERR=702, IOSTAT=ISTAT ) BUFF
//!       IF ( ISTAT .EQ. 0 ) GO TO 777
//!       IOERR = ISTAT
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//! 701   WRITE ( IWR, 901 ) IUNIT, IREC, MDSNAM( IUNIT )
//! 901   FORMAT(//' ERROR IN DSREAD-BAD REC NO., UNIT=',I4,' REC=',I4
//!      &,      /,' FILE NAME=',A72)
//!       ICCERR = 0
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//!       GO TO 777
//! 702   WRITE( IWR, 902 ) IUNIT, IREC, ISTAT, MDSNAM( IUNIT )
//! 902   FORMAT(//', ERROR ENCOUNTERED IN DSREAD, UNIT=',I5,' RECORD='
//!      &, I5,' STATUS=',I9,/' DSNAME=',A72 )
//!       ICCERR = ISTAT
//!       CALL DSMSG( 101 )
//!       CALL MESAGE( -61, 0, 0 )
//!       GO TO 777
//! 777   CONTINUE
//!       NUMREA = NUMREA + 1
//!       RETURN
//!       END
//! ```
//!
//! Quirks the port has to preserve exactly:
//!
//! * The `701` arm **does** have a `GO TO 777`, unlike `DSWRIT`'s, so a bad
//!   record number emits only the `901` message.
//! * The `ISTAT .NE. 0` arm has no `GO TO` before `701`, so it falls through
//!   and emits the `901` message as well. With `ERR=702` present that arm is
//!   unreachable in practice, but the port keeps it.
//! * `MDSNAM( IUNIT )` is indexed by the *unit* number.
//! * `ICCERR` is a plain local here — not a dummy argument and not a
//!   `/DSIO/` word — so both of its assignments are dead. The port drops it
//!   and says so rather than inventing an observable.
//!
//! `NUMREA` is bumped on every path.
//!
//! The Fortran remains the oracle; `parity/golden/dsread.txt` is captured
//! from `parity/drivers/dsread.f` built against the pinned baseline.

/// The `/SYSTEM/`, `/DSIO/` and `/DSNAME/` words `DSREAD` reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsreadState {
    /// `IWR` from `/SYSTEM/`: the unit the error messages are written to.
    pub iwr: i32,
    /// `IOERR` from `/DSIO/`: set on the `ISTAT .NE. 0` arm.
    pub ioerr: i32,
    /// `NUMREA` from `/DBM/`: the number of `DSREAD` calls so far.
    pub numrea: i32,
    /// `MDSNAM(MAXFCB)` from `/DSNAME/`, 0-based on the unit number.
    pub mdsnam: Vec<String>,
}

impl DsreadState {
    /// A zeroed state.
    pub fn new() -> Self {
        Self {
            iwr: 0,
            ioerr: 0,
            numrea: 0,
            mdsnam: vec![String::new(); crate::mis::dsrlse::MAXFCB],
        }
    }

    /// `MDSNAM(IUNIT)`, blank padded to 80 characters.
    pub fn mdsnam(&self, iunit: i32) -> String {
        let mut s = self.mdsnam[iunit as usize - 1].clone();
        while s.chars().count() < 80 {
            s.push(' ');
        }
        s
    }
}

impl Default for DsreadState {
    fn default() -> Self {
        Self::new()
    }
}

/// The external entry points `DSREAD` calls.
pub trait DsreadHost {
    /// `READ ( IUNIT, REC=IREC, IOSTAT=ISTAT, ERR=702 ) BUFF`.
    ///
    /// Returns the `IOSTAT` the runtime reported and the record it read.
    /// `0` means the record was read.
    fn read_direct(&mut self, iunit: i32, irec: i32, len: usize) -> (i32, Vec<i32>);
    /// `WRITE ( IWR, ... )`: the error text, in the order the Fortran
    /// writes it.
    fn write_iwr(&mut self, text: &str);
    /// `CALL DSMSG ( IMSG )`.
    fn dsmsg(&mut self, imsg: i32);
    /// `CALL MESAGE ( NO, PARM, NAME )`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// What `DSREAD` produced.
///
/// `BUFF` is an in/out dummy argument, so it is not part of the result: the
/// `701` arm never touches it and the caller's contents must survive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsreadResult {
    /// `NUMREA` after the call.
    pub numrea: i32,
    /// The text written to `IWR`, or `""` on success.
    pub text: String,
}

/// Fortran `Iw` edit descriptor: right-justified in `w` columns, and the
/// whole number when it does not fit.
fn i_fmt(v: i32, w: usize) -> String {
    let s = v.to_string();
    if s.len() >= w {
        s
    } else {
        format!("{}{}", " ".repeat(w - s.len()), s)
    }
}

/// Fortran `A72`: the first 72 characters, blank padded.
fn a72(s: &str) -> String {
    let mut out: String = s.chars().take(72).collect();
    while out.chars().count() < 72 {
        out.push(' ');
    }
    out
}

/// Port of `SUBROUTINE DSREAD`.
///
/// The control flow is the Fortran's, including the `ERR=702` branch: an
/// I/O error jumps straight to `702`, so the `IF ( ISTAT .EQ. 0 )` fall-
/// through arm (`IOERR = ISTAT`, `DSMSG`, `MESAGE`, then into `701`) is
/// unreachable in practice. The port keeps `IOERR` untouched on that path,
/// which is what the golden shows.
pub fn dsread(
    state: &mut DsreadState,
    host: &mut dyn DsreadHost,
    iunit: i32,
    buff: &mut [i32],
    irec: i32,
) -> DsreadResult {
    let mut text = String::new();
    let len = buff.len();

    // IF ( IREC .LT. 0 ) GO TO 701
    if irec >= 0 {
        // ISTAT=0
        // READ ( IUNIT, REC=IREC, ERR=702, IOSTAT=ISTAT ) BUFF
        let (istat, data) = host.read_direct(iunit, irec, len);
        buff.copy_from_slice(&data);

        if istat == 0 {
            // IF ( ISTAT .EQ. 0 ) GO TO 777
            state.numrea += 1;
            return DsreadResult {
                numrea: state.numrea,
                text,
            };
        }

        // ERR=702: the runtime branches here on any I/O error, so the
        // `IOERR = ISTAT` arm between the READ and 701 never runs.
        let msg = format!(
            "\n\n, ERROR ENCOUNTERED IN DSREAD, UNIT={} RECORD={} STATUS={}\n DSNAME={}\n",
            i_fmt(iunit, 5),
            i_fmt(irec, 5),
            i_fmt(istat, 9),
            a72(&state.mdsnam(iunit))
        );
        host.write_iwr(&msg);
        text.push_str(&msg);
        // ICCERR = ISTAT  -- a dead local, see the module docs.
        // CALL DSMSG( 101 ) / CALL MESAGE( -61, 0, 0 )
        host.dsmsg(101);
        host.mesage(-61, 0, [0, 0]);

        // GO TO 777
        state.numrea += 1;
        return DsreadResult {
            numrea: state.numrea,
            text,
        };
    }

    // 701 WRITE ( IWR, 901 ) IUNIT, IREC, MDSNAM( IUNIT )
    let msg = format!(
        "\n\n ERROR IN DSREAD-BAD REC NO., UNIT={} REC={}\n FILE NAME={}\n",
        i_fmt(iunit, 4),
        i_fmt(irec, 4),
        a72(&state.mdsnam(iunit))
    );
    host.write_iwr(&msg);
    text.push_str(&msg);
    // ICCERR = 0  -- a dead local, see the module docs.
    // CALL DSMSG ( 101 ) / CALL MESAGE ( -61, 0, 0 )
    host.dsmsg(101);
    host.mesage(-61, 0, [0, 0]);

    // GO TO 777
    state.numrea += 1;
    DsreadResult {
        numrea: state.numrea,
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serves the three seeded records and records the `DSMSG` / `MESAGE`
    /// calls, exactly as the driver's stubs do.
    #[derive(Default)]
    struct TraceHost {
        calls: Vec<String>,
    }

    impl DsreadHost for TraceHost {
        fn read_direct(&mut self, _iunit: i32, irec: i32, len: usize) -> (i32, Vec<i32>) {
            if (1..=3).contains(&irec) {
                // The driver seeds BUFF(k) = 1000*REC + k.
                (0, (1..=len as i32).map(|k| 1000 * irec + k).collect())
            } else {
                // gfortran's "record not found" IOSTAT for a direct-access
                // read past the end of the file.
                (5002, vec![-1; len])
            }
        }
        fn write_iwr(&mut self, text: &str) {
            self.calls.push(text.to_string());
        }
        fn dsmsg(&mut self, imsg: i32) {
            self.calls.push(format!("  DSMSG {}\n", i_fmt(imsg, 4)));
        }
        fn mesage(&mut self, no: i32, _parm: i32, _name: [i32; 2]) {
            self.calls.push(format!("  MESAGE {}\n", i_fmt(no, 4)));
        }
    }

    /// The driver's fixed input: `IWR=6`, `MDSNAM(n) = "DSNAME_nn"`.
    fn base_state() -> DsreadState {
        let mut s = DsreadState::new();
        s.iwr = 6;
        for i in 1..=crate::mis::dsrlse::MAXFCB as i32 {
            s.mdsnam[i as usize - 1] = format!("DSNAME_{:02}", i);
        }
        s
    }

    /// Emits exactly the text `parity/drivers/dsread.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        let mut host = TraceHost::default();
        let mut s = base_state();
        let len = 125usize;

        for (k, irec) in [(1, 1), (2, 3), (3, -1), (4, 99)] {
            s.ioerr = -777;
            // The driver pre-fills BUFF with -1 before every call.
            let mut buff = vec![-1i32; len];
            let r = dsread(&mut s, &mut host, 72, &mut buff, irec);
            out.push_str(&host.calls.concat());
            host.calls.clear();
            out.push_str(&format!(
                "CASE {} IREC={} IOERR={} NUMREA={} B1={} B125={}\n",
                k,
                i_fmt(irec, 3),
                i_fmt(s.ioerr, 6),
                i_fmt(r.numrea, 2),
                i_fmt(buff[0], 6),
                i_fmt(buff[124], 6)
            ));
        }
        out
    }

    #[test]
    fn dsread_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsread_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsread.txt");
        assert_eq!(got, want, "DSREAD output differs from Fortran golden");
    }

    #[test]
    fn dsread_good_read_fills_the_buffer_and_bumps_numrea() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        let mut buff = vec![-1i32; 125];
        let r = dsread(&mut s, &mut host, 72, &mut buff, 2);
        assert_eq!(buff[0], 2001);
        assert_eq!(buff[124], 2125);
        assert_eq!(r.numrea, 1);
        assert_eq!(r.text, "");
        assert!(host.calls.is_empty());
    }

    #[test]
    fn dsread_bad_record_emits_only_the_901_message() {
        // Unlike DSWRIT, the 701 arm has a GO TO 777.
        let mut s = base_state();
        let mut host = TraceHost::default();
        let mut buff = vec![-1i32; 125];
        let r = dsread(&mut s, &mut host, 72, &mut buff, -1);
        assert!(r.text.contains("ERROR IN DSREAD-BAD REC NO."));
        assert!(!r.text.contains("ERROR ENCOUNTERED IN DSREAD"));
        assert_eq!(host.calls.len(), 3);
        assert_eq!(host.calls[1], "  DSMSG  101\n");
        assert_eq!(host.calls[2], "  MESAGE  -61\n");
        assert_eq!(r.numrea, 1);
    }

    #[test]
    fn dsread_io_error_takes_702_and_leaves_ioerr_alone() {
        // ERR=702 branches before the IOERR = ISTAT arm, so IOERR is not
        // written even though the read failed.
        let mut s = base_state();
        s.ioerr = -777;
        let mut host = TraceHost::default();
        let mut buff = vec![-1i32; 125];
        let r = dsread(&mut s, &mut host, 72, &mut buff, 99);
        assert_eq!(s.ioerr, -777);
        assert!(r.text.contains("ERROR ENCOUNTERED IN DSREAD"));
        assert!(r.text.contains("STATUS=     5002"));
        assert!(!r.text.contains("BAD REC NO."));
        assert_eq!(r.numrea, 1);
    }

    #[test]
    fn dsread_indexes_mdsnam_by_unit_not_by_dataset() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        let mut buff = vec![-1i32; 125];
        let r = dsread(&mut s, &mut host, 72, &mut buff, -1);
        assert!(r.text.contains("FILE NAME=DSNAME_72"));
    }
}
