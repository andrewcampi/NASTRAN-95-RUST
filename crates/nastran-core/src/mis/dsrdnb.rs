//! Port of `mds/dsrdnb.f` — position the `/DBM/` buffer on a block.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSRDNB
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         CALL DBMMGR( 5 )
//!         NBLOCK = FCB( 4, IFILEX )
//!         INDCLR = INDBAS + 5
//!         INDCBP = INDCLR
//!         LCW    = IBASE( INDBAS+4 )
//!         IBLK   = IBASE( INDBAS+3 )
//!         IF ( IBLK .EQ. NBLOCK ) GO TO 10
//!         CALL DSMSG ( 102 )
//! 10      RETURN
//!         END
//! ```
//!
//! `DBMMGR` and `DSMSG` are supplied by the caller through [`DbmManager`]
//! and [`MessageSink`] so this module owns only DSRDNB's own bookkeeping.

/// The `/DBM/` manager entry point that `DSRDNB` drives.
pub trait DbmManager {
    /// `CALL DBMMGR( IOP )`
    fn dbmmgr(&mut self, iop: i32, ifilex: i32);
}

/// The message printer that `DSRDNB` drives.
pub trait MessageSink {
    /// `CALL DSMSG( MSGID )`
    fn dsmsg(&mut self, msgid: i32);
}

/// The `/DBM/` and `/FCB/` state that `DSRDNB` reads and writes.
#[derive(Debug, Clone)]
pub struct Dsrdnb {
    /// `COMMON / FCB / FCB(17,MAXFCB)`, stored row-major per file.
    pub fcb: Vec<[i32; 17]>,
    /// `COMMON / ZZZZZZ / IBASE(...)`.
    pub ibase: Vec<i32>,
    /// `IFILEX` from `DSIOF.COM`.
    pub ifilex: i32,
    /// `INDBAS` from `COMMON /DBM/`.
    pub indbas: i32,
    /// `NBLOCK` from `DSIOF.COM`.
    pub nblock: i32,
    /// `INDCLR` from `COMMON /DBM/`.
    pub indclr: i32,
    /// `INDCBP` from `COMMON /DBM/`.
    pub indcbp: i32,
    /// `LCW` from `DSIOF.COM`.
    pub lcw: i32,
}

impl Default for Dsrdnb {
    fn default() -> Self {
        Self::new()
    }
}

impl Dsrdnb {
    /// A zeroed `/FCB/` and `/ZZZZZZ/` with `IFILEX = 1` and `INDBAS = 0`.
    pub fn new() -> Self {
        Self {
            fcb: vec![[0i32; 17]; crate::mis::dbmio::MAXFCB],
            ibase: vec![0i32; 200],
            ifilex: 1,
            indbas: 0,
            nblock: 0,
            indclr: 0,
            indcbp: 0,
            lcw: 0,
        }
    }

    /// One-based `FCB(i, IFILEX)`.
    #[inline]
    fn get(&self, i: i32) -> i32 {
        self.fcb[(self.ifilex - 1) as usize][(i - 1) as usize]
    }

    /// One-based `IBASE(i)`.
    #[inline]
    fn ibase(&self, i: i32) -> i32 {
        self.ibase[(i - 1) as usize]
    }
}

