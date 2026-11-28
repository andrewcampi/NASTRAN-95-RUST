//! Port of `mds/dbmdia.f` — dump the in-memory data base directory.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMDIA
//!       INCLUDE  'DSIOF.COM'
//!       INCLUDE  'ZZZZZZ.COM'
//!       COMMON / SYSTEM / ISYSBF, IWR
//!       INTEGER           SCRATCH(2)
//!       DATA              SCRATCH / 'SCRA','TCHX' /
//!       IBLKSZ = ISYSBF - 4
//!       ITOTI  = 0
//!       ITOTX  = 0
//!       WRITE ( IWR, 903 )
//!       DO 20 I = 1, 80
//!       IF ( I .EQ. 7 ) GO TO 20
//!       IF ( FCB( 9,I ) .EQ. 0 .AND. FCB( 5,I ) .EQ. 0 ) GO TO 20
//!       INDEX = FCB( 10, I )
//!       IINTB = 0
//!       IEXTB = 0
//!       IF ( FCB( 9,I ) .NE. 0 ) IINTB = MEM( INDEX+3 )
//!       ITOTI = ITOTI + IINTB
//!       IF ( FCB( 5,I ) .NE. 0 ) IEXTB = FCB(6,I) - FCB( 5,I) + 1
//!       IF ( IEXTB .GE. FCB( 7, IFILEX ) ) GO TO 20
//!       ITOTX = ITOTX + IEXTB
//!       IF ( FCB( 13,I ) .NE. 0 ) GO TO 15
//!       FCB( 13,I ) = SCRATCH(1)
//!       FCB( 14,I ) = SCRATCH(2)
//! 15    CONTINUE
//!       WRITE ( IWR, 904 ) I, FCB( 13,I ), FCB( 14,I ), FCB( 4,I )
//!      &,                  IINTB, IEXTB
//! 20    CONTINUE
//!       WRITE ( IWR, 905 ) ITOTI, ITOTX
//! 700   RETURN
//! 903   FORMAT(///,27X,' MEMORY DATA BASE DIRECTORY',//,
//!      &'    UNIT    NAME   CURRENT  IN-MEM'
//!      &,'   DISK ',/,
//!      &'                    BLOCK   BLOCKS'
//!      &,'  BLOCKS ',/)
//! 904   FORMAT(I7,3X,2A4,2X,I6,2X,I6,2X,I6 )
//! 905   FORMAT(/,' CURRENT IN-MEMORY BLOCKS =',I8
//!      &      ,/,' CURRENT DISK BLOCKS      =',I8 )
//!       END
//! ```
//!
//! `FCB`, `MEM`, `IFILEX` and `IWR` are `COMMON` in the oracle and are
//! explicit parameters here. `DBMDIA` mutates `FCB(13,I)`/`FCB(14,I)` for every
//! row it prints, so `fcb` is `&mut`.

/// The `FCB` row stride: `COMMON / FCB / FCB(17,MAXFCB)`.
pub const FCB_ROWS: usize = 17;

/// `MAXFCB` from `DSIOF.COM`.
pub const MAXFCB: usize = 89;

/// `DATA SCRATCH / 'SCRA','TCHX' /` — the placeholder name written into
/// `FCB(13,I)`/`FCB(14,I)` for a file that has no name yet.
pub const SCRATCH: [i32; 2] = [0x4152_4353, 0x5848_4354];

/// One-based `FCB(i, j)` as a zero-based slice index.
fn fcb_word(i: i32, j: i32) -> usize {
    (j as usize - 1) * FCB_ROWS + (i as usize - 1)
}

/// `FORMAT(///,27X,' MEMORY DATA BASE DIRECTORY',//, ...)`.
pub const HEADER: &str = concat!(
    "\n\n\n",
    "                            MEMORY DATA BASE DIRECTORY\n",
    "\n",
    "    UNIT    NAME   CURRENT  IN-MEM   DISK \n",
    "                    BLOCK   BLOCKS  BLOCKS \n",
    "\n",
);

