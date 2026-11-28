//! Port of `mds/dswrt1.f` — append words to the in-memory data base buffer.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSWRT1 ( IDATA )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER IDATA( 2 )
//!         INEXT = 0
//!         IF ( LWORDS .LE. -1 ) GO TO 50
//!         IF ( NBLOCK .EQ. IBLOCK ) GO TO 10
//!         IFLG = IDSX
//!         GO TO 20
//! 10      IFLG = IDSP
//! 20      IF ( LWORDS .LE. 0 ) GO TO 40
//!         ICOUNT = IAND( IBASE( INDCLR ), MASKH2 )
//!         IBASE( INDCLR ) = IDSRH + IFLG + ICOUNT + LWORDS
//!         DO 30 I = 1, LWORDS
//!         IBASE( INDCBP + I ) = IDATA( I )
//! 30      CONTINUE
//!         INDCBP = INDCBP + LWORDS + 1
//!         IBASE( INDCBP ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
//!         INDCLR = INDCBP + 1
//!         IBASE( INDCBP+1 ) = IDSEB
//!         IFLG   = IDSX
//!         GO TO 60
//! 40      IBASE( INDCLR ) = IAND( IBASE( INDCLR ), NOT( MASKQ2 ) )
//!         IBASE( INDCLR ) = IOR( IFLG, IBASE( INDCLR ) )
//!         IBASE( INDCBP+1 ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
//!         IBASE( INDCBP+2 ) = IDSEB
//!         LWORDS = 0
//!         INDCLR = INDCBP + 2
//!         INDCBP = INDCLR
//!         IFLG   = IDSX
//!         GO TO 60
//! 50      IBASE( INDCLR ) = IDSEB
//!         LWORDS = 0
//!         IFLG    = IDSX
//!         IF ( IBLOCK .EQ. NBLOCK ) IFLG = IDSC
//! 60      CALL DSWRNB
//!         IRWORDS = NWORDS - LWORDS
//!         INEXT   = INEXT + LWORDS
//! 70      IF ( IRWORDS .GT. ( NBUFF-5 ) ) GO TO 80
//!         IFIN    = 1
//!         NWORDS  = IRWORDS
//!         GO TO 90
//! 80      IFIN    = 0
//!         IF ( IFLG .EQ. IDSC ) IFLG = IDSP
//!         NWORDS  = NBUFF - 5
//! 90      IBASE( INDCLR ) = IDSRH + IFLG + NWORDS
//!         DO 100 I = 1, NWORDS
//!         IBASE( INDCBP+I ) = IDATA( INEXT+I )
//! 100     CONTINUE
//!         INDCBP = INDCBP + NWORDS
//!         IF ( IFIN .EQ. 1 ) GO TO 110
//!         INEXT  = INEXT + NWORDS
//!         IBASE( INDCBP+1 ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
//!         IBASE( INDCBP+2 ) = IDSEB
//!         IRWORDS = IRWORDS - NWORDS
//!         IFLG   = IDSX
//!         INDCLR  = INDCLR + NWORDS + 2
//!         CALL DSWRNB
//!         GO TO 70
//! 110     IF ( IEOR .EQ. 0 ) GO TO 120
//!         IBASE( INDCBP+1 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
//!         INDCLR = INDCBP + 2
//!         INDCBP = INDCLR
//! 120     RETURN
//!         END
//! ```
//!
//! `IBASE` is `COMMON /ZZZZZZ/ IBASE(700000)` (`XNSTRN.COM`) and the rest of
//! the state lives in `COMMON /DSIO/` (`DSIOF.COM`). Both are carried in
//! [`Dsio`] here. `DSWRNB` is ported alongside as [`Dsio::dswrnb`]; the
//! `DBMMGR( 4 )` disk flush it performs is not part of this slice and is
//! elided, exactly as the parity driver elides it.

/// `IDSX` from `DSIODD` — `'00EE0000'X`.
pub const IDSX: i32 = 0x00EE_0000;
/// `IDSP` from `DSIODD` — `'000E0000'X`.
pub const IDSP: i32 = 0x000E_0000;
/// `IDSC` from `DSIODD` — `'000C0000'X`.
pub const IDSC: i32 = 0x000C_0000;
/// `IDSRH` from `DSIODD` — `'11000000'X`.
pub const IDSRH: i32 = 0x1100_0000;
/// `IDSRT` from `DSIODD` — `'77000000'X`.
pub const IDSRT: i32 = 0x7700_0000;
/// `IDSEB` from `DSIODD` — `'EB000000'X`.
pub const IDSEB: i32 = 0xEB00_0000u32 as i32;
/// `MASKH2` from `DSIODD` — `'0000FFFF'X`.
pub const MASKH2: i32 = 0x0000_FFFF;
/// `MASKQ2` from `DSIODD` — `'00FF0000'X`.
pub const MASKQ2: i32 = 0x00FF_0000;

