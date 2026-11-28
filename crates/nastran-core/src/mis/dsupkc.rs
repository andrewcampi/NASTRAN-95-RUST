//! Port of `mds/dsupkc.f` — convert a packed word between data base types.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSUPKC ( ITIN, ITOUT, A, B )
//!         COMMON / SYSTEM / ISYSBF, IWR
//!         REAL               A(4), B(4), AA(4), BB(4)
//!         INTEGER           NWORDS(4)
//!         REAL              RS1, RS2
//!         DOUBLE PRECISION  RD1, RD2, RDI1, RDI2
//!         EQUIVALENCE       (AA,RS1,RD1), (BB,RS2,RD2)
//!         EQUIVALENCE       ( AA(3), RDI1 ), ( BB(3), RDI2 )
//!         DATA              NWORDS / 1,2,2,4/
//!         IWRD1   = NWORDS( ITIN )
//!         IF ( ITIN .NE. ITOUT ) GO TO 20
//!         DO 10 K = 1, IWRD1
//!         B( K )  = A( K )
//! 10      CONTINUE
//!         GO TO 7777
//! 20      IF ( ITOUT .GT. 64 ) GO TO 30
//!         ITOUT2 = ITOUT
//!         IWRD2  = NWORDS( ITOUT )
//!         SSIGN  = 1.0
//!         GO TO 40
//! 30      ITOUT2 = ITOUT - 64
//!         IWRD2  = NWORDS( ITOUT2 )
//!         SSIGN  = -1.0
//! 40      DO 50 K = 1, IWRD1
//!         AA( K ) = A( K )
//! 50      CONTINUE
//!         GO TO ( 1000, 2000, 3000, 4000 ), ITIN
//! 1000    GO TO ( 1100, 1200, 1300, 1400 ), ITOUT2
//! 1100    RS2 = SSIGN * RS1
//!         GO TO 7000
//! 1200    RD2 = SSIGN * RS1
//!         GO TO 7000
//! 1300    BB( 1 ) = SSIGN * RS1
//!         BB( 2 ) = 0.
//!         GO TO 7000
//! 1400    RD2 = SSIGN * RS1
//!         RDI2 = 0.
//!         GO TO 7000
//! 2000    GO TO ( 2100, 2200, 2300, 2400 ), ITOUT2
//! 2100    RS2 = SSIGN * RD1
//!         GO TO 7000
//! 2200    RD2 = SSIGN * RD1
//!         GO TO 7000
//! 2300    BB( 1 ) = SSIGN * RD1
//!         BB( 2 ) = 0.
//!         GO TO 7000
//! 2400    RD2 = SSIGN * RD1
//!         RDI2 = 0.
//!         GO TO 7000
//! 3000    GO TO ( 3100, 3200, 3300, 3400 ), ITOUT2
//! 3100    RS2 = SSIGN * AA( 1 )
//!         GO TO 7000
//! 3200    RD2 = SSIGN * AA( 1 )
//!         GO TO 7000
//! 3300    BB( 1 ) = SSIGN * AA( 1 )
//!         BB( 2 ) = SSIGN * AA( 2 )
//!         GO TO 7000
//! 3400    RD2 = SSIGN * AA( 1 )
//!         RDI2 = SSIGN * AA( 2 )
//!         GO TO 7000
//! 4000    GO TO ( 4100, 4200, 4300, 4400 ), ITOUT2
//! 4100    RS2 = SSIGN * RD1
//!         GO TO 7000
//! 4200    RD2 = SSIGN * RD1
//!         GO TO 7000
//! 4300    BB( 1 ) = SSIGN * RD1
//!         BB( 2 ) = SSIGN * RDI1
//!         GO TO 7000
//! 4400    RD2 = SSIGN * RD1
//!         RDI2 = SSIGN * RDI1
//!         GO TO 7000
//! 7000    DO 7200 K = 1, IWRD2
//!         B( K ) = BB( K )
//! 7200    CONTINUE
//! 7777    RETURN
//!         END
//! ```
//!
//! `A` and `B` are carried as raw 32-bit words so the `EQUIVALENCE` overlay
//! (`AA`/`RS1`/`RD1`/`RDI1` and `BB`/`RS2`/`RD2`/`RDI2`) is reproduced
//! exactly, including the mixed-precision products the oracle performs.

/// `NWORDS` from the `DATA` statement: words per data base type.
pub const NWORDS: [i32; 4] = [1, 2, 2, 4];

