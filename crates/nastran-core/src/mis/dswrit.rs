//! Port of `mds/dswrit.f` — write one direct-access record.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSWRIT ( IUNIT, BUFF, LEN, IREC, ICCERR )
//!       INTEGER           BUFF( LEN )
//!       COMMON / SYSTEM / SYSBUF, IWR
//!       INCLUDE          'DSIOF.COM'
//!       IF ( IREC .LE. 0 ) GO TO 701
//!       WRITE ( IUNIT, REC=IREC, IOSTAT=ISTAT, ERR=702 ) BUFF
//!       ICCERR = 0
//!       GO TO 777
//! 701   WRITE( IWR, 901 ) IUNIT, IREC, MDSNAM( IUNIT )
//! 901   FORMAT(//' ERROR IN DSWRIT, BAD RECORD NO., UNIT=',I4,' REC=',I5
//!      &,      /,' FILE NAME=',A72 )
//!       ICCERR = ISTAT
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//! 702   WRITE ( IWR, 902 ) IUNIT, IREC, ISTAT, MDSNAM( IUNIT )
//! 902   FORMAT(//', ERROR ENCOUNTERED IN DSWRCC, UNIT=',I5,' RECORD='
//!      &, I5,' STATUS=',I9,/' DSNAME=',A72 )
//!       ICCERR = ISTAT
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//! 777   CONTINUE
//!       NUMWRI = NUMWRI + 1
//!       RETURN
//!       END
//! ```
//!
//! Three quirks the port has to preserve exactly:
//!
//! * The `701` arm has no `GO TO 777`, so a bad record number falls through
//!   into `702` and emits **both** messages, and calls `DSMSG`/`MESAGE`
//!   twice.
//! * `MDSNAM( IUNIT )` is indexed by the *unit* number, not by a dataset
//!   number.
//! * On the `701` arm `ICCERR = ISTAT` reads `ISTAT` before it is assigned.
//!   `ISTAT` is a local, so under `-fno-automatic` it is static and keeps
//!   whatever the previous call's `IOSTAT` left there. The port models that
//!   as a field of [`DswritState`] rather than inventing a value.
//!
//! `NUMWRI` is bumped on every path, including both error arms.
//!
//! The Fortran remains the oracle; `parity/golden/dswrit.txt` is captured
//! from `parity/drivers/dswrit.f` built against the pinned baseline.

/// The `/SYSTEM/`, `/DSIO/` and `/DBM/` words `DSWRIT` reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DswritState {
    /// `IWR` from `/SYSTEM/`: the unit the error messages are written to.
    pub iwr: i32,
    /// `ISTAT`: the local `IOSTAT`. Static under `-fno-automatic`, so it
    /// survives between calls and is read uninitialized on the `701` arm.
    pub istat: i32,
    /// `NUMWRI` from `/DBM/`: the number of `DSWRIT` calls so far.
    pub numwri: i32,
    /// `MDSNAM(MAXFCB)` from `/DSNAME/`, 0-based on the unit number.
    pub mdsnam: Vec<String>,
}