/// The `FCB` row stride: `COMMON / FCB / FCB(17,MAXFCB)`.
pub const FCB_ROWS: usize = 17;

/// The `/DSIO/` and `/ZZZZZZ/` state `DSWRT1` reads and writes.
#[derive(Clone, Debug)]
pub struct Dsio {
    /// `COMMON /ZZZZZZ/ IBASE(700000)`, one-based as in the oracle.
    pub ibase: Vec<i32>,
    /// `COMMON / FCB / FCB(17,MAXFCB)`.
    pub fcb: Vec<i32>,
    /// `LWORDS` — words still to be written by the caller.
    pub lwords: i32,
    /// `NWORDS` — words currently in the buffer.
    pub nwords: i32,
    /// `INDCLR` — index of the current CLR word.
    pub indclr: i32,
    /// `INDCBP` — index of the current CBP word.
    pub indcbp: i32,
    /// `INDBAS` — index of the start of the buffer.
    pub indbas: i32,
    /// `NBLOCK` — block number being referenced.
    pub nblock: i32,
    /// `IBLOCK` — block number the caller believes is current.
    pub iblock: i32,
    /// `IEOR` — end-of-record flag.
    pub ieor: i32,
    /// `NBUFF` — buffer length in words.
    pub nbuf: i32,
    /// `IFILEX` — GINO file number.
    pub ifilex: i32,
}

impl Dsio {
    /// A zeroed `/DSIO/` + `/ZZZZZZ/` pair.
    pub fn new() -> Self {
        Dsio {
            ibase: vec![0; 700_000],
            fcb: vec![0; FCB_ROWS * 89],
            lwords: 0,
            nwords: 0,
            indclr: 0,
            indcbp: 0,
            indbas: 0,
            nblock: 0,
            iblock: 0,
            ieor: 0,
            nbuf: 0,
            ifilex: 0,
        }
    }

    /// One-based `IBASE(i)`.
    #[inline]
    fn ib(&self, i: i32) -> i32 {
        self.ibase[(i - 1) as usize]
    }

    /// One-based `IBASE(i) = v`.
    #[inline]
    fn set_ib(&mut self, i: i32, v: i32) {
        self.ibase[(i - 1) as usize] = v;
    }

    /// One-based `FCB(i, j)`.
    #[inline]
    fn fcb_word(&self, i: i32, j: i32) -> i32 {
        self.fcb[(j as usize - 1) * FCB_ROWS + (i as usize - 1)]
    }

    /// Port of `SUBROUTINE DSWRNB`.
    ///
    /// The oracle's `CALL DBMMGR( 4 )` flushes the buffer to disk; that is
    /// outside this slice and is elided, so only the in-memory bookkeeping
    /// below is reproduced.
    pub fn dswrnb(&mut self) {
        let indbas = self.indbas;
        let indclr = self.indclr;
        self.set_ib(indbas + 4, indclr - indbas + 1);
        // CALL DBMMGR( 4 ) -- disk flush, not part of this slice.
        self.nblock = self.fcb_word(4, self.ifilex);
        self.indclr = indbas + 5;
        self.set_ib(indbas + 3, self.nblock);
        self.indcbp = self.indclr;
    }
}