/// The `REAL*4` view of word 0 of a packed word.
#[inline]
fn rs(w: &[u32; 4]) -> f32 {
    f32::from_bits(w[0])
}

/// The `DOUBLE PRECISION` view of words 0..1 of a packed word.
#[inline]
fn rd(w: &[u32; 4]) -> f64 {
    f64::from_bits(((w[1] as u64) << 32) | w[0] as u64)
}

/// The `DOUBLE PRECISION` view of words 2..3 of a packed word.
#[inline]
fn rdi(w: &[u32; 4]) -> f64 {
    f64::from_bits(((w[3] as u64) << 32) | w[2] as u64)
}

/// Store a `REAL*4` into word 0.
#[inline]
fn set_rs(w: &mut [u32; 4], v: f32) {
    w[0] = v.to_bits();
}

/// Store a `DOUBLE PRECISION` into words 0..1.
#[inline]
fn set_rd(w: &mut [u32; 4], v: f64) {
    let b = v.to_bits();
    w[0] = b as u32;
    w[1] = (b >> 32) as u32;
}

/// Store a `DOUBLE PRECISION` into words 2..3.
#[inline]
fn set_rdi(w: &mut [u32; 4], v: f64) {
    let b = v.to_bits();
    w[2] = b as u32;
    w[3] = (b >> 32) as u32;
}

