//! Port of `mds/dbmio.f` — the `/DBM/` block I/O dispatcher.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMIO ( OPCODE )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!       INCLUDE 'XNSTRN.COM'
//! C
//! C  OPCODE
//! C         = 1   OPEN, IOCODE = 0 OPEN FOR READ WITH REWIND
//! C                            = 1 OPEN FOR WRITE WITH REWIND
//! C                            = 2 OPEN FOR READ WITHOUT REWIND
//! C                            = 3 OPEN FOR WRITE WITHOUT REWIND
//! C         = 2   CLOSE, IOCODE = 1 CLOSE WITH REWIND
//! C                                OTHERWISE, NO REWIND
//! C         = 3   REWIND
//! C         = 4   WRITE ONE BLOCK
//! C         = 5   READ ONE BLOCK
//! C         = 6   POSITION
//! C         = 7   DELETE FILE
//! C         = 8   WRTBLK CODE
//! C         = 9   RDBLK CODE
//!       INTEGER   OPCODE
//!       GO TO (100,200,300,400,500,600,700,800,900),OPCODE
//! 100   CONTINUE
//!       CALL DSGNOP
//!       FCB( 15, IFILEX ) = 700+IOCODE
//!       FCB(  1, IFILEX ) = IOCODE
//!       IF ( IOCODE .EQ. 0 ) GO TO 110
//!       IF ( IOCODE .EQ. 1 ) GO TO 111
//!       IF ( IOCODE .EQ. 2 ) GO TO 112
//!       IF ( IOCODE .EQ. 3 ) GO TO 113
//! 110   CONTINUE
//!       FCB( 4, IFILEX ) = NBLOCK
//!       GO TO 600
//! 111   CONTINUE
//!       FCB( 4, IFILEX ) = NBLOCK
//!       FCB( 5, IFILEX ) = NBLOCK
//!       FCB( 6, IFILEX ) = NBLOCK
//!       GO TO 7000
//! 112   CONTINUE
//! 113   CONTINUE
//!       NBLOCK = FCB( 4, IFILEX )
//!       IF ( FCB( 5, IFILEX ) .NE. 0 ) GO TO 600
//!       NBLOCK = 1
//!       GO TO 111
//! 200   CONTINUE
//!       CALL DSGNCL
//!       IF ( IOCODE .EQ. 0 ) FCB( 4, IFILEX ) = 1
//!       IF ( FCB( 15, IFILEX ) .NE. 701 .AND. FCB( 15, IFILEX ) .NE. 703 )
//!      &     GO TO 210
//!       FCB(  4, IFILEX ) = FCB(  4, IFILEX ) - 1
//!       FCB(  6, IFILEX ) = FCB(  6, IFILEX ) - 1
//! 210   CONTINUE
//!       FCB( 15, IFILEX ) = 0
//!       GO TO 7000
//! 300   CONTINUE
//!       FCB(  4, IFILEX ) = 1
//!       NBLOCK = 1
//!       IF ( FCB( 15, IFILEX ) .EQ. 701 .OR.
//!      &     FCB( 15, IFILEX ) .EQ. 703 ) GO TO 7000
//!       GO TO 600
//! 400   CONTINUE
//!       CALL DSGNWR
//!       FCB( 4, IFILEX ) = FCB( 4, IFILEX ) + 1
//!       IF ( FCB( 4, IFILEX ) .GT. FCB( 6, IFILEX ) )
//!      &     FCB( 6, IFILEX ) = FCB( 4, IFILEX )
//!       GO TO 7000
//! 500   CONTINUE
//!       FCB( 4, IFILEX ) = FCB( 4, IFILEX ) + 1
//!       NBLOCK = FCB( 4, IFILEX )
//!       CALL DSGNRD
//!       GO TO 7000
//! 600   CONTINUE
//!       CALL DSGNRD
//!       GO TO 7000
//! 700   CONTINUE
//!       OPEN  (IFILEX, FILE=MDSNAM(IFILEX), STATUS='UNKNOWN')
//!       CLOSE (IFILEX, STATUS='DELETE')
//!       FCB( 5, IFILEX ) = 0
//!       FCB( 6, IFILEX ) = 0
//!       GO TO 7000
//! 900   CONTINUE
//!       PRINT *,' ERROR, DBMIO CALLED FOR RDBLK CALL'
//!       STOP
//! 800   CONTINUE
//!       PRINT *,' ERROR, DBMIO CALLED FOR WRTBLK CALL'
//!       STOP
//! 7000  CONTINUE
//!       RETURN
//!       END
//! ```
//!
//! The device layer (`DSGNOP`, `DSGNCL`, `DSGNWR`, `DSGNRD`) and the
//! `OPEN`/`CLOSE` of the delete path are supplied by the caller through
//! [`Device`], so this module owns only DBMIO's own FCB bookkeeping.

