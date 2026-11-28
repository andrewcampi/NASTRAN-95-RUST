//! Port of `mds/dsipk1.f` — initialise a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSIPK1 ( BLOCK, ITYPOT )
//!       INCLUDE 'DSIOF.COM'
//!         INTEGER BLOCK( 15 )
//!         IRETRN = 0
//!         BLOCK( 1 ) = NAME
//!         BLOCK( 8 ) = -1
//!         IF ( ITYPOT .GT. 0 ) GO TO 10
//!         IFLAG = IABS( ITYPOT ) + 64
//!         GO TO 20
//! 10      IFLAG = ITYPOT
//! 20      BLOCK( 13) = IFLAG
//!         CALL GETSTR( *777, BLOCK )
//!         BLOCK( 7 ) = 0
//!         IF ( IFLAG .GE. 1 .AND. IFLAG .LE. 4 ) GO TO 30
//!         IF ( IFLAG .GE. 65 .AND. IFLAG .LE. 68 ) GO TO 30
//!         CALL DSMSG1( BLOCK )
//!         CALL DSMSG( 118 )
//! 30      CONTINUE
//!         GO TO 700
//! 777     IRETRN = 1
//! 700     RETURN
//!         END
//! ```
//!
//! `DSIPK1` stamps the file name and the "begin packed" marker into the
//! string control block, normalises `ITYPOT` into the `IFLAG` stored in
//! `BLOCK(13)`, hands the block to `GETSTR`, and validates the resulting
//! type. A negative `ITYPOT` is mapped into the `65..68` range by adding 64
//! to its magnitude; a positive one is used as-is.
//!
//! The `COMMON` block (`/DSIO/` from `DSIOF.COM`) is *not* ported as a
//! global. `NAME` is an explicit parameter and `BLOCK` is the dummy
//! argument, so the routine has no hidden state.
//!
//! `GETSTR`, `DSMSG1` and `DSMSG` are separate modules and are *not* part of
//! this ticket, so all three calls are modelled as caller-supplied callbacks:
//!
//! * `getstr` receives the block and returns `true` when it takes the
//!   alternate return `*777`. That is the only way to reach the `777` label.
//! * `dsmsg1` receives the offending block.
//! * `dsmsg` receives the message number (`118`).
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `BLOCK(7) = 0` happens **after** the `GETSTR` call, so when `GETSTR`
//!   takes the alternate return the assignment is skipped and `BLOCK(7)`
//!   keeps whatever the caller supplied.
//! * The range test is on `IFLAG`, the normalised value, not on `ITYPOT`.
//!
//! The Fortran remains the oracle; `parity/golden/dsipk1.txt` is captured
//! from `parity/drivers/dsipk1.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// The message number `DSIPK1` reports for an out-of-range type:
/// `CALL DSMSG( 118 )`.
pub const MSG_BAD_TYPE: i32 = 118;