/// Port of `SUBROUTINE DSUPKC ( ITIN, ITOUT, A, B )`.
///
/// `itin`/`itout` are the data base word types (1 = real*4, 2 = real*8,
/// 3 = complex*8, 4 = complex*16); an `itout` above 64 means "same type,
/// negated". `a` and `b` are the raw 32-bit words of the caller's `REAL`
/// arrays.
pub fn dsupkc(itin: i32, itout: i32, a: &[u32; 4], b: &mut [u32; 4]) {
    let iwrd1 = NWORDS[(itin - 1) as usize];

    if itin == itout {
        // 10: same type, straight copy of IWRD1 words.
        for k in 0..iwrd1 as usize {
            b[k] = a[k];
        }
        return;
    }

    // 20/30: pick the destination type and the sign.
    let (itout2, iwrd2, ssign) = if itout > 64 {
        (itout - 64, NWORDS[(itout - 64 - 1) as usize], -1.0f32)
    } else {
        (itout, NWORDS[(itout - 1) as usize], 1.0f32)
    };

    // 40: AA( K ) = A( K ) for K = 1, IWRD1 -- the rest of AA is untouched,
    // exactly as in the oracle.
    let mut aa = [0u32; 4];
    for k in 0..iwrd1 as usize {
        aa[k] = a[k];
    }
    let mut bb = [0u32; 4];

    // The oracle's computed GO TO on ITIN, then on ITOUT2.
    match (itin, itout2) {
        // 1000: source is REAL*4.
        (1, 1) => set_rs(&mut bb, ssign * rs(&aa)),
        (1, 2) => set_rd(&mut bb, (ssign * rs(&aa)) as f64),
        (1, 3) => {
            set_rs(&mut bb, ssign * rs(&aa));
            bb[1] = 0.0f32.to_bits();
        }
        (1, 4) => {
            set_rd(&mut bb, (ssign * rs(&aa)) as f64);
            set_rdi(&mut bb, 0.0f64);
        }
        // 2000: source is REAL*8.
        (2, 1) => set_rs(&mut bb, ((ssign as f64) * rd(&aa)) as f32),
        (2, 2) => set_rd(&mut bb, (ssign as f64) * rd(&aa)),
        (2, 3) => {
            set_rs(&mut bb, ((ssign as f64) * rd(&aa)) as f32);
            bb[1] = 0.0f32.to_bits();
        }
        (2, 4) => {
            set_rd(&mut bb, (ssign as f64) * rd(&aa));
            set_rdi(&mut bb, 0.0f64);
        }
        // 3000: source is COMPLEX*8 (two REAL*4 words).
        (3, 1) => set_rs(&mut bb, ssign * rs(&aa)),
        (3, 2) => set_rd(&mut bb, (ssign * rs(&aa)) as f64),
        (3, 3) => {
            set_rs(&mut bb, ssign * rs(&aa));
            bb[1] = (ssign * f32::from_bits(aa[1])).to_bits();
        }
        (3, 4) => {
            set_rd(&mut bb, (ssign * rs(&aa)) as f64);
            set_rdi(&mut bb, (ssign * f32::from_bits(aa[1])) as f64);
        }
        // 4000: source is COMPLEX*16 (two DOUBLE PRECISION words).
        (4, 1) => set_rs(&mut bb, ((ssign as f64) * rd(&aa)) as f32),
        (4, 2) => set_rd(&mut bb, (ssign as f64) * rd(&aa)),
        (4, 3) => {
            set_rs(&mut bb, ((ssign as f64) * rd(&aa)) as f32);
            bb[1] = (((ssign as f64) * rdi(&aa)) as f32).to_bits();
        }
        (4, 4) => {
            set_rd(&mut bb, (ssign as f64) * rd(&aa));
            set_rdi(&mut bb, (ssign as f64) * rdi(&aa));
        }
        _ => unreachable!("ITIN/ITOUT2 outside 1..4"),
    }

    // 7000: B( K ) = BB( K ) for K = 1, IWRD2.
    for k in 0..iwrd2 as usize {
        b[k] = bb[k];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exact fixed input of `parity/drivers/dsupkc.f`.
    fn driver_output() -> String {
        let itins = [1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 1, 2, 3, 4];
        let itouts = [1, 2, 3, 4, 1, 2, 3, 4, 1, 2, 3, 4, 1, 2, 3, 4, 65, 66, 67, 68];

        let mut out = String::new();
        for group in 1..=2 {
            let a: [u32; 4] = if group == 1 {
                // A laid out as four REAL*4 words: 1.5, 2.5, 3.5, 4.5.
                [1.5f32, 2.5, 3.5, 4.5].map(|v| v.to_bits())
            } else {
                // A laid out as two DOUBLE PRECISION words: 1.5d0, 2.5d0.
                let d1 = 1.5f64.to_bits();
                let d2 = 2.5f64.to_bits();
                [d1 as u32, (d1 >> 32) as u32, d2 as u32, (d2 >> 32) as u32]
            };

            for k in 0..20 {
                let mut b = [0u32; 4];
                out.push_str(&format!(
                    "GROUP {} CASE {:>2} ITIN={:>2} ITOUT={:>3}\n",
                    group,
                    k + 1,
                    itins[k],
                    itouts[k]
                ));
                dsupkc(itins[k], itouts[k], &a, &mut b);
                out.push_str(&format!(
                    "  A= {:08X} {:08X} {:08X} {:08X}\n",
                    a[0], a[1], a[2], a[3]
                ));
                out.push_str(&format!(
                    "  B= {:08X} {:08X} {:08X} {:08X}\n",
                    b[0], b[1], b[2], b[3]
                ));
            }
        }
        out
    }

    #[test]
    fn dsupkc_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsupkc_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsupkc.txt");
        assert_eq!(got, want, "DSUPKC output differs from Fortran golden");
    }

    #[test]
    fn dsupkc_identity_copies_only_iwrd1_words() {
        let a = [1.5f32.to_bits(), 2.5f32.to_bits(), 3.5f32.to_bits(), 4.5f32.to_bits()];
        let mut b = [0u32; 4];
        dsupkc(1, 1, &a, &mut b);
        // Type 1 is one word wide, so B(2..4) are left alone.
        assert_eq!(b, [a[0], 0, 0, 0]);
    }

    #[test]
    fn dsupkc_negates_when_itout_exceeds_64() {
        let a = [1.5f32.to_bits(), 0, 0, 0];
        let mut b = [0u32; 4];
        dsupkc(1, 65, &a, &mut b);
        assert_eq!(f32::from_bits(b[0]), -1.5);
    }

    #[test]
    fn dsupkc_widens_real4_to_real8_in_single_precision_first() {
        // 0.1f32 widened through f64 must keep the f32 value, not 0.1d0.
        let a = [0.1f32.to_bits(), 0, 0, 0];
        let mut b = [0u32; 4];
        dsupkc(1, 2, &a, &mut b);
        let got = f64::from_bits(((b[1] as u64) << 32) | b[0] as u64);
        assert_eq!(got, 0.1f32 as f64);
        assert_ne!(got, 0.1f64);
    }

    #[test]
    fn dsupkc_narrows_real8_to_real4_after_the_double_product() {
        let d = 1.0f64 / 3.0f64;
        let bits = d.to_bits();
        let a = [bits as u32, (bits >> 32) as u32, 0, 0];
        let mut b = [0u32; 4];
        dsupkc(2, 1, &a, &mut b);
        assert_eq!(f32::from_bits(b[0]), (d as f32));
    }
}