impl Dsio {
    /// Port of `SUBROUTINE DSWRT1 ( IDATA )`.
    ///
    /// `idata` is the caller's word buffer; the oracle declares it `IDATA(2)`
    /// but reads up to `NWORDS` words out of it, so the slice must be at least
    /// that long.
    pub fn dswrt1(&mut self, idata: &[i32]) {
        let mut inext: i32 = 0;
        let mut iflg: i32;

        if self.lwords <= -1 {
            // 50: IBASE( INDCLR ) = IDSEB
            let indclr = self.indclr;
            self.set_ib(indclr, IDSEB);
            self.lwords = 0;
            iflg = IDSX;
            if self.iblock == self.nblock {
                iflg = IDSC;
            }
        } else {
            iflg = if self.nblock == self.iblock { IDSP } else { IDSX };

            if self.lwords <= 0 {
                // 40: close the current CLR and start a new one.
                let indclr = self.indclr;
                let indcbp = self.indcbp;
                let indbas = self.indbas;
                let v = self.ib(indclr) & !MASKQ2;
                self.set_ib(indclr, v);
                let v = iflg | self.ib(indclr);
                self.set_ib(indclr, v);
                let v = IDSRT.wrapping_add(iflg).wrapping_add(indclr - indbas + 1);
                self.set_ib(indcbp + 1, v);
                self.set_ib(indcbp + 2, IDSEB);
                self.lwords = 0;
                self.indclr = indcbp + 2;
                self.indcbp = self.indclr;
                iflg = IDSX;
            } else {
                // 20: append LWORDS words to the current CLR.
                let indclr = self.indclr;
                let indcbp = self.indcbp;
                let indbas = self.indbas;
                let icount = self.ib(indclr) & MASKH2;
                let v = IDSRH
                    .wrapping_add(iflg)
                    .wrapping_add(icount)
                    .wrapping_add(self.lwords);
                self.set_ib(indclr, v);
                for i in 1..=self.lwords {
                    let w = idata[(i - 1) as usize];
                    self.set_ib(indcbp + i, w);
                }
                self.indcbp = indcbp + self.lwords + 1;
                let indcbp = self.indcbp;
                let v = IDSRT.wrapping_add(iflg).wrapping_add(indclr - indbas + 1);
                self.set_ib(indcbp, v);
                self.indclr = indcbp + 1;
                self.set_ib(indcbp + 1, IDSEB);
                iflg = IDSX;
            }
        }

        // 60: CALL DSWRNB
        self.dswrnb();

        let mut irwords = self.nwords - self.lwords;
        inext += self.lwords;

        loop {
            // 70: IF ( IRWORDS .GT. ( NBUFF-5 ) ) GO TO 80
            let ifin;
            if irwords > self.nbuf - 5 {
                // 80
                ifin = 0;
                if iflg == IDSC {
                    iflg = IDSP;
                }
                self.nwords = self.nbuf - 5;
            } else {
                ifin = 1;
                self.nwords = irwords;
            }

            // 90: IBASE( INDCLR ) = IDSRH + IFLG + NWORDS
            let indclr = self.indclr;
            let indcbp = self.indcbp;
            let indbas = self.indbas;
            let v = IDSRH.wrapping_add(iflg).wrapping_add(self.nwords);
            self.set_ib(indclr, v);
            for i in 1..=self.nwords {
                let w = idata[(inext + i - 1) as usize];
                self.set_ib(indcbp + i, w);
            }
            self.indcbp = indcbp + self.nwords;

            if ifin == 1 {
                // 110: IF ( IEOR .EQ. 0 ) GO TO 120
                if self.ieor != 0 {
                    let indcbp = self.indcbp;
                    let v = IDSRT.wrapping_add(IDSC).wrapping_add(indclr - indbas + 1);
                    self.set_ib(indcbp + 1, v);
                    self.indclr = indcbp + 2;
                    self.indcbp = self.indclr;
                }
                // 120: RETURN
                return;
            }

            // Not the final buffer: chain to the next one and flush.
            inext += self.nwords;
            let indcbp = self.indcbp;
            let v = IDSRT.wrapping_add(iflg).wrapping_add(indclr - indbas + 1);
            self.set_ib(indcbp + 1, v);
            self.set_ib(indcbp + 2, IDSEB);
            irwords -= self.nwords;
            iflg = IDSX;
            self.indclr = indclr + self.nwords + 2;
            self.dswrnb();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exact fixed input of `parity/drivers/dswrt1.f`.
    fn driver_output() -> String {
        let nlw = [-1, 0, 3, 3, 2];
        let nnb = [1, 2, 1, 2, 1];
        let nib = [1, 1, 1, 1, 1];
        let nie = [0, 0, 0, 0, 1];
        let idata: Vec<i32> = (1..=8).map(|j| 111 * j).collect();

        let mut out = String::new();
        for k in 0..5 {
            let mut d = Dsio::new();
            d.nbuf = 20;
            d.nwords = 4;
            d.lwords = nlw[k];
            d.iblock = nib[k];
            d.nblock = nnb[k];
            d.ieor = nie[k];
            d.ifilex = 1;
            d.indbas = 1;
            d.indclr = 6;
            d.indcbp = 6;
            d.fcb[(1 - 1) * FCB_ROWS + (4 - 1)] = 7;
            for j in 1..=4 {
                d.set_ib(6 + j, 900 + j);
            }

            out.push_str(&format!(
                "CASE {} LWORDS={:>3} NBLOCK={:>2} IBLOCK={:>2} IEOR={:>2}\n",
                k + 1,
                d.lwords,
                d.nblock,
                d.iblock,
                d.ieor
            ));
            d.dswrt1(&idata);
            out.push_str(&format!(
                "  OUT LWORDS={:>3} NWORDS={:>3} INDCLR={:>3} INDCBP={:>3} NBLOCK={:>2} IEOR={:>2}\n",
                d.lwords, d.nwords, d.indclr, d.indcbp, d.nblock, d.ieor
            ));
            for j in (1..=24).step_by(8) {
                out.push_str(&format!("  IBASE({:>3})=", j));
                for i in 1..=8 {
                    out.push_str(&format!(" {:08X}", d.ib(j + i - 1) as u32));
                }
                out.push('\n');
            }
        }
        out
    }

    #[test]
    fn dswrt1_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dswrt1_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dswrt1.txt");
        assert_eq!(got, want, "DSWRT1 output differs from Fortran golden");
    }

    #[test]
    fn dswrt1_marks_the_last_block_with_idsc() {
        let mut d = Dsio::new();
        d.nbuf = 20;
        d.nwords = 4;
        d.lwords = -1;
        d.iblock = 1;
        d.nblock = 1;
        d.ifilex = 1;
        d.indbas = 1;
        d.indclr = 6;
        d.indcbp = 6;
        d.fcb[4 - 1] = 7;

        d.dswrt1(&[0; 8]);

        // The CLR header carries IDSC, not IDSX, because IBLOCK == NBLOCK.
        assert_eq!(d.ib(6), IDSRH.wrapping_add(IDSC).wrapping_add(4));
        assert_eq!(d.lwords, 0);
    }

    #[test]
    fn dswrt1_uses_idsx_when_the_block_is_not_current() {
        let mut d = Dsio::new();
        d.nbuf = 20;
        d.nwords = 4;
        d.lwords = -1;
        d.iblock = 1;
        d.nblock = 2;
        d.ifilex = 1;
        d.indbas = 1;
        d.indclr = 6;
        d.indcbp = 6;
        d.fcb[4 - 1] = 7;

        d.dswrt1(&[0; 8]);

        assert_eq!(d.ib(6), IDSRH.wrapping_add(IDSX).wrapping_add(4));
    }

    #[test]
    fn dswrt1_chains_a_second_buffer_when_the_data_overflows() {
        let mut d = Dsio::new();
        d.nbuf = 8; // NBUFF - 5 == 3, so 10 words need four buffers
        d.nwords = 10;
        d.lwords = 0;
        d.iblock = 1;
        d.nblock = 1;
        d.ifilex = 1;
        d.indbas = 1;
        d.indclr = 6;
        d.indcbp = 6;
        d.fcb[4 - 1] = 7;

        let idata: Vec<i32> = (1..=10).collect();
        d.dswrt1(&idata);

        // Three full buffers of three words each were chained and flushed.
        assert_eq!(d.ib(10), IDSRT.wrapping_add(IDSX).wrapping_add(6));
        assert_eq!(d.ib(11), IDSEB);
        // The one-word tail landed in the final buffer.
        assert_eq!(d.ib(6), IDSRH.wrapping_add(IDSX).wrapping_add(1));
        assert_eq!(d.ib(7), 10);
        assert_eq!(d.indcbp, 7);
    }

    #[test]
    fn dswrt1_closes_the_record_when_ieor_is_set() {
        let mut d = Dsio::new();
        d.nbuf = 20;
        d.nwords = 2;
        d.lwords = 2;
        d.iblock = 1;
        d.nblock = 1;
        d.ieor = 1;
        d.ifilex = 1;
        d.indbas = 1;
        d.indclr = 6;
        d.indcbp = 6;
        d.fcb[4 - 1] = 7;

        d.dswrt1(&[11, 22, 0, 0, 0, 0, 0, 0]);

        // The trailing CBP carries IDSC and INDCLR/INDCBP move past it.
        assert_eq!(d.ib(7), IDSRT.wrapping_add(IDSC).wrapping_add(6));
        assert_eq!(d.indclr, 8);
        assert_eq!(d.indcbp, 8);
    }
}