impl Dsrdnb {
    /// Port of `SUBROUTINE DSRDNB`.
    pub fn dsrdnb<M: DbmManager, S: MessageSink>(&mut self, mgr: &mut M, msg: &mut S) {
        mgr.dbmmgr(5, self.ifilex);
        self.nblock = self.get(4);
        self.indclr = self.indbas + 5;
        self.indcbp = self.indclr;
        self.lcw = self.ibase(self.indbas + 4);
        let iblk = self.ibase(self.indbas + 3);
        if iblk != self.nblock {
            msg.dsmsg(102);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the manager and message calls the way the Fortran stubs
    /// print them.
    #[derive(Default)]
    struct Recorder {
        log: Vec<String>,
    }

    impl DbmManager for Recorder {
        fn dbmmgr(&mut self, iop: i32, ifilex: i32) {
            self.log
                .push(format!("  CALL DBMMGR IOP={:>2} IFILEX={:>2}\n", iop, ifilex));
        }
    }

    impl MessageSink for Recorder {
        fn dsmsg(&mut self, msgid: i32) {
            self.log.push(format!("  CALL DSMSG MSGID={:>4}\n", msgid));
        }
    }

    const F4S: [i32; 4] = [7, 7, 1, 12];
    const IB3S: [i32; 4] = [7, 3, 1, 12];
    const IB4S: [i32; 4] = [40, 40, 5, 99];

    /// The exact fixed input of `parity/drivers/dsrdnb.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 0..4usize {
            let mut d = Dsrdnb::new();
            d.ifilex = 2;
            d.indbas = 10;
            d.fcb[1][3] = F4S[k];
            d.ibase[12] = IB3S[k];
            d.ibase[13] = IB4S[k];
            d.nblock = -1;
            d.indclr = -1;
            d.indcbp = -1;
            d.lcw = -1;

            let mut mgr = Recorder::default();
            let mut msg = Recorder::default();
            out.push_str(&format!(
                "CASE {:>2} FCB4={:>3} IBASE(INDBAS+3)={:>3} IBASE(INDBAS+4)={:>3}\n",
                k + 1,
                F4S[k],
                IB3S[k],
                IB4S[k]
            ));
            d.dsrdnb(&mut mgr, &mut msg);
            for line in mgr.log.iter().chain(msg.log.iter()) {
                out.push_str(line);
            }
            // IBLK is a driver-local in the Fortran driver, so it keeps its
            // sentinel value in the golden.
            out.push_str(&format!(
                "  OUT NBLOCK={:>3} INDCLR={:>3} INDCBP={:>3} LCW={:>3} IBLK={:>3}\n",
                d.nblock, d.indclr, d.indcbp, d.lcw, -1
            ));
        }
        out
    }

    #[test]
    fn dsrdnb_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsrdnb_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsrdnb.txt");
        assert_eq!(got, want, "DSRDNB output differs from Fortran golden");
    }

    #[test]
    fn dsrdnb_always_asks_the_manager_for_opcode_five() {
        let mut d = Dsrdnb::new();
        d.ifilex = 4;
        let mut mgr = Recorder::default();
        let mut msg = Recorder::default();
        d.dsrdnb(&mut mgr, &mut msg);
        assert_eq!(mgr.log[0], "  CALL DBMMGR IOP= 5 IFILEX= 4\n");
        assert!(msg.log.is_empty());
    }

    #[test]
    fn dsrdnb_sets_the_clear_pointer_five_words_past_indbas() {
        let mut d = Dsrdnb::new();
        d.indbas = 17;
        let mut mgr = Recorder::default();
        let mut msg = Recorder::default();
        d.dsrdnb(&mut mgr, &mut msg);
        assert_eq!(d.indclr, 22);
        assert_eq!(d.indcbp, 22);
    }

    #[test]
    fn dsrdnb_reports_102_only_when_the_buffer_holds_another_block() {
        let mut d = Dsrdnb::new();
        d.indbas = 1;
        d.fcb[0][3] = 5;
        d.ibase[3] = 5;
        let mut mgr = Recorder::default();
        let mut msg = Recorder::default();
        d.dsrdnb(&mut mgr, &mut msg);
        assert!(msg.log.is_empty(), "no DSMSG when the block matches");

        d.ibase[3] = 6;
        let mut mgr = Recorder::default();
        let mut msg = Recorder::default();
        d.dsrdnb(&mut mgr, &mut msg);
        assert_eq!(msg.log, vec!["  CALL DSMSG MSGID= 102\n".to_string()]);
    }
}
