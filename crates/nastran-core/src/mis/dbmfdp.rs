//! Port of `mds/dbmfdp.f` — dump the directory chain of a given file.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMFDP
//!       COMMON / SYSTEM / ISYSBF, IWR
//!       INCLUDE  'ZZZZZZ.COM'
//!       INCLUDE  'DSIOF.COM'
//!       IBASE  = LOCFX( MEM )
//!       IVAL2  = IBASE + FCB(  9, IFILEX )
//!       IVAL3  = IBASE + FCB( 10, IFILEX )
//!       IVAL4  = IBASE + FCB( 11, IFILEX )
//!       INDEX  = FCB( 10, IFILEX )
//!       LBLOCK = MEM( INDEX+3 )
//!       WRITE ( IWR, 902 ) IFILEX, IVAL2, IVAL3, IVAL4, FCB(12,IFILEX)
//!       WRITE ( IWR, 903 )
//!       NEXT = FCB(  9, IFILEX )
//!       ICNT = 0
//!       IF ( NEXT .EQ. 0 ) GO TO 25
//! 20    ICNT = ICNT + 1
//!       IF ( NEXT .EQ. 0 ) GO TO 30
//!       IVAL = IBASE + NEXT
//!       IVALP= IBASE + MEM(NEXT)
//!       IVALN= IBASE + MEM(NEXT+1)
//!       IF ( MEM( NEXT   ) .EQ. 0 ) IVALP = 0
//!       IF ( MEM( NEXT+1 ) .EQ. 0 ) IVALN = 0
//!       WRITE ( IWR, 904 )
//!      &       MEM(NEXT+3),MEM(NEXT+7),IVAL,IVALP,IVALN,MEM(NEXT+2)
//! 990   FORMAT( 12(8(1X,I8),/))
//!       NEXT = MEM( NEXT+1 )
//!       GO TO 20
//! 25    WRITE( IWR, 907 )
//! 30    CONTINUE
//!       WRITE( IWR, 908 )
//!       RETURN
//! 902   FORMAT(///,25X,' DUMP OF FILE CHAIN FOR UNIT=',I6,/
//!      &,14X,'( BLOCK ADDRESSES ARE IN WORDS,  BLOCK LENGTHS IN WORDS)',/
//!      &,/,7X,
//!      &' FIRST BLOCK ADDRESS   ',I12,'   LAST BLOCK ADDRESS      ',I12
//!      &,/,7X,
//!      &' CURRENT BLOCK ADDRESS ',I12,'   ORIGINAL BUFFER ADDRESS ',I12)
//! 903   FORMAT(/,
//!      & '  IN-MEM     BUFFER',/
//!      &,' BLOCK NO.  BLOCK NO  BLOCK ADDRESS  PREV. BLOCK   NEXT BLOCK '
//!      &,' LENGTH')
//! 904   FORMAT( I9,I11,5X,I12,7X,I12,5X,I12,I12)
//! 907   FORMAT(//' *************** NO BLOCK ALLOCATED TO FILE **********')
//! 908   FORMAT(///)
//!       END
//! ```
//!
//! `LOCFX( MEM )` is not part of the reference corpus, so the base address of
//! the in-memory data base is an explicit `ibase` parameter here. `FCB` and
//! `MEM` are `COMMON` in the oracle and are explicit parameters too.

/// The `FCB` row stride: `COMMON / FCB / FCB(17,MAXFCB)`.
pub const FCB_ROWS: usize = 17;

/// One-based `FCB(i, j)` as a zero-based slice index.
fn fcb_word(i: i32, j: i32) -> usize {
    (j as usize - 1) * FCB_ROWS + (i as usize - 1)
}

/// `FORMAT(///,25X,' DUMP OF FILE CHAIN FOR UNIT=',I6, ...)`.
pub const HEADER: &str = concat!(
    "\n\n\n",
    "                          DUMP OF FILE CHAIN FOR UNIT=",
);