/// `MAXFCB` from `DSIOF.COM`.
pub const MAXFCB: usize = 89;

/// The device layer that `DBMIO` drives.
pub trait Device {
    /// `CALL DSGNOP`
    fn dsgnop(&mut self, ifilex: i32);
    /// `CALL DSGNCL`
    fn dsgncl(&mut self, ifilex: i32);
    /// `CALL DSGNWR`
    fn dsgnwr(&mut self, ifilex: i32);
    /// `CALL DSGNRD`
    fn dsgnrd(&mut self, ifilex: i32);
    /// `OPEN( IFILEX, FILE=MDSNAM(IFILEX), STATUS='UNKNOWN' )` followed by
    /// `CLOSE( IFILEX, STATUS='DELETE' )`.
    fn delete_file(&mut self, ifilex: i32);
}

/// The `DBMIO` opcodes.
pub const OP_OPEN: i32 = 1;
pub const OP_CLOSE: i32 = 2;
pub const OP_REWIND: i32 = 3;
pub const OP_WRITE: i32 = 4;
pub const OP_READ: i32 = 5;
pub const OP_POSITION: i32 = 6;
pub const OP_DELETE: i32 = 7;
pub const OP_WRTBLK: i32 = 8;
pub const OP_RDBLK: i32 = 9;

/// Why `DBMIO` refused to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbmioError {
    /// `OPCODE = 8`: `DBMIO CALLED FOR WRTBLK CALL`.
    WrtblkCall,
    /// `OPCODE = 9`: `DBMIO CALLED FOR RDBLK CALL`.
    RdblkCall,
    /// `OPCODE` outside 1..9, which the oracle's computed `GO TO` cannot
    /// reach.
    BadOpcode(i32),
}

/// The `/DBM/` and `/FCB/` state that `DBMIO` reads and writes.
#[derive(Debug, Clone)]
pub struct DbmIo {
    /// `COMMON / FCB / FCB(17,MAXFCB)`, stored row-major per file.
    pub fcb: Vec<[i32; 17]>,
    /// `IFILEX` from `DSIOF.COM`.
    pub ifilex: i32,
    /// `IOCODE` from `DSIOF.COM`.
    pub iocode: i32,
    /// `NBLOCK` from `DSIOF.COM`.
    pub nblock: i32,
}

impl Default for DbmIo {
    fn default() -> Self {
        Self::new()
    }
}

impl DbmIo {
    /// A zeroed `/FCB/` with `IFILEX = 1`.
    pub fn new() -> Self {
        Self {
            fcb: vec![[0i32; 17]; MAXFCB],
            ifilex: 1,
            iocode: 0,
            nblock: 0,
        }
    }

    /// One-based `FCB(i, IFILEX)`.
    #[inline]
    fn get(&self, i: i32) -> i32 {
        self.fcb[(self.ifilex - 1) as usize][(i - 1) as usize]
    }

    /// One-based `FCB(i, IFILEX) = v`.
    #[inline]
    fn set(&mut self, i: i32, v: i32) {
        self.fcb[(self.ifilex - 1) as usize][(i - 1) as usize] = v;
    }
}

impl DbmIo {
    /// Port of `SUBROUTINE DBMIO ( OPCODE )`.
    pub fn dbmio<D: Device>(&mut self, opcode: i32, dev: &mut D) -> Result<(), DbmioError> {
        match opcode {
            OP_OPEN => self.open(dev),
            OP_CLOSE => self.close(dev),
            OP_REWIND => self.rewind(dev),
            OP_WRITE => self.write(dev),
            OP_READ => self.read(dev),
            OP_POSITION => self.position(dev),
            OP_DELETE => self.delete(dev),
            OP_WRTBLK => return Err(DbmioError::WrtblkCall),
            OP_RDBLK => return Err(DbmioError::RdblkCall),
            other => return Err(DbmioError::BadOpcode(other)),
        }
        Ok(())
    }