impl DswritState {
    /// A zeroed state.
    pub fn new() -> Self {
        Self {
            iwr: 0,
            istat: 0,
            numwri: 0,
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

impl Default for DswritState {
    fn default() -> Self {
        Self::new()
    }
}

/// The external entry points `DSWRIT` calls.
pub trait DswritHost {
    /// `WRITE ( IUNIT, REC=IREC, IOSTAT=ISTAT, ERR=702 ) BUFF`.
    ///
    /// Returns the `IOSTAT` the runtime reported; `0` means the record was
    /// written.
    fn write_direct(&mut self, iunit: i32, irec: i32, buff: &[i32]) -> i32;
    /// `WRITE ( IWR, ... )`: the error text, in the order the Fortran
    /// writes it. Interleaved with `dsmsg`/`mesage`, so the host is the
    /// single ordered sink.
    fn write_iwr(&mut self, text: &str);
    /// `CALL DSMSG ( IMSG )`.
    fn dsmsg(&mut self, imsg: i32);
    /// `CALL MESAGE ( NO, PARM, NAME )`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// What `DSWRIT` produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DswritResult {
    /// `ICCERR`: `0` on success, the `IOSTAT` on failure.
    pub iccerr: i32,
    /// `NUMWRI` after the call.
    pub numwri: i32,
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

/// Port of `SUBROUTINE DSWRIT`.
///
/// The `701` arm's `ICCERR = ISTAT` is a dead store — `702` overwrites it on
/// the fall-through — but it is kept so the port reads like the source.
#[allow(unused_assignments)]
pub fn dswrit(
    state: &mut DswritState,
    host: &mut dyn DswritHost,
    iunit: i32,
    buff: &[i32],
    irec: i32,
) -> DswritResult {
    let mut text = String::new();
    let mut iccerr;

    if irec <= 0 {
        // 701 WRITE( IWR, 901 ) IUNIT, IREC, MDSNAM( IUNIT )
        let msg = format!(
            "\n\n ERROR IN DSWRIT, BAD RECORD NO., UNIT={} REC={}\n FILE NAME={}\n",
            i_fmt(iunit, 4),
            i_fmt(irec, 5),
            a72(&state.mdsnam(iunit))
        );
        host.write_iwr(&msg);
        text.push_str(&msg);
        // ICCERR = ISTAT  -- ISTAT is read before it is assigned.
        iccerr = state.istat;
        // CALL DSMSG ( 101 ) / CALL MESAGE ( -61, 0, 0 )
        host.dsmsg(101);
        host.mesage(-61, 0, [0, 0]);
        // No GO TO 777: fall through into 702.
    } else {
        // WRITE ( IUNIT, REC=IREC, IOSTAT=ISTAT, ERR=702 ) BUFF
        state.istat = host.write_direct(iunit, irec, buff);
        if state.istat == 0 {
            // ICCERR = 0
            iccerr = 0;
            // GO TO 777
            state.numwri += 1;
            return DswritResult {
                iccerr,
                numwri: state.numwri,
                text,
            };
        }
        // ERR=702
    }

    // 702 WRITE ( IWR, 902 ) IUNIT, IREC, ISTAT, MDSNAM( IUNIT )
    let msg = format!(
        "\n\n, ERROR ENCOUNTERED IN DSWRCC, UNIT={} RECORD={} STATUS={}\n DSNAME={}\n",
        i_fmt(iunit, 5),
        i_fmt(irec, 5),
        i_fmt(state.istat, 9),
        a72(&state.mdsnam(iunit))
    );
    host.write_iwr(&msg);
    text.push_str(&msg);
    // ICCERR = ISTAT
    iccerr = state.istat;
    // CALL DSMSG ( 101 ) / CALL MESAGE ( -61, 0, 0 )
    host.dsmsg(101);
    host.mesage(-61, 0, [0, 0]);

    // 777 CONTINUE
    // NUMWRI = NUMWRI + 1
    state.numwri += 1;
    DswritResult {
        iccerr,
        numwri: state.numwri,
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the `DSMSG` / `MESAGE` calls and answers the `WRITE`.
    #[derive(Default)]
    struct TraceHost {
        calls: Vec<String>,
        /// When set, the `WRITE` fails with this `IOSTAT`.
        istat: Option<i32>,
    }

    impl DswritHost for TraceHost {
        fn write_direct(&mut self, _iunit: i32, _irec: i32, _buff: &[i32]) -> i32 {
            self.istat.unwrap_or(0)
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
    fn base_state() -> DswritState {
        let mut s = DswritState::new();
        s.iwr = 6;
        for i in 1..=crate::mis::dsrlse::MAXFCB as i32 {
            s.mdsnam[i as usize - 1] = format!("DSNAME_{:02}", i);
        }
        s
    }

    /// Emits exactly the text `parity/drivers/dswrit.f` writes.
    ///
    /// CASE 1 and 2 are good writes; they leave `ISTAT=0` for CASE 3 and 4,
    /// which take the `701` arm and read that stale `ISTAT`.
    fn driver_output() -> String {
        let mut out = String::new();
        let mut host = TraceHost::default();
        let mut s = base_state();
        let buff: Vec<i32> = (1..=125).collect();

        for (k, irec) in [(1, 1), (2, 2), (3, 0), (4, -5)] {
            let r = dswrit(&mut s, &mut host, 71, &buff, irec);
            // The host is the ordered sink: IWR text and DSMSG/MESAGE
            // interleave exactly as the Fortran writes them.
            out.push_str(&host.calls.concat());
            host.calls.clear();
            out.push_str(&format!(
                "CASE {} IREC={} ICCERR={} NUMWRI={}\n",
                k,
                i_fmt(irec, 3),
                i_fmt(r.iccerr, 6),
                i_fmt(r.numwri, 2)
            ));
        }
        out
    }

    #[test]
    fn dswrit_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dswrit_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dswrit.txt");
        assert_eq!(got, want, "DSWRIT output differs from Fortran golden");
    }

    #[test]
    fn dswrit_good_write_clears_iccerr_and_bumps_numwri() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        let r = dswrit(&mut s, &mut host, 71, &[1, 2, 3], 1);
        assert_eq!(r.iccerr, 0);
        assert_eq!(r.numwri, 1);
        assert_eq!(r.text, "");
        assert!(host.calls.is_empty());
    }

    #[test]
    fn dswrit_bad_record_falls_through_and_emits_both_messages() {
        // The 701 arm has no GO TO 777, so it runs 702 as well.
        let mut s = base_state();
        let mut host = TraceHost::default();
        let r = dswrit(&mut s, &mut host, 71, &[1, 2, 3], 0);
        assert!(r.text.contains("ERROR IN DSWRIT, BAD RECORD NO."));
        assert!(r.text.contains("ERROR ENCOUNTERED IN DSWRCC"));
        // Both arms call DSMSG(101) and MESAGE(-61,0,0).
        assert_eq!(host.calls.len(), 6);
        assert!(host.calls[0].contains("BAD RECORD NO."));
        assert_eq!(host.calls[1], "  DSMSG  101\n");
        assert_eq!(host.calls[2], "  MESAGE  -61\n");
        assert!(host.calls[3].contains("ERROR ENCOUNTERED IN DSWRCC"));
        assert_eq!(host.calls[4], "  DSMSG  101\n");
        assert_eq!(host.calls[5], "  MESAGE  -61\n");
        assert_eq!(r.numwri, 1);
    }

    #[test]
    fn dswrit_bad_record_reads_the_stale_istat() {
        // ISTAT is a static local: the 701 arm sees the previous call's value.
        let mut s = base_state();
        let mut host = TraceHost::default();
        host.istat = Some(0);
        dswrit(&mut s, &mut host, 71, &[1], 1);
        assert_eq!(s.istat, 0);
        let r = dswrit(&mut s, &mut host, 71, &[1], 0);
        assert_eq!(r.iccerr, 0);
        assert!(r.text.contains("STATUS=        0"));
    }

    #[test]
    fn dswrit_write_error_takes_702_only() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        host.istat = Some(5002);
        let r = dswrit(&mut s, &mut host, 71, &[1], 3);
        assert_eq!(r.iccerr, 5002);
        assert!(!r.text.contains("BAD RECORD NO."));
        assert!(r.text.contains("ERROR ENCOUNTERED IN DSWRCC"));
        assert!(r.text.contains("STATUS=     5002"));
        assert_eq!(r.numwri, 1);
        // 702 only: one IWR write, one DSMSG, one MESAGE.
        assert_eq!(host.calls.len(), 3);
    }

    #[test]
    fn dswrit_indexes_mdsnam_by_unit_not_by_dataset() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        let r = dswrit(&mut s, &mut host, 71, &[1], 0);
        assert!(r.text.contains("FILE NAME=DSNAME_71"));
    }
}
