//! Port of `mds/dbmrel.f` — release the in-memory blocks of a file.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMREL
//!       INCLUDE   'DSIOF.COM'
//!       INCLUDE   'ZZZZZZ.COM'
//!       COMMON / SYSTEM / ISYSBF, IWR
//!       IF ( FCB( 9, IFILEX ) .EQ. 0 .OR. FCB( 10, IFILEX ) .EQ. 0 )
//!      &    GO TO 701
//!       IF ( IDBFRE .NE. 0 ) GO TO 10
//!       IDBFRE = FCB( 9, IFILEX )
//!       GO TO 777
//! 10    CONTINUE
//!       IF ( FCB( 9, IFILEX ) .EQ. FCB( 10, IFILEX ) ) GO TO 20
//!       ISAVE          = IDBFRE
//!       IDBFRE         = FCB(  9, IFILEX )
//!       MEM( ISAVE )   = FCB( 10, IFILEX )
//!       INDEX          = FCB( 10, IFILEX )
//!       MEM( INDEX+1 ) = ISAVE
//!       GO TO 777
//! 20    CONTINUE
//!       ISAVE          = IDBFRE
//!       IDBFRE         = FCB(  9, IFILEX )
//!       MEM( ISAVE )   = IDBFRE
//!       MEM( IDBFRE+1) = ISAVE
//!       GO TO 777
//! 701   WRITE( IWR, 901 )
//! 901   FORMAT(///,' ERROR IN ATTEMPT TO FREE BLOCKS TO FREE CHAIN',
//!      &       /,' CONTENTS OF THE DIRECTORY ARE AS FOLLOWS')
//!       CALL DBMDMP
//!       CALL MESAGE ( -61, 0, 0 )
//! 777   CONTINUE
//!       FCB(  9, IFILEX ) = 0
//!       FCB( 10, IFILEX ) = 0
//!       FCB( 11, IFILEX ) = 0
//!       RETURN
//!       END
//! ```
//!
//! `FCB`, `MEM`, `IDBFRE` and `IFILEX` are `COMMON` in the oracle and are
//! explicit parameters here. The three external effects — the `IWR` write, the
//! `DBMDMP` directory dump and the `MESAGE` error report — go through
//! [`DbmRelIo`] so the parity test can record them in order.

/// The `FCB` row stride: `COMMON / FCB / FCB(17,MAXFCB)`.
pub const FCB_ROWS: usize = 17;

/// One-based `FCB(i, j)` as a zero-based slice index.
fn fcb_word(i: i32, j: i32) -> usize {
    (j as usize - 1) * FCB_ROWS + (i as usize - 1)
}

/// The external effects `DBMREL` has on the outside world.
pub trait DbmRelIo {
    /// `WRITE( IWR, ... )`.
    fn iwr(&mut self, text: &str);
    /// `CALL DBMDMP` — dump the in-memory directory.
    fn dbmdmp(&mut self);
    /// `CALL MESAGE( NO, PARM, NAME )`.
    fn mesage(&mut self, no: i32, parm: i32, name: i32);
}

/// The text of `FORMAT(///,' ERROR IN ATTEMPT TO FREE BLOCKS TO FREE CHAIN',
/// /,' CONTENTS OF THE DIRECTORY ARE AS FOLLOWS')`.
pub const FREE_ERROR: &str = "\n\n\n ERROR IN ATTEMPT TO FREE BLOCKS TO FREE CHAIN\n \
                              CONTENTS OF THE DIRECTORY ARE AS FOLLOWS\n";

