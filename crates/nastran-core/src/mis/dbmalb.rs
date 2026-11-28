//! Port of `mds/dbmalb.f` — allocate a block from the `/DBM/` free chain.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMALB ( LENREQ, INDEX )
//! C     DBMALB - ALLOCATES A MEMORY BLOCK OF LENGTH "LENREQ"
//! C              FROM THE FREE CHAIN AND RETURNS THE
//! C              POINTER IN MEMORY FOR THE BLOCK IN "INDEX" (RELATIVE TO.
//! C              /DBM/.
//! C
//! C     EACH FREE BLOCK IN MEMORY HAS THE FOLLOWING FORMAT:
//! C         WORD 1  POINTER TO PREVIOUS FREE BLOCK (=0, IF FIRST)
//! C         WORD 2  POINTER TO NEXT FREE BLOCK (=0, IF END OF CHAIN)
//! C         WORD 3  NUMBER OF WORDS AVAILABLE IN THIS FREE BLOCK
//! C
//! C     NOTE:  IDBFRE POINTS TO THE FIRST FREE BLOCK OF THE CHAIN
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'ZZZZZZ.COM'
//!       NEXT  = IDBFRE
//!       IF ( IDBFRE .EQ. 0 ) GO TO 701
//! C  OBTAIN THE LENGTH OF THE FREE BLOCK
//! 10    LENAVL = MEM( NEXT + 2 )
//!       IF ( LENAVL .GE. LENREQ ) GO TO 100
//! C  MEMORY NOT AVAILABLE IN THIS BLOCK, CHECK FOR OTHER BLOCKS
//!       NEXT  = MEM( NEXT + 1 )
//! C  IF NO MORE FREE BLOCKS, RETURN WITH INDEX SET TO -1
//!       IF ( NEXT .EQ. 0 ) GO TO 701
//!       GO TO 10
//! C  RETURN POINTER FOR THIS BLOCK
//! 100   INDEX = NEXT
//!       IF ( LENREQ .NE. LENAVL ) GO TO 200
//! C  COME HERE WHEN REQUESTED BLOCK SAME SIZE AS FREE BLOCK
//!       NEXT  = MEM( NEXT+1 )
//!       IPREV = MEM(INDEX   )
//!       IF ( IPREV .EQ. 0 ) GO TO 110
//!       IF ( NEXT  .EQ. 0 ) GO TO 120
//! C  CONNECT THE PREVIOUS FREE BLOCK WITH THE NEXT FREE BLOCK
//!       MEM( IPREV+1 ) = NEXT
//!       MEM( NEXT    ) = IPREV
//!       GO TO 700
//! 110   IF ( NEXT .EQ. 0 ) GO TO 130
//! C  NO PREVIOUS BLOCK, SET IDBFRE TO POINT TO NEW FIRST FREE BLOCK
//!       IDBFRE = NEXT
//!       MEM( NEXT ) = 0
//!       GO TO 700
//! C  PREVIOUS BLOCK EXITS BUT BLOCK ALLOCATED WAS LAST IN CHAIN
//! 120   MEM( IPREV+1 ) = 0
//!       GO TO 700
//! C  NO MORE FREE BLOCKS EXIST, SET IDBFRE TO ZERO
//! 130   IDBFRE = 0
//!       GO TO 700
//! C  COME HERE WHEN FREE BLOCK HAS MORE SPACE THEN REQUESTED
//! 200   NEWIND = INDEX + LENREQ + 4
//!       IPREV  = MEM( INDEX  )
//!       NEXT   = MEM( INDEX+1)
//! C  CHECK TO DETERMINE IF ANY SPACE REMAINS
//!       IF ( ( LENAVL-LENREQ-4 ) .LE. 0 ) GO TO 240
//! C  RECOMPUTE FREE SPACE AND SET UP CHAIN WORDS
//!       MEM( NEWIND+2 ) = LENAVL - LENREQ - 4
//!       IF ( IPREV .EQ. 0 ) GO TO 210
//!       IF ( NEXT  .EQ. 0 ) GO TO 220
//! C  CONNECT TO PREVIOUS AND NEXT FREE BLOCK
//!       MEM( NEWIND  ) = IPREV
//!       MEM( NEWIND+1) = NEXT
//!       MEM( IPREV+1 ) = NEWIND
//!       MEM( NEXT    ) = NEWIND
//!       GO TO 700
//! 210   IF ( NEXT .EQ. 0 ) GO TO 230
//! C  NO PREVIOUS BLOCK, NEWLY CREATED BLOCK BECOMES THE FIRST FREE BLOCK
//!       IDBFRE         = NEWIND
//!       MEM( NEWIND  ) = 0
//!       MEM( NEWIND+1) = NEXT
//!       MEM( NEXT    ) = NEWIND
//!       GO TO 700
//! C  PREVIOUS BLOCK EXISTS BUT THE NEWLY CREATED BLOCK IS LAST
//! 220   MEM( IPREV+1 ) = NEWIND
//!       MEM( NEWIND  ) = IPREV
//!       MEM( NEWIND+1) = 0
//!       GO TO 700
//! C  NEW BLOCK IS THE ONLY FREE BLOCK
//! 230   IDBFRE  = NEWIND
//!       MEM( NEWIND  ) = 0
//!       MEM( NEWIND+1) = 0
//!       GO TO 700
//! C  FREE CHAIN IS EXHAUSTED
//! 240   IDBFRE = 0
//! 701   INDEX = -1
//!       RETURN
//! 700   CONTINUE
//!       RETURN
//!       END
//! ```
//!
//! `MEM` is `COMMON / ZZZZZZ / MEM(...)` and `IDBFRE` lives in
//! `COMMON /DBM/` (`DSIOF.COM`). Both are passed in explicitly here.