    /// `100` — OPEN FILE ACCORDING TO IOCODE.
    fn open<D: Device>(&mut self, dev: &mut D) {
        dev.dsgnop(self.ifilex);
        self.set(15, 700 + self.iocode);
        self.set(1, self.iocode);

        match self.iocode {
            0 => {
                // 110: open and read the first block.
                self.set(4, self.nblock);
                self.position(dev);
            }
            1 => {
                // 111: open for write and return.
                self.set(4, self.nblock);
                self.set(5, self.nblock);
                self.set(6, self.nblock);
            }
            2 | 3 => {
                // 112/113: open and read the current block.
                self.nblock = self.get(4);
                if self.get(5) != 0 {
                    self.position(dev);
                } else {
                    self.nblock = 1;
                    self.set(4, self.nblock);
                    self.set(5, self.nblock);
                    self.set(6, self.nblock);
                }
            }
            _ => {
                // The oracle's IF chain falls through to 110 for any other
                // IOCODE, so mirror that.
                self.set(4, self.nblock);
                self.position(dev);
            }
        }
    }

    /// `200` — CLOSE.
    fn close<D: Device>(&mut self, dev: &mut D) {
        dev.dsgncl(self.ifilex);
        if self.iocode == 0 {
            self.set(4, 1);
        }
        let f15 = self.get(15);
        if f15 == 701 || f15 == 703 {
            self.set(4, self.get(4) - 1);
            self.set(6, self.get(6) - 1);
        }
        self.set(15, 0);
    }

    /// `300` — REWIND.
    fn rewind<D: Device>(&mut self, dev: &mut D) {
        self.set(4, 1);
        self.nblock = 1;
        let f15 = self.get(15);
        if f15 == 701 || f15 == 703 {
            return;
        }
        self.position(dev);
    }

    /// `400` — WRITE ONE BLOCK.
    fn write<D: Device>(&mut self, dev: &mut D) {
        dev.dsgnwr(self.ifilex);
        self.set(4, self.get(4) + 1);
        if self.get(4) > self.get(6) {
            self.set(6, self.get(4));
        }
    }

    /// `500` — READ ONE BLOCK.
    fn read<D: Device>(&mut self, dev: &mut D) {
        self.set(4, self.get(4) + 1);
        self.nblock = self.get(4);
        dev.dsgnrd(self.ifilex);
    }

    /// `600` — POSITION AND READ BLOCK `NBLOCK`.
    fn position<D: Device>(&mut self, dev: &mut D) {
        dev.dsgnrd(self.ifilex);
    }

