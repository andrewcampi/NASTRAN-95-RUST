//! Port of `mds/rewind.f` — rewind a DSIOF file to its first record.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE REWIND ( FILE )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!       INTEGER           FILE
//!       NAME   = FILE
//!       CALL DSGEFL
//! C CALL DBMMGR FOR REWIND SO TO SET BUFFER ADDRESS CORRECTLY
//!       CALL DBMMGR ( 3 )
//!       NBLOCK = FCB( 4, IFILEX )
//!       IF ( IPRVOP .EQ. 0 ) GO TO 30
//! C IF FILE OPEN FOR WRITE, THEN INITIAL BUFFER AND BLOCK NUMBER
//!       IBASE( INDBAS+3 ) = 1
//!       IBASE( INDBAS+4 ) = 6
//! CWKBNB NCL93007 11/94
//! C SET THE COUNTER FOR NUMBER OF STRINGS AND TERMS TO ZERO
//!       FCB( 16, IFILEX ) = 0
//!       FCB( 17, IFILEX ) = 0
//! CWKBNE NCL93007 11/94
//! 30    INDCLR = INDBAS+5
//!       INDCBP = INDCLR
//!       CALL DSSDCB
//!       RETURN
//!       END
//! ```
//!
//! `DSGEFL`, `DBMMGR` and `DSSDCB` are separate modules and are not part of
//! this ticket, so they are modelled as the [`RewindCalls`] trait.
//!
//! `IPRVOP` is a `COMMON /DSIO/` word that `REWIND` only reads, so it is
//! passed by value. The `NCL93007` change bars are kept as comments in the
//! port because they mark the two `FCB` stores that belong to the
//! write-mode arm.

use crate::mis::dssdcb::DsiofState;

/// The three DSIOF routines `REWIND` calls, in source order.
pub trait RewindCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DBMMGR ( 3 )` — set the buffer address for a rewind.
    fn dbmmgr(&mut self, st: &mut DsiofState, opcode: i32);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE REWIND`.