/// One-based `MEM(i)`.
#[inline]
fn mget(m: &[i32], i: i32) -> i32 {
    m[(i - 1) as usize]
}

/// One-based `MEM(i) = v`.
#[inline]
fn mset(m: &mut [i32], i: i32, v: i32) {
    m[(i - 1) as usize] = v;
}

/// Port of `SUBROUTINE DBMALB ( LENREQ, INDEX )`.
///
/// `mem` is the one-based `/ZZZZZZ/` memory array, `idbfre` is the head of
/// the free chain from `/DBM/`, and `index` receives the offset of the
/// allocated block (or `-1` when the request cannot be satisfied).
pub fn dbmalb(lenreq: i32, index: &mut i32, mem: &mut [i32], idbfre: &mut i32) {
    let mut next = *idbfre;
    if *idbfre == 0 {
        // 701
        *index = -1;
        return;
    }

    // 10: walk the free chain looking for a block that is big enough.
    let mut lenavl;
    loop {
        lenavl = mget(mem, next + 2);
        if lenavl >= lenreq {
            break;
        }
        next = mget(mem, next + 1);
        if next == 0 {
            // 701
            *index = -1;
            return;
        }
    }

    // 100: this is the block we will hand out.
    *index = next;
    if lenreq != lenavl {
        // 200: the free block is bigger than the request, so split it.
        let newind = *index + lenreq + 4;
        let iprev = mget(mem, *index);
        let next = mget(mem, *index + 1);

        // 55: no space remains after the split.
        if lenavl - lenreq - 4 <= 0 {
            // 240
            *idbfre = 0;
            *index = -1;
            return;
        }

        // 57: recompute the free space and set up the chain words.
        mset(mem, newind + 2, lenavl - lenreq - 4);

        if iprev == 0 {
            // 210
            if next == 0 {
                // 230: the new block is the only free block.
                *idbfre = newind;
                mset(mem, newind, 0);
                mset(mem, newind + 1, 0);
                return;
            }
            // 210: the new block becomes the first free block.
            *idbfre = newind;
            mset(mem, newind, 0);
            mset(mem, newind + 1, next);
            mset(mem, next, newind);
            return;
        }

        if next == 0 {
            // 220: previous block exists but the new block is last.
            mset(mem, iprev + 1, newind);
            mset(mem, newind, iprev);
            mset(mem, newind + 1, 0);
            return;
        }

        // 60: connect to the previous and the next free block.
        mset(mem, newind, iprev);
        mset(mem, newind + 1, next);
        mset(mem, iprev + 1, newind);
        mset(mem, next, newind);
        return;
    }

    // 100: the request exactly matches the free block, so unlink it.
    let next = mget(mem, next + 1);
    let iprev = mget(mem, *index);

    if iprev == 0 {
        // 110
        if next == 0 {
            // 130: no more free blocks exist.
            *idbfre = 0;
            return;
        }
        // 110: no previous block, so IDBFRE moves to the next free block.
        *idbfre = next;
        mset(mem, next, 0);
        return;
    }

    if next == 0 {
        // 120: previous block exists but the allocated block was last.
        mset(mem, iprev + 1, 0);
        return;
    }

    // 36: connect the previous free block with the next free block.
    mset(mem, iprev + 1, next);
    mset(mem, next, iprev);
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENS: [i32; 12] = [6, 10, 4, 20, 5, 3, 2, 1, 100, 0, 2, 8];

    /// The exact fixed input of `parity/drivers/dbmalb.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=12usize {
            let mut mem = vec![0i32; 200];
            let mut idbfre;
            if k == 10 {
                // Empty free chain.
                idbfre = 0;
            } else if k >= 11 {
                // A single free block at 1, 8 words long.
                idbfre = 1;
                mem[0] = 0;
                mem[1] = 0;
                mem[2] = 8;
            } else {
                // Four free blocks: 1/10, 20/6, 40/20, 70/4.
                idbfre = 1;
                mem[0] = 0;
                mem[1] = 20;
                mem[2] = 10;
                mem[19] = 1;
                mem[20] = 40;
                mem[21] = 6;
                mem[39] = 20;
                mem[40] = 70;
                mem[41] = 20;
                mem[69] = 40;
                mem[70] = 0;
                mem[71] = 4;
            }

            let lenreq = LENS[k - 1];
            let mut index = -99;
            out.push_str(&format!(
                "CASE {:>2} LENREQ={:>4} IDBFRE={:>3}\n",
                k, lenreq, idbfre
            ));
            dbmalb(lenreq, &mut index, &mut mem, &mut idbfre);
            out.push_str(&format!("  OUT INDEX={:>4} IDBFRE={:>3}\n", index, idbfre));
            for row in 0..4 {
                out.push_str("  MEM=");
                for i in 0..20 {
                    out.push_str(&format!("{:>4}", mem[row * 20 + i]));
                }
                out.push('\n');
            }
        }
        out
    }

    #[test]
    fn dbmalb_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dbmalb_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmalb.txt");
        assert_eq!(got, want, "DBMALB output differs from Fortran golden");
    }

    #[test]
    fn dbmalb_returns_minus_one_on_an_empty_chain() {
        let mut mem = vec![0i32; 32];
        let mut idbfre = 0;
        let mut index = 0;
        dbmalb(4, &mut index, &mut mem, &mut idbfre);
        assert_eq!(index, -1);
        assert_eq!(idbfre, 0);
    }

    #[test]
    fn dbmalb_returns_minus_one_when_nothing_fits() {
        let mut mem = vec![0i32; 32];
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 4;
        let mut idbfre = 1;
        let mut index = 0;
        dbmalb(9, &mut index, &mut mem, &mut idbfre);
        assert_eq!(index, -1);
        // The chain is left untouched.
        assert_eq!(idbfre, 1);
        assert_eq!(mem[2], 4);
    }

    #[test]
    fn dbmalb_exact_fit_unlinks_the_only_block() {
        let mut mem = vec![0i32; 32];
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 4;
        let mut idbfre = 1;
        let mut index = 0;
        dbmalb(4, &mut index, &mut mem, &mut idbfre);
        assert_eq!(index, 1);
        assert_eq!(idbfre, 0);
    }

    #[test]
    fn dbmalb_split_keeps_the_remainder_on_the_chain() {
        let mut mem = vec![0i32; 32];
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 10;
        let mut idbfre = 1;
        let mut index = 0;
        dbmalb(3, &mut index, &mut mem, &mut idbfre);
        assert_eq!(index, 1);
        // NEWIND = 1 + 3 + 4 = 8, with 10 - 3 - 4 = 3 words left.
        assert_eq!(idbfre, 8);
        assert_eq!(mem[7], 0);
        assert_eq!(mem[8], 0);
        assert_eq!(mem[9], 3);
    }

    #[test]
    fn dbmalb_split_with_no_remainder_exhausts_the_chain() {
        let mut mem = vec![0i32; 32];
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 7;
        let mut idbfre = 1;
        let mut index = 0;
        // 7 - 3 - 4 == 0, so the split leaves nothing behind.
        dbmalb(3, &mut index, &mut mem, &mut idbfre);
        assert_eq!(index, -1);
        assert_eq!(idbfre, 0);
    }
}