/// Render one `A4` word the way the oracle stores it: four characters in
/// memory order, low byte first on a little-endian machine.
fn a4(w: i32) -> String {
    w.to_le_bytes().iter().map(|&c| c as char).collect()
}

/// Port of `SUBROUTINE DBMDIA`.
///
/// Returns the text the oracle writes to `IWR`. `fcb` is `COMMON / FCB /
/// FCB(17,MAXFCB)` and `mem` is `COMMON /ZZZZZZ/ MEM` (one-based, as in the
/// oracle). `ifilex` selects the `FCB` column whose `FCB(7,IFILEX)` value is
/// the disk-block threshold.
pub fn dbmdia(fcb: &mut [i32], mem: &[i32], ifilex: i32) -> String {
    // One-based MEM accessor, matching the Fortran subscripts.
    let m = |i: i32| (i - 1) as usize;

    let mut out = String::new();
    let mut itoti: i32 = 0;
    let mut itotx: i32 = 0;

    // WRITE ( IWR, 903 )
    out.push_str(HEADER);

    // DO 20 I = 1, 80
    for i in 1..=80i32 {
        // IF ( I .EQ. 7 ) GO TO 20
        if i == 7 {
            continue;
        }
        // IF ( FCB(9,I) .EQ. 0 .AND. FCB(5,I) .EQ. 0 ) GO TO 20
        if fcb[fcb_word(9, i)] == 0 && fcb[fcb_word(5, i)] == 0 {
            continue;
        }

        let index = fcb[fcb_word(10, i)];
        let mut iintb: i32 = 0;
        let mut iextb: i32 = 0;

        // IF ( FCB(9,I) .NE. 0 ) IINTB = MEM( INDEX+3 )
        if fcb[fcb_word(9, i)] != 0 {
            iintb = mem[m(index + 3)];
        }
        itoti += iintb;

        // IF ( FCB(5,I) .NE. 0 ) IEXTB = FCB(6,I) - FCB(5,I) + 1
        if fcb[fcb_word(5, i)] != 0 {
            iextb = fcb[fcb_word(6, i)] - fcb[fcb_word(5, i)] + 1;
        }
        // IF ( IEXTB .GE. FCB( 7, IFILEX ) ) GO TO 20
        if iextb >= fcb[fcb_word(7, ifilex)] {
            continue;
        }
        itotx += iextb;

        // IF ( FCB(13,I) .NE. 0 ) GO TO 15
        if fcb[fcb_word(13, i)] == 0 {
            fcb[fcb_word(13, i)] = SCRATCH[0];
            fcb[fcb_word(14, i)] = SCRATCH[1];
        }

        // WRITE ( IWR, 904 ) I, FCB(13,I), FCB(14,I), FCB(4,I), IINTB, IEXTB
        out.push_str(&format!(
            "{:>7}   {}{}  {:>6}  {:>6}  {:>6}\n",
            i,
            a4(fcb[fcb_word(13, i)]),
            a4(fcb[fcb_word(14, i)]),
            fcb[fcb_word(4, i)],
            iintb,
            iextb
        ));
    }

    // WRITE ( IWR, 905 ) ITOTI, ITOTX
    out.push_str(&format!(
        "\n CURRENT IN-MEMORY BLOCKS ={:>8}\n CURRENT DISK BLOCKS      ={:>8}\n",
        itoti, itotx
    ));

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exact fixed input of `parity/drivers/dbmdia.f`.
    fn driver_output() -> String {
        let mut mem = [0i32; 10];
        for (j, v) in mem.iter_mut().enumerate() {
            *v = (j as i32 + 1) * 10;
        }
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];

        fcb[fcb_word(7, 1)] = 5;
        // I = 1 : in-memory only.
        fcb[fcb_word(9, 1)] = 5;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(4, 1)] = 11;
        // I = 2 : disk only, above the threshold.
        fcb[fcb_word(5, 2)] = 10;
        fcb[fcb_word(6, 2)] = 20;
        fcb[fcb_word(4, 2)] = 22;
        // I = 3 : disk only, below the threshold.
        fcb[fcb_word(5, 3)] = 10;
        fcb[fcb_word(6, 3)] = 12;
        fcb[fcb_word(4, 3)] = 33;
        // I = 5 : in-memory, FCB(13) already set.
        fcb[fcb_word(9, 5)] = 7;
        fcb[fcb_word(10, 5)] = 2;
        fcb[fcb_word(4, 5)] = 55;
        fcb[fcb_word(13, 5)] = 0x4142_4344;
        fcb[fcb_word(14, 5)] = 0x4546_4748;
        // I = 7 : must be skipped even though it looks populated.
        fcb[fcb_word(9, 7)] = 9;
        fcb[fcb_word(5, 7)] = 9;

        let mut out = dbmdia(&mut fcb, &mem, 1);
        for i in [1, 3, 5, 7] {
            out.push_str(&format!(
                "AFTER FCB13={:08X} FCB14={:08X}\n",
                fcb[fcb_word(13, i)] as u32,
                fcb[fcb_word(14, i)] as u32
            ));
        }
        out
    }

    #[test]
    fn dbmdia_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dbmdia_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmdia.txt");
        assert_eq!(got, want, "DBMDIA output differs from Fortran golden");
    }

    #[test]
    fn dbmdia_installs_scratch_only_when_the_name_is_empty() {
        let mem = [0i32; 10];
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        fcb[fcb_word(7, 1)] = 5;
        fcb[fcb_word(9, 1)] = 5;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(9, 2)] = 5;
        fcb[fcb_word(10, 2)] = 1;
        fcb[fcb_word(13, 2)] = 0x4142_4344;
        fcb[fcb_word(14, 2)] = 0x4546_4748;

        dbmdia(&mut fcb, &mem, 1);

        assert_eq!(fcb[fcb_word(13, 1)], SCRATCH[0]);
        assert_eq!(fcb[fcb_word(14, 1)], SCRATCH[1]);
        // The pre-set name is left alone.
        assert_eq!(fcb[fcb_word(13, 2)], 0x4142_4344);
        assert_eq!(fcb[fcb_word(14, 2)], 0x4546_4748);
    }

    #[test]
    fn dbmdia_skips_unit_seven_and_empty_rows() {
        let mem = [0i32; 10];
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        fcb[fcb_word(7, 1)] = 5;
        // Unit 7 is populated but must never be printed.
        fcb[fcb_word(9, 7)] = 9;
        fcb[fcb_word(5, 7)] = 9;
        // Unit 4 has neither in-memory nor disk blocks.
        fcb[fcb_word(4, 4)] = 44;

        let out = dbmdia(&mut fcb, &mem, 1);

        assert!(!out.contains("      7 "));
        assert!(!out.contains("      4 "));
        // Nothing was printed, so both totals are zero.
        assert!(out.contains(" CURRENT IN-MEMORY BLOCKS =       0\n"));
        assert!(out.contains(" CURRENT DISK BLOCKS      =       0\n"));
        // The skipped rows were not given a SCRATCH name.
        assert_eq!(fcb[fcb_word(13, 7)], 0);
        assert_eq!(fcb[fcb_word(13, 4)], 0);
    }

    #[test]
    fn dbmdia_counts_in_memory_blocks_before_the_disk_threshold_test() {
        let mut mem = [0i32; 10];
        mem[3] = 40; // MEM(4), reached as MEM(INDEX+3) with INDEX = 1
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        fcb[fcb_word(7, 1)] = 5;
        // In-memory blocks plus disk blocks above the threshold: the row is
        // skipped, but ITOTI has already absorbed the in-memory count.
        fcb[fcb_word(9, 1)] = 5;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(5, 1)] = 10;
        fcb[fcb_word(6, 1)] = 20;

        let out = dbmdia(&mut fcb, &mem, 1);

        assert!(out.contains(" CURRENT IN-MEMORY BLOCKS =      40\n"));
        assert!(out.contains(" CURRENT DISK BLOCKS      =       0\n"));
    }
}