    /// `700` — DELETE FILE.
    fn delete<D: Device>(&mut self, dev: &mut D) {
        dev.delete_file(self.ifilex);
        self.set(5, 0);
        self.set(6, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the device calls the way the Fortran stubs print them.
    #[derive(Default)]
    struct Recorder {
        log: Vec<String>,
    }

    impl Device for Recorder {
        fn dsgnop(&mut self, ifilex: i32) {
            self.log.push(format!("  CALL DSGNOP IFILEX={:>2}\n", ifilex));
        }
        fn dsgncl(&mut self, ifilex: i32) {
            self.log.push(format!("  CALL DSGNCL IFILEX={:>2}\n", ifilex));
        }
        fn dsgnwr(&mut self, ifilex: i32) {
            self.log.push(format!("  CALL DSGNWR IFILEX={:>2}\n", ifilex));
        }
        fn dsgnrd(&mut self, ifilex: i32) {
            self.log.push(format!("  CALL DSGNRD IFILEX={:>2}\n", ifilex));
        }
        fn delete_file(&mut self, _ifilex: i32) {}
    }

    const OPS: [i32; 15] = [1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 4, 5, 6, 7];
    const IOCS: [i32; 15] = [0, 1, 2, 2, 3, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0];
    const F15S: [i32; 15] = [0, 0, 0, 0, 0, 0, 701, 703, 700, 701, 700, 0, 0, 0, 0];
    const F4S: [i32; 15] = [0, 0, 5, 5, 5, 0, 9, 9, 9, 0, 0, 3, 3, 3, 0];
    const F5S: [i32; 15] = [0, 0, 7, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    const F6S: [i32; 15] = [0, 0, 7, 0, 7, 0, 9, 9, 9, 0, 0, 3, 3, 3, 0];
    const NBS: [i32; 15] = [4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    /// The exact fixed input of `parity/drivers/dbmio.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 0..15usize {
            let mut d = DbmIo::new();
            d.ifilex = 3;
            d.iocode = IOCS[k];
            d.nblock = NBS[k];
            d.set(15, F15S[k]);
            d.set(4, F4S[k]);
            d.set(5, F5S[k]);
            d.set(6, F6S[k]);

            let mut dev = Recorder::default();
            out.push_str(&format!(
                "CASE {:>2} OPCODE={:>2} IOCODE={:>2} NBLOCK={:>3}\n",
                k + 1,
                OPS[k],
                IOCS[k],
                NBS[k]
            ));
            d.dbmio(OPS[k], &mut dev).expect("driver opcodes are 1..7");
            for line in &dev.log {
                out.push_str(line);
            }
            out.push_str(&format!(
                "  OUT IFILEX={:>2} IOCODE={:>2} NBLOCK={:>3}\n",
                d.ifilex, d.iocode, d.nblock
            ));
            out.push_str("  FCB=");
            for i in 1..=15 {
                out.push_str(&format!("{:>4}", d.get(i)));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn dbmio_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dbmio_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmio.txt");
        assert_eq!(got, want, "DBMIO output differs from Fortran golden");
    }

    #[test]
    fn dbmio_rejects_the_wrtblk_and_rdblk_opcodes() {
        let mut d = DbmIo::new();
        let mut dev = Recorder::default();
        assert_eq!(d.dbmio(OP_WRTBLK, &mut dev), Err(DbmioError::WrtblkCall));
        assert_eq!(d.dbmio(OP_RDBLK, &mut dev), Err(DbmioError::RdblkCall));
        assert_eq!(d.dbmio(0, &mut dev), Err(DbmioError::BadOpcode(0)));
        assert!(dev.log.is_empty());
    }

    #[test]
    fn dbmio_open_for_write_sets_the_high_water_mark() {
        let mut d = DbmIo::new();
        d.iocode = 1;
        d.nblock = 12;
        let mut dev = Recorder::default();
        d.dbmio(OP_OPEN, &mut dev).unwrap();
        assert_eq!(d.get(1), 1);
        assert_eq!(d.get(4), 12);
        assert_eq!(d.get(5), 12);
        assert_eq!(d.get(6), 12);
        assert_eq!(d.get(15), 701);
        assert_eq!(dev.log, vec!["  CALL DSGNOP IFILEX= 1\n".to_string()]);
    }

    #[test]
    fn dbmio_close_rewinds_the_block_counters_for_701_and_703() {
        for f15 in [701, 703] {
            let mut d = DbmIo::new();
            d.iocode = 1;
            d.set(15, f15);
            d.set(4, 9);
            d.set(6, 9);
            let mut dev = Recorder::default();
            d.dbmio(OP_CLOSE, &mut dev).unwrap();
            assert_eq!(d.get(4), 8);
            assert_eq!(d.get(6), 8);
            assert_eq!(d.get(15), 0);
        }
    }

    #[test]
    fn dbmio_write_advances_and_raises_the_high_water_mark() {
        let mut d = DbmIo::new();
        d.set(4, 3);
        d.set(6, 3);
        let mut dev = Recorder::default();
        d.dbmio(OP_WRITE, &mut dev).unwrap();
        assert_eq!(d.get(4), 4);
        assert_eq!(d.get(6), 4);
    }

    #[test]
    fn dbmio_delete_clears_the_block_counters() {
        let mut d = DbmIo::new();
        d.set(5, 7);
        d.set(6, 7);
        let mut dev = Recorder::default();
        d.dbmio(OP_DELETE, &mut dev).unwrap();
        assert_eq!(d.get(5), 0);
        assert_eq!(d.get(6), 0);
    }
}
