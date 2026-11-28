//! Port of `mds/dsbpnk.f` — begin a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSBPNK ( BLOCK, MCB )
//!       INCLUDE 'DSIOF.COM'
//!       INTEGER BLOCK( 15 ), MCB( 7 )
//!       IF ( BLOCK( 1 ) .EQ. NAME ) GO TO 10
//!       CALL DSMSG1( BLOCK )
//!       CALL DSMSG( 120 )
//! 10    CONTINUE
//!       IF ( MCB( 2 ) .EQ. 0 ) MCB( 7 ) = MCBMAS
//!       MCB( 2 ) = MCB( 2 ) + 1
//!       NUM      = BLOCK( 10 )
//!       IF ( MCB( 6 ) .GT. NUM ) GO TO 20
//!       MCB( 6 ) = NUM
//! 20    MCB( 7 ) = MCB( 7 ) + NUM
//!       BLOCK( 8 ) = 1
//!       CALL ENDPUT ( BLOCK )
//!       RETURN
//!       END
//! ```
//!
//! `DSBPNK` validates the string control block's file name against `NAME`,
//! updates the matrix control block counters, marks the block as a "begin
//! packed" record (`BLOCK(8) = 1`) and hands it to `ENDPUT`.
//!
//! The `COMMON` blocks (`/DSIO/` from `DSIOF.COM`) are *not* ported as
//! globals. `NAME` and `MCBMAS` are explicit parameters, and `BLOCK`/`MCB`
//! are the dummy arguments, so the routine has no hidden state.
//!
//! `DSMSG1`, `DSMSG` and `ENDPUT` are separate modules and are *not* part of
//! this ticket, so all three calls are modelled as caller-supplied callbacks:
//!
//! * `dsmsg1` receives the offending `BLOCK` array.
//! * `dsmsg` receives the message number (`120`).
//! * `endput` receives the updated `BLOCK` array.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `MCB(7)` is reset to `MCBMAS` **only** when `MCB(2)` is zero, and the
//!   reset happens before `MCB(2)` is incremented.
//! * `MCB(6)` is only raised, never lowered: `IF ( MCB(6) .GT. NUM ) GO TO 20`
//!   skips the assignment when the running maximum already exceeds `NUM`.
//!
//! The Fortran remains the oracle; `parity/golden/dsbpnk.txt` is captured
//! from `parity/drivers/dsbpnk.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `MCB(7)` dummy argument.
pub const MCB_LEN: usize = 7;