/// Port of `SUBROUTINE DBMREL`.
///
/// `fcb` is `COMMON / FCB / FCB(17,MAXFCB)`, `mem` is `COMMON /ZZZZZZ/ MEM`
/// (one-based, as in the oracle), `idbfre` is the head of the free chain and
/// `ifilex` selects the `FCB` column.
pub fn dbmrel(
    fcb: &mut [i32],
    mem: &mut [i32],
    idbfre: &mut i32,
    ifilex: i32,
    io: &mut dyn DbmRelIo,
) {
    // One-based MEM accessor, matching the Fortran subscripts.
    let m = |i: i32| (i - 1) as usize;

    let f9 = fcb_word(9, ifilex);
    let f10 = fcb_word(10, ifilex);
    let f11 = fcb_word(11, ifilex);

    // IF ( FCB(9,IFILEX) .EQ. 0 .OR. FCB(10,IFILEX) .EQ. 0 ) GO TO 701
    if fcb[f9] == 0 || fcb[f10] == 0 {
        // 701: WRITE( IWR, 901 ) ; CALL DBMDMP ; CALL MESAGE( -61, 0, 0 )
        io.iwr(FREE_ERROR);
        io.dbmdmp();
        io.mesage(-61, 0, 0);
    } else if *idbfre == 0 {
        // Free chain is empty, this chain becomes the free chain.
        *idbfre = fcb[f9];
    } else if fcb[f9] == fcb[f10] {
        // 20: the file had only one block allocated to it.
        let isave = *idbfre;
        *idbfre = fcb[f9];
        mem[m(isave)] = *idbfre;
        mem[m(*idbfre + 1)] = isave;
    } else {
        // 10: splice the freed chain in front of the existing free chain.
        let isave = *idbfre;
        *idbfre = fcb[f9];
        mem[m(isave)] = fcb[f10];
        let index = fcb[f10];
        mem[m(index + 1)] = isave;
    }

    // 777: the file no longer owns any blocks.
    fcb[f9] = 0;
    fcb[f10] = 0;
    fcb[f11] = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the external effects in the order the oracle produces them.
    #[derive(Default)]
    struct Recorder {
        out: String,
    }

    impl DbmRelIo for Recorder {
        fn iwr(&mut self, text: &str) {
            self.out.push_str(text);
        }
        fn dbmdmp(&mut self) {
            self.out.push_str("  DBMDMP CALLED\n");
        }
        fn mesage(&mut self, no: i32, parm: i32, name: i32) {
            self.out.push_str(&format!(
                "  MESAGE NO={:>5} PARM={:>3} NAME={:>3}\n",
                no, parm, name
            ));
        }
    }

    /// The exact fixed input of `parity/drivers/dbmrel.f`.
    fn driver_output() -> String {
        let f9 = [0, 5, 5, 5, 5];
        let f10 = [7, 0, 7, 7, 5];
        let fre = [0, 0, 0, 3, 3];

        let mut out = String::new();
        for k in 0..5 {
            let mut mem: Vec<i32> = (101..=110).collect();
            let mut fcb = vec![0i32; FCB_ROWS * 2];
            fcb[fcb_word(9, 1)] = f9[k];
            fcb[fcb_word(10, 1)] = f10[k];
            fcb[fcb_word(11, 1)] = 999;
            let mut idbfre = fre[k];

            out.push_str(&format!(
                "CASE {} IN  F9={:>3} F10={:>3} IDBFRE={:>3}\n",
                k + 1,
                f9[k],
                f10[k],
                fre[k]
            ));

            let mut rec = Recorder::default();
            dbmrel(&mut fcb, &mut mem, &mut idbfre, 1, &mut rec);
            out.push_str(&rec.out);

            out.push_str(&format!(
                "  OUT IDBFRE={:>3} F9={:>3} F10={:>3} F11={:>3}\n",
                idbfre,
                fcb[fcb_word(9, 1)],
                fcb[fcb_word(10, 1)],
                fcb[fcb_word(11, 1)]
            ));
            out.push_str("  MEM=");
            for v in &mem[..10] {
                out.push_str(&format!(" {:>4}", v));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn dbmrel_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dbmrel_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmrel.txt");
        assert_eq!(got, want, "DBMREL output differs from Fortran golden");
    }

    #[test]
    fn dbmrel_reports_a_zero_block_pointer() {
        let mut mem = vec![0i32; 10];
        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 0;
        fcb[fcb_word(10, 1)] = 7;
        let mut idbfre = 0;
        let mut rec = Recorder::default();

        dbmrel(&mut fcb, &mut mem, &mut idbfre, 1, &mut rec);

        assert!(rec.out.contains("ERROR IN ATTEMPT TO FREE BLOCKS TO FREE CHAIN"));
        assert!(rec.out.contains("DBMDMP CALLED"));
        assert!(rec.out.contains("MESAGE NO=  -61 PARM=  0 NAME=  0"));
        // The error path still falls through to 777 and clears the FCB.
        assert_eq!(fcb[fcb_word(9, 1)], 0);
        assert_eq!(fcb[fcb_word(10, 1)], 0);
        assert_eq!(fcb[fcb_word(11, 1)], 0);
    }

    #[test]
    fn dbmrel_adopts_the_chain_when_the_free_chain_is_empty() {
        let mut mem = vec![0i32; 10];
        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 5;
        fcb[fcb_word(10, 1)] = 7;
        let mut idbfre = 0;
        let mut rec = Recorder::default();

        dbmrel(&mut fcb, &mut mem, &mut idbfre, 1, &mut rec);

        assert_eq!(idbfre, 5);
        // MEM is untouched on this path.
        assert!(mem.iter().all(|&v| v == 0));
        assert!(rec.out.is_empty());
    }

    #[test]
    fn dbmrel_splices_a_multi_block_chain() {
        let mut mem = vec![0i32; 10];
        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 5;
        fcb[fcb_word(10, 1)] = 7;
        let mut idbfre = 3;
        let mut rec = Recorder::default();

        dbmrel(&mut fcb, &mut mem, &mut idbfre, 1, &mut rec);

        assert_eq!(idbfre, 5);
        // MEM(ISAVE) = FCB(10) and MEM(INDEX+1) = ISAVE.
        assert_eq!(mem[2], 7);
        assert_eq!(mem[7], 3);
    }

    #[test]
    fn dbmrel_links_a_single_block_file_to_itself() {
        let mut mem = vec![0i32; 10];
        let mut fcb = vec![0i32; FCB_ROWS * 2];
        fcb[fcb_word(9, 1)] = 5;
        fcb[fcb_word(10, 1)] = 5;
        let mut idbfre = 3;
        let mut rec = Recorder::default();

        dbmrel(&mut fcb, &mut mem, &mut idbfre, 1, &mut rec);

        assert_eq!(idbfre, 5);
        assert_eq!(mem[2], 5);
        assert_eq!(mem[5], 3);
    }
}