/// The second and third records of format 902.
pub const HEADER_TAIL: &str = concat!(
    "\n",
    "              ( BLOCK ADDRESSES ARE IN WORDS,  BLOCK LENGTHS IN WORDS)\n",
    "\n",
);

/// `FORMAT(/, '  IN-MEM     BUFFER',/,' BLOCK NO.  BLOCK NO  BLOCK ADDRESS  PREV. BLOCK   NEXT BLOCK ',' LENGTH')`.
pub const COLUMNS: &str = concat!(
    "\n",
    "  IN-MEM     BUFFER\n",
    " BLOCK NO.  BLOCK NO  BLOCK ADDRESS  PREV. BLOCK   NEXT BLOCK  LENGTH\n",
);

/// `FORMAT(//' *************** NO BLOCK ALLOCATED TO FILE **********')`.
pub const NO_BLOCK: &str = "\n\n *************** NO BLOCK ALLOCATED TO FILE **********\n";

/// `FORMAT(///)` — three record terminators plus the empty record the
/// format leaves behind, so four newlines.
pub const TRAILER: &str = "\n\n\n\n";

/// Port of `SUBROUTINE DBMFDP`.
///
/// Returns the text the oracle writes to `IWR`. `fcb` is `COMMON / FCB /
/// FCB(17,MAXFCB)`, `mem` is `COMMON /ZZZZZZ/ MEM` (one-based, as in the
/// oracle) and `ibase` is the value `LOCFX( MEM )` would return.
pub fn dbmfdp(fcb: &[i32], mem: &[i32], ifilex: i32, ibase: i32) -> String {
    // One-based MEM accessor, matching the Fortran subscripts.
    let m = |i: i32| (i - 1) as usize;

    let ival2 = ibase + fcb[fcb_word(9, ifilex)];
    let ival3 = ibase + fcb[fcb_word(10, ifilex)];
    let ival4 = ibase + fcb[fcb_word(11, ifilex)];

    let mut out = String::new();

    // WRITE ( IWR, 902 ) IFILEX, IVAL2, IVAL3, IVAL4, FCB(12,IFILEX)
    out.push_str(HEADER);
    out.push_str(&format!("{:>6}", ifilex));
    out.push_str(HEADER_TAIL);
    out.push_str(&format!(
        "        FIRST BLOCK ADDRESS   {:>12}   LAST BLOCK ADDRESS      {:>12}\n",
        ival2, ival3
    ));
    out.push_str(&format!(
        "        CURRENT BLOCK ADDRESS {:>12}   ORIGINAL BUFFER ADDRESS {:>12}\n",
        ival4,
        fcb[fcb_word(12, ifilex)]
    ));

    // WRITE ( IWR, 903 )
    out.push_str(COLUMNS);

    // NEXT = FCB( 9, IFILEX ) ; ICNT = 0
    let mut next = fcb[fcb_word(9, ifilex)];
    if next == 0 {
        // 25: WRITE( IWR, 907 )
        out.push_str(NO_BLOCK);
    } else {
        loop {
            // 20: ICNT = ICNT + 1 ; IF ( NEXT .EQ. 0 ) GO TO 30
            if next == 0 {
                break;
            }
            let ival = ibase + next;
            let mut ivalp = ibase + mem[m(next)];
            let mut ivaln = ibase + mem[m(next + 1)];
            if mem[m(next)] == 0 {
                ivalp = 0;
            }
            if mem[m(next + 1)] == 0 {
                ivaln = 0;
            }
            // WRITE ( IWR, 904 ) MEM(NEXT+3), MEM(NEXT+7), IVAL, IVALP,
            //                    IVALN, MEM(NEXT+2)
            out.push_str(&format!(
                "{:>9}{:>11}     {:>12}       {:>12}     {:>12}{:>12}\n",
                mem[m(next + 3)],
                mem[m(next + 7)],
                ival,
                ivalp,
                ivaln,
                mem[m(next + 2)]
            ));
            next = mem[m(next + 1)];
        }
    }

    // 30: WRITE( IWR, 908 )
    out.push_str(TRAILER);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exact fixed input of `parity/drivers/dbmfdp.f`.
    fn driver_output() -> String {
        let f9 = [1, 0];
        let mut out = String::new();
        for (k, &first) in f9.iter().enumerate() {
            let mut mem = [0i32; 40];
            // Block 1 at MEM(1..8), block 9 at MEM(9..16), block 17 at
            // MEM(17..24).
            mem[0] = 0;
            mem[1] = 9;
            mem[2] = 100;
            mem[3] = 11;
            mem[7] = 77;
            mem[8] = 1;
            mem[9] = 17;
            mem[10] = 200;
            mem[11] = 12;
            mem[15] = 88;
            mem[16] = 9;
            mem[17] = 0;
            mem[18] = 300;
            mem[19] = 13;
            mem[23] = 99;

            let mut fcb = vec![0i32; FCB_ROWS * 2];
            fcb[fcb_word(9, 1)] = first;
            fcb[fcb_word(10, 1)] = 1;
            fcb[fcb_word(11, 1)] = 21;
            fcb[fcb_word(12, 1)] = 3;

            out.push_str(&format!("CASE {}\n", k + 1));
            out.push_str(&dbmfdp(&fcb, &mem, 1, 1000));
        }
        out
    }

    #[test]
    fn dbmfdp_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dbmfdp_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmfdp.txt");
        assert_eq!(got, want, "DBMFDP output differs from Fortran golden");
    }

    #[test]
    fn dbmfdp_walks_the_whole_chain() {
        let mut mem = [0i32; 40];
        mem[0] = 0;
        mem[1] = 9;
        mem[2] = 100;
        mem[3] = 11;
        mem[7] = 77;
        mem[8] = 1;
        mem[9] = 17;
        mem[10] = 200;
        mem[11] = 12;
        mem[15] = 88;
        mem[16] = 9;
        mem[17] = 0;
        mem[18] = 300;
        mem[19] = 13;
        mem[23] = 99;

        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 1;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(11, 1)] = 21;
        fcb[fcb_word(12, 1)] = 3;

        let out = dbmfdp(&fcb, &mem, 1, 1000);
        let rows: Vec<&str> = out
            .lines()
            .filter(|l| {
                let f: Vec<&str> = l.split_whitespace().collect();
                f.len() == 6 && f.iter().all(|t| t.parse::<i64>().is_ok())
            })
            .collect();
        assert_eq!(rows.len(), 3, "expected three chain rows, got {out}");
        assert!(out.contains("       11         77             1001"));
        assert!(out.contains("       13         99             1017"));
    }

    #[test]
    fn dbmfdp_zeroes_a_null_neighbour_address() {
        let mut mem = [0i32; 40];
        // A single block with no previous and no next block.
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 7;
        mem[3] = 1;
        mem[7] = 2;

        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 1;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(11, 1)] = 1;

        let out = dbmfdp(&fcb, &mem, 1, 1000);
        // Both PREV. BLOCK and NEXT BLOCK print as 0, not IBASE + 0.
        assert!(out.contains("        1          2             1001                  0                0           7\n"));
    }

    #[test]
    fn dbmfdp_reports_an_unallocated_file() {
        let mem = [0i32; 40];
        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 0;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(11, 1)] = 21;

        let out = dbmfdp(&fcb, &mem, 1, 1000);
        assert!(out.contains(" *************** NO BLOCK ALLOCATED TO FILE **********\n"));
        // No chain rows were printed.
        assert!(!out.contains("BLOCK NO.  BLOCK NO  BLOCK ADDRESS  PREV. BLOCK   NEXT BLOCK  LENGTH\n        "));
    }
}