/// The message number `DSBPNK` reports on a file-name mismatch:
/// `CALL DSMSG( 120 )`.
pub const MSG_NAME_MISMATCH: i32 = 120;

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE DSBPNK ( BLOCK, MCB )`.
///
/// * `block` — the `INTEGER BLOCK(15)` string control block, 0-based here.
///   `BLOCK(8)` is set to 1; every other element is left as supplied.
/// * `mcb` — the `INTEGER MCB(7)` matrix control block, 0-based here.
///   `MCB(2)`, `MCB(6)` and `MCB(7)` are updated.
/// * `name` — `NAME` from `COMMON /DBM/`, the file name the block must carry.
/// * `mcbmas` — `MCBMAS` from `COMMON /DSIO/`, the initial `MCB(7)` value.
/// * `dsmsg1` — the `DSMSG1` entry point, called with the offending block.
/// * `dsmsg` — the `DSMSG` entry point, called with `120`.
/// * `endput` — the `ENDPUT` entry point, called with the updated block.
///
/// The statements are in the exact source order of `mds/dsbpnk.f`; the
/// `MCB(2)`-before-increment ordering of the `MCBMAS` reset and the
/// raise-only `MCB(6)` update are preserved verbatim.
pub fn dsbpnk<F, G, H>(
    block: &mut [i32; BLOCK_LEN],
    mcb: &mut [i32; MCB_LEN],
    name: i32,
    mcbmas: i32,
    mut dsmsg1: F,
    mut dsmsg: G,
    mut endput: H,
) where
    F: FnMut(&[i32; BLOCK_LEN]),
    G: FnMut(i32),
    H: FnMut(&[i32; BLOCK_LEN]),
{
    // IF ( BLOCK( 1 ) .EQ. NAME ) GO TO 10
    if block[at(1)] != name {
        // CALL DSMSG1( BLOCK )
        dsmsg1(block);
        // CALL DSMSG( 120 )
        dsmsg(MSG_NAME_MISMATCH);
    }
    // 10 CONTINUE

    // IF ( MCB( 2 ) .EQ. 0 ) MCB( 7 ) = MCBMAS
    if mcb[at(2)] == 0 {
        mcb[at(7)] = mcbmas;
    }

    // MCB( 2 ) = MCB( 2 ) + 1
    mcb[at(2)] += 1;

    // NUM = BLOCK( 10 )
    let num = block[at(10)];

    // IF ( MCB( 6 ) .GT. NUM ) GO TO 20
    if mcb[at(6)] <= num {
        // MCB( 6 ) = NUM
        mcb[at(6)] = num;
    }
    // 20 MCB( 7 ) = MCB( 7 ) + NUM
    mcb[at(7)] += num;

    // BLOCK( 8 ) = 1
    block[at(8)] = 1;

    // CALL ENDPUT ( BLOCK )
    endput(block);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::dsiodd::DsioddState;

    /// `NAME` used by `parity/drivers/dsbpnk.f`.
    const NAME: i32 = 101;

    /// Emits exactly the text `parity/drivers/dsbpnk.f` writes.
    ///
    /// Four cases cover both branches of the `MCB(2)` test and both branches
    /// of the `MCB(6)` test, plus the name mismatch that triggers
    /// `DSMSG1`/`DSMSG(120)`.
    fn driver_output() -> String {
        let s = DsioddState::with_ginox_defaults();

        // (BLOCK(1), BLOCK(10), MCB(2), MCB(6), MCB(7)) per case.
        let cases: [(i32, i32, i32, i32, i32); 4] = [
            (101, 7, 0, 0, 0),
            (202, 5, 3, 0, 100),
            (101, 4, 1, 9, 50),
            (101, 9, 1, 9, 50),
        ];

        let mut out = String::new();
        for (k, &(b1, b10, m2, m6, m7)) in cases.iter().enumerate() {
            let mut block = [-999i32; BLOCK_LEN];
            let mut mcb = [-999i32; MCB_LEN];
            block[at(1)] = b1;
            block[at(10)] = b10;
            mcb[at(2)] = m2;
            mcb[at(6)] = m6;
            mcb[at(7)] = m7;

            let mut msg1seen = -999;
            let mut msgseen = -999;
            let mut putb1 = -999;
            let mut putb8 = -999;

            dsbpnk(
                &mut block,
                &mut mcb,
                NAME,
                s.mcbmas,
                |b| msg1seen = b[at(1)],
                |msg| msgseen = msg,
                |b| {
                    putb1 = b[at(1)];
                    putb8 = b[at(8)];
                },
            );

            // WRITE(6,900) K, MSG1SEEN, MSGSEEN
            out.push_str(&format!(
                "CASE {} MSG1={:>5} MSG={:>5}\n",
                k + 1,
                msg1seen,
                msgseen
            ));
            // WRITE(6,901) MCB(2), MCB(6), MCB(7)  --  FORMAT('MCB ',3I12)
            out.push_str(&format!(
                "MCB {:>12}{:>12}{:>12}\n",
                mcb[at(2)],
                mcb[at(6)],
                mcb[at(7)]
            ));
            // WRITE(6,902) BLOCK(8), PUTB1, PUTB8  --  FORMAT('BLK ',3I12)
            out.push_str(&format!(
                "BLK {:>12}{:>12}{:>12}\n",
                block[at(8)],
                putb1,
                putb8
            ));
        }
        out
    }

    #[test]
    fn dsbpnk_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsbpnk_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsbpnk.txt");
        assert_eq!(got, want, "DSBPNK output differs from Fortran golden");
    }

    #[test]
    fn dsbpnk_resets_mcb7_only_when_mcb2_is_zero() {
        let s = DsioddState::with_ginox_defaults();

        // MCB(2) = 0: MCB(7) is replaced by MCBMAS before NUM is added.
        let mut block = [0i32; BLOCK_LEN];
        let mut mcb = [0i32; MCB_LEN];
        block[at(1)] = NAME;
        block[at(10)] = 7;
        dsbpnk(
            &mut block,
            &mut mcb,
            NAME,
            s.mcbmas,
            |_| {},
            |_| {},
            |_| {},
        );
        assert_eq!(mcb[at(2)], 1);
        assert_eq!(mcb[at(7)], s.mcbmas + 7);

        // MCB(2) = 3: the existing MCB(7) is kept and NUM is added to it.
        block[at(10)] = 5;
        let mut mcb = [0i32; MCB_LEN];
        mcb[at(2)] = 3;
        mcb[at(7)] = 100;
        dsbpnk(
            &mut block,
            &mut mcb,
            NAME,
            s.mcbmas,
            |_| {},
            |_| {},
            |_| {},
        );
        assert_eq!(mcb[at(2)], 4);
        assert_eq!(mcb[at(7)], 105);
    }

    #[test]
    fn dsbpnk_mcb6_is_raise_only() {
        let s = DsioddState::with_ginox_defaults();
        let mut block = [0i32; BLOCK_LEN];
        block[at(1)] = NAME;

        // NUM below the running maximum: MCB(6) is left alone.
        block[at(10)] = 4;
        let mut mcb = [0i32; MCB_LEN];
        mcb[at(2)] = 1;
        mcb[at(6)] = 9;
        dsbpnk(
            &mut block,
            &mut mcb,
            NAME,
            s.mcbmas,
            |_| {},
            |_| {},
            |_| {},
        );
        assert_eq!(mcb[at(6)], 9);

        // NUM equal to the running maximum: the assignment still runs, but
        // the value does not change.
        block[at(10)] = 9;
        let mut mcb = [0i32; MCB_LEN];
        mcb[at(2)] = 1;
        mcb[at(6)] = 9;
        dsbpnk(
            &mut block,
            &mut mcb,
            NAME,
            s.mcbmas,
            |_| {},
            |_| {},
            |_| {},
        );
        assert_eq!(mcb[at(6)], 9);

        // NUM above the running maximum: MCB(6) is raised.
        block[at(10)] = 12;
        let mut mcb = [0i32; MCB_LEN];
        mcb[at(2)] = 1;
        mcb[at(6)] = 9;
        dsbpnk(
            &mut block,
            &mut mcb,
            NAME,
            s.mcbmas,
            |_| {},
            |_| {},
            |_| {},
        );
        assert_eq!(mcb[at(6)], 12);
    }

    #[test]
    fn dsbpnk_reports_a_name_mismatch_and_marks_the_block() {
        let s = DsioddState::with_ginox_defaults();
        let mut block = [0i32; BLOCK_LEN];
        block[at(1)] = 202;
        block[at(10)] = 5;
        let mut mcb = [0i32; MCB_LEN];

        let mut msg1seen = -999;
        let mut msgseen = -999;
        let mut put = None;
        dsbpnk(
            &mut block,
            &mut mcb,
            NAME,
            s.mcbmas,
            |b| msg1seen = b[at(1)],
            |m| msgseen = m,
            |b| put = Some(b[at(8)]),
        );

        assert_eq!(msg1seen, 202);
        assert_eq!(msgseen, MSG_NAME_MISMATCH);
        assert_eq!(MSG_NAME_MISMATCH, 120);
        // BLOCK(8) is set before ENDPUT sees the block.
        assert_eq!(block[at(8)], 1);
        assert_eq!(put, Some(1));
    }
}