/// The offset added to `IABS(ITYPOT)` when `ITYPOT` is not positive:
/// `IFLAG = IABS( ITYPOT ) + 64`.
pub const NEGATIVE_TYPE_OFFSET: i32 = 64;

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE DSIPK1 ( BLOCK, ITYPOT )`.
///
/// Returns the `IRETRN` value the Fortran stores: 1 when `GETSTR` took the
/// alternate return `*777`, 0 otherwise.
///
/// * `block` — the `INTEGER BLOCK(15)` string control block, 0-based here.
///   `BLOCK(1)`, `BLOCK(8)`, `BLOCK(13)` and (unless `GETSTR` takes the
///   alternate return) `BLOCK(7)` are written.
/// * `itypot` — the requested type. A non-positive value is normalised to
///   `IABS(ITYPOT) + 64`.
/// * `name` — `NAME` from `COMMON /DBM/`, stamped into `BLOCK(1)`.
/// * `getstr` — the `GETSTR` entry point, called with the block; returns
///   `true` when it takes the alternate return.
/// * `dsmsg1` — the `DSMSG1` entry point, called with the offending block.
/// * `dsmsg` — the `DSMSG` entry point, called with `118`.
///
/// The statements are in the exact source order of `mds/dsipk1.f`; the
/// `BLOCK(7) = 0` after the `GETSTR` call and the range test on the
/// normalised `IFLAG` are preserved verbatim.
pub fn dsipk1<F, G, H>(
    block: &mut [i32; BLOCK_LEN],
    itypot: i32,
    name: i32,
    mut getstr: F,
    mut dsmsg1: G,
    mut dsmsg: H,
) -> i32
where
    F: FnMut(&[i32; BLOCK_LEN]) -> bool,
    G: FnMut(&[i32; BLOCK_LEN]),
    H: FnMut(i32),
{
    // IRETRN = 0
    let mut iret = 0;

    // BLOCK( 1 ) = NAME
    block[at(1)] = name;

    // BLOCK( 8 ) = -1
    block[at(8)] = -1;

    // IF ( ITYPOT .GT. 0 ) GO TO 10
    // IFLAG = IABS( ITYPOT ) + 64
    // GO TO 20
    // 10 IFLAG = ITYPOT
    let iflag = if itypot > 0 {
        itypot
    } else {
        itypot.abs() + NEGATIVE_TYPE_OFFSET
    };

    // 20 BLOCK( 13) = IFLAG
    block[at(13)] = iflag;

    // CALL GETSTR( *777, BLOCK )
    if getstr(block) {
        // 777 IRETRN = 1
        iret = 1;
        // GO TO 700
        return iret;
    }

    // BLOCK( 7 ) = 0
    block[at(7)] = 0;

    // IF ( IFLAG .GE. 1 .AND. IFLAG .LE. 4 ) GO TO 30
    // IF ( IFLAG .GE. 65 .AND. IFLAG .LE. 68 ) GO TO 30
    let in_range = (1..=4).contains(&iflag) || (65..=68).contains(&iflag);
    if !in_range {
        // CALL DSMSG1( BLOCK )
        dsmsg1(block);
        // CALL DSMSG( 118 )
        dsmsg(MSG_BAD_TYPE);
    }
    // 30 CONTINUE

    // 700 RETURN
    iret
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `NAME` used by `parity/drivers/dsipk1.f`.
    const NAME: i32 = 101;

    /// Emits exactly the text `parity/drivers/dsipk1.f` writes.
    ///
    /// Five cases: a positive type in range, a negative type mapped into the
    /// `65..68` range, a positive type out of range, a negative type out of
    /// range, and a `GETSTR` that takes the alternate return (which must
    /// leave `BLOCK(7)` at its sentinel).
    fn driver_output() -> String {
        // (ITYPOT, GETSTR takes the alternate return) per case.
        let cases: [(i32, bool); 5] = [(1, false), (-3, false), (5, false), (-5, false), (2, true)];

        let mut out = String::new();
        for (k, &(itypot, alt)) in cases.iter().enumerate() {
            let mut block = [-999i32; BLOCK_LEN];

            let mut msg1seen = -999;
            let mut msgseen = -999;
            let mut getseen = -999;

            let iret = dsipk1(
                &mut block,
                itypot,
                NAME,
                |b| {
                    getseen = b[at(13)];
                    alt
                },
                |b| msg1seen = b[at(13)],
                |m| msgseen = m,
            );

            // WRITE(6,900) K, TYP, GETSEEN, IRETRN
            out.push_str(&format!(
                "CASE {} TYP={:>4} GET={:>5} IRETRN={:>3}\n",
                k + 1,
                itypot,
                getseen,
                iret
            ));
            // WRITE(6,901) MSG1SEEN, MSGSEEN  --  FORMAT('MSG ',2I6)
            out.push_str(&format!("MSG {:>6}{:>6}\n", msg1seen, msgseen));
            // WRITE(6,902) BLOCK(1), BLOCK(7), BLOCK(8), BLOCK(13)
            out.push_str(&format!(
                "BLK {:>8}{:>8}{:>8}{:>8}\n",
                block[at(1)],
                block[at(7)],
                block[at(8)],
                block[at(13)]
            ));
        }
        out
    }

    #[test]
    fn dsipk1_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsipk1_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsipk1.txt");
        assert_eq!(got, want, "DSIPK1 output differs from Fortran golden");
    }

    #[test]
    fn dsipk1_normalises_a_negative_type_by_adding_64() {
        // A non-positive ITYPOT becomes IABS(ITYPOT) + 64 in BLOCK(13).
        for &(itypot, want) in &[(-3, 67), (-1, 65), (-4, 68), (0, 64), (1, 1), (4, 4)] {
            let mut block = [0i32; BLOCK_LEN];
            dsipk1(&mut block, itypot, NAME, |_| false, |_| {}, |_| {});
            assert_eq!(block[at(13)], want, "ITYPOT = {}", itypot);
        }
    }

    #[test]
    fn dsipk1_accepts_only_the_two_documented_ranges() {
        // 1..4 and 65..68 are accepted; everything else reports message 118.
        for iflag in 1..=70 {
            let mut block = [0i32; BLOCK_LEN];
            let mut msgs = Vec::new();
            dsipk1(&mut block, iflag, NAME, |_| false, |_| {}, |m| msgs.push(m));
            let accepted = (1..=4).contains(&iflag) || (65..=68).contains(&iflag);
            if accepted {
                assert!(msgs.is_empty(), "IFLAG = {} should be accepted", iflag);
            } else {
                assert_eq!(msgs, vec![MSG_BAD_TYPE], "IFLAG = {} should be rejected", iflag);
            }
        }
        assert_eq!(MSG_BAD_TYPE, 118);
    }

    #[test]
    fn dsipk1_alternate_return_skips_block7_and_the_range_check() {
        // GETSTR taking *777 jumps straight to 777, so BLOCK(7) keeps the
        // caller's value and no message is reported even for a bad type.
        let mut block = [-999i32; BLOCK_LEN];
        let mut msg1seen = false;
        let mut msgseen = false;
        let iret = dsipk1(
            &mut block,
            5,
            NAME,
            |_| true,
            |_| msg1seen = true,
            |_| msgseen = true,
        );

        assert_eq!(iret, 1);
        assert_eq!(block[at(7)], -999);
        assert!(!msg1seen && !msgseen, "no message expected on *777");
        // The words written before the call are still written.
        assert_eq!(block[at(1)], NAME);
        assert_eq!(block[at(8)], -1);
        assert_eq!(block[at(13)], 5);
    }
}