///
/// ```text
/// NAME   = FILE
/// CALL DSGEFL
/// CALL DBMMGR ( 3 )
/// NBLOCK = FCB( 4, IFILEX )
/// IF ( IPRVOP .EQ. 0 ) GO TO 30
/// IBASE( INDBAS+3 ) = 1
/// IBASE( INDBAS+4 ) = 6
/// FCB( 16, IFILEX ) = 0
/// FCB( 17, IFILEX ) = 0
/// 30  INDCLR = INDBAS+5
///     INDCBP = INDCLR
///     CALL DSSDCB
/// ```
///
/// `NBLOCK` is read from `FCB(4,IFILEX)` *after* `DBMMGR` has run, so it
/// sees whatever `DBMMGR` left there. The write-mode arm is guarded by
/// `IPRVOP .NE. 0`; the `INDCLR`/`INDCBP` reset runs on both arms.
#[inline]
pub fn rewind<S: RewindCalls>(st: &mut DsiofState, file: i32, iprvop: i32, calls: &mut S) {
    st.name = file;
    calls.dsgefl(st);
    calls.dbmmgr(st, 3);
    st.nblock = st.fcb(4, st.ifilex);
    if iprvop != 0 {
        // IF FILE OPEN FOR WRITE, THEN INITIAL BUFFER AND BLOCK NUMBER
        st.set_ibase(st.indbas + 3, 1);
        st.set_ibase(st.indbas + 4, 6);
        // CWKBNB NCL93007 11/94
        // SET THE COUNTER FOR NUMBER OF STRINGS AND TERMS TO ZERO
        st.set_fcb(16, st.ifilex, 0);
        st.set_fcb(17, st.ifilex, 0);
        // CWKBNE NCL93007 11/94
    }
    st.indclr = st.indbas + 5;
    st.indcbp = st.indclr;
    calls.dssdcb(st);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the three callees, matching the stubs in
    /// `parity/drivers/rewind.f`. `DBMMGR` records its opcode and leaves
    /// `FCB(4,IFILEX) = 9`, which is the `NBLOCK` the golden pins.
    #[derive(Default)]
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
        opseen: i32,
    }

    impl Recorder {
        fn record(&mut self, which: i32, st: &DsiofState) {
            self.trace.push(which);
            self.nameseen.push(st.name);
        }
    }

    impl RewindCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState) {
            self.record(1, st);
        }
        fn dbmmgr(&mut self, st: &mut DsiofState, opcode: i32) {
            self.record(2, st);
            self.opseen = opcode;
            st.set_fcb(4, st.ifilex, 9);
        }
        fn dssdcb(&mut self, st: &mut DsiofState) {
            self.record(3, st);
        }
    }

    /// Reproduces the text `parity/drivers/rewind.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=2 {
            let mut st = DsiofState::new();
            st.name = -1;
            st.nblock = -1;
            st.indclr = -1;
            st.indcbp = -1;
            st.indbas = 40;
            st.ifilex = 1;
            let iprvop = k - 1;
            let file = 600 + k as i32;
            st.set_ibase(43, 9);
            st.set_ibase(44, 9);
            st.set_fcb(4, 1, 0);
            st.set_fcb(16, 1, 5);
            st.set_fcb(17, 1, 6);
            let mut rec = Recorder::default();
            rewind(&mut st, file, iprvop, &mut rec);
            out.push_str(&format!(
                "CASE {} {:4} {:12} {:2} {:6} {:12} {:6} {:6} {:6} {:6} {:6} {:6} {} {:1} {:1} {:1} {:12} {:12} {:12}\n",
                k,
                file,
                st.name,
                iprvop,
                st.nblock,
                rec.opseen,
                st.ibase(43),
                st.ibase(44),
                st.fcb(16, 1),
                st.fcb(17, 1),
                st.indclr,
                st.indcbp,
                rec.trace.len(),
                rec.trace[0],
                rec.trace[1],
                rec.trace[2],
                rec.nameseen[0],
                rec.nameseen[1],
                rec.nameseen[2]
            ));
        }
        out
    }

    #[test]
    fn rewind_parity() {
        let golden = include_str!("../../../../parity/golden/rewind.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "REWIND output diverges from Fortran golden");
    }

    #[test]
    fn rewind_read_mode_leaves_the_write_arm_alone() {
        let mut st = DsiofState::new();
        st.indbas = 40;
        st.ifilex = 1;
        st.set_ibase(43, 9);
        st.set_ibase(44, 9);
        st.set_fcb(16, 1, 5);
        st.set_fcb(17, 1, 6);
        let mut rec = Recorder::default();
        rewind(&mut st, 1, 0, &mut rec);
        assert_eq!(st.ibase(43), 9);
        assert_eq!(st.ibase(44), 9);
        assert_eq!(st.fcb(16, 1), 5);
        assert_eq!(st.fcb(17, 1), 6);
        assert_eq!(st.indclr, 45);
        assert_eq!(st.indcbp, 45);
    }

    #[test]
    fn rewind_write_mode_initialises_the_buffer_and_counters() {
        let mut st = DsiofState::new();
        st.indbas = 40;
        st.ifilex = 1;
        st.set_ibase(43, 9);
        st.set_ibase(44, 9);
        st.set_fcb(16, 1, 5);
        st.set_fcb(17, 1, 6);
        let mut rec = Recorder::default();
        rewind(&mut st, 1, 1, &mut rec);
        assert_eq!(st.ibase(43), 1);
        assert_eq!(st.ibase(44), 6);
        assert_eq!(st.fcb(16, 1), 0);
        assert_eq!(st.fcb(17, 1), 0);
        assert_eq!(st.indclr, 45);
        assert_eq!(st.indcbp, 45);
    }

    #[test]
    fn rewind_reads_nblock_after_dbmmgr() {
        let mut st = DsiofState::new();
        st.indbas = 40;
        st.ifilex = 1;
        st.set_fcb(4, 1, 0);
        let mut rec = Recorder::default();
        rewind(&mut st, 1, 0, &mut rec);
        assert_eq!(st.nblock, 9, "NBLOCK must see DBMMGR's FCB(4) store");
    }

    #[test]
    fn rewind_calls_in_source_order_with_opcode_three() {
        let mut st = DsiofState::new();
        st.name = -1;
        st.indbas = 40;
        st.ifilex = 1;
        let mut rec = Recorder::default();
        rewind(&mut st, 88, 0, &mut rec);
        assert_eq!(st.name, 88);
        assert_eq!(rec.trace, vec![1, 2, 3]);
        assert_eq!(rec.opseen, 3);
        assert_eq!(rec.nameseen, vec![88, 88, 88]);
    }
}
