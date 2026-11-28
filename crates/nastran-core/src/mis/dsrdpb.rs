//! Port of `mds/dsrdpb.f` — position the in-memory database on the previous
//! block.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSRDPB
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         NBLOCK = NBLOCK - 1
//!         CALL DBMMGR( 6 )
//!         INDCLR = IBASE( INDBAS+4 ) + INDBAS - 1
//!         INDCBP = INDCLR
//!         IBLK   = IBASE( INDBAS+3 )
//!         IF ( IBLK .EQ. NBLOCK ) GO TO 10
//!         CALL DSMSG( 102 )
//! 10      RETURN
//!         END
//! ```
//!
//! `DSRDPB` has no dummy arguments. It steps `NBLOCK` back by one, asks
//! `DBMMGR` to position the file (`OPCODE = 6`), and then rebuilds `INDCLR`
//! and `INDCBP` from the buffer header. Finally it checks that the block
//! number stored in the header matches the block it just positioned on and
//! reports message 102 when it does not.
//!
//! The `COMMON` blocks (`/DSIO/` from `DSIOF.COM`, `/ZZZZZZ/` from
//! `XNSTRN.COM`) are *not* ported as globals. `IBASE`, `INDBAS`, `INDCLR`,
//! `INDCBP`, `NBLOCK`, `FCB` and `IFILEX` are explicit parameters, so the
//! routine has no hidden state.
//!
//! `DBMMGR` and `DSMSG` are separate modules and are *not* part of this
//! ticket, so both calls are modelled as caller-supplied callbacks:
//!
//! * `dbmmgr` receives the opcode (`6`) and a mutable reference to `INDBAS`,
//!   which is the state the real `DBMMGR` is allowed to change for this call
//!   (its `7000` tail does `INDBAS = FCB(2,IFILEX)`).
//! * `dsmsg` receives the message number (`102`).
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `NBLOCK` is decremented **before** the `DBMMGR` call, so the comparison
//!   at the end is against the decremented value.
//! * `INDCLR = IBASE(INDBAS+4) + INDBAS - 1` uses the `INDBAS` that `DBMMGR`
//!   left behind, not the one on entry.
//!
//! The Fortran remains the oracle; `parity/golden/dsrdpb.txt` is captured
//! from `parity/drivers/dsrdpb.f` built against the pinned baseline.

/// The message number `DSRDPB` reports when the buffer header disagrees with
/// the block it positioned on: `CALL DSMSG( 102 )`.
pub const MSG_BLOCK_MISMATCH: i32 = 102;

/// 0-based index of the 1-based Fortran word `IBASE(i)`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE DSRDPB`.
///
/// * `ibase` — `COMMON /ZZZZZZ/ IBASE(700000)` from `XNSTRN.COM`, 0-based
///   here; the 1-based subscripts of the oracle are converted with [`at`].
/// * `indbas` — `INDBAS` from `COMMON /DBM/`. Passed by mutable reference
///   because `DBMMGR` may move it.
/// * `indclr` — `INDCLR` from `COMMON /DBM/`, rebuilt from the buffer header.
/// * `indcbp` — `INDCBP` from `COMMON /DBM/`, set to the new `INDCLR`.
/// * `nblock` — `NBLOCK` from `COMMON /DBM/`, decremented by one.
/// * `dbmmgr` — the `DBMMGR` entry point, called with `OPCODE = 6` and a
///   mutable reference to `INDBAS`.
/// * `dsmsg` — the `DSMSG` entry point, called with `102` when the buffer
///   header disagrees with the decremented `NBLOCK`.
///
/// The statements are in the exact source order of `mds/dsrdpb.f`; the
/// decrement-before-call order and the use of the post-`DBMMGR` `INDBAS` are
/// preserved verbatim.
///
/// # Panics
///
/// Panics if either 1-based `IBASE` subscript falls outside `ibase`, which in
/// Fortran would be an out-of-bounds reference into the `ZZZZZZ` common block.
pub fn dsrdpb<F, G>(
    ibase: &[i32],
    indbas: &mut i32,
    indclr: &mut i32,
    indcbp: &mut i32,
    nblock: &mut i32,
    mut dbmmgr: F,
    mut dsmsg: G,
) where
    F: FnMut(i32, &mut i32),
    G: FnMut(i32),
{
    // NBLOCK = NBLOCK - 1
    *nblock -= 1;

    // CALL DBMMGR( 6 )
    dbmmgr(6, indbas);

    // INDCLR = IBASE( INDBAS+4 ) + INDBAS - 1
    *indclr = ibase[at(*indbas + 4)] + *indbas - 1;

    // INDCBP = INDCLR
    *indcbp = *indclr;

    // IBLK = IBASE( INDBAS+3 )
    let iblk = ibase[at(*indbas + 3)];

    // IF ( IBLK .EQ. NBLOCK ) GO TO 10
    if iblk != *nblock {
        // CALL DSMSG( 102 )
        dsmsg(MSG_BLOCK_MISMATCH);
    }
    // 10 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `MAXFCB` from `DSIOF.COM`: the number of columns of `FCB`.
    const MAXFCB: usize = 89;

    /// First dimension of `FCB(17,MAXFCB)` from `DSIOF.COM`.
    const FCB_ROWS: usize = 17;

    /// 0-based index of the 1-based Fortran element `FCB(i,j)`, column-major
    /// like Fortran.
    fn fcb_word(i: i32, j: i32) -> usize {
        ((j - 1) as usize) * FCB_ROWS + ((i - 1) as usize)
    }

    /// Emits exactly the text `parity/drivers/dsrdpb.f` writes.
    ///
    /// Three cases: the header block matches the decremented `NBLOCK` (no
    /// message), it does not (message 102), and a `DBMMGR` that moves
    /// `INDBAS` so the `IBASE` reads land in the new buffer.
    fn driver_output() -> String {
        let newbas: [i32; 3] = [10, 10, 20];
        let blk: [i32; 3] = [4, 9, 4];
        let mut out = String::new();

        for k in 0..3 {
            let mut ibase = vec![0i32; 32];
            // Sentinels at the words DSRDPB must not touch.
            ibase[at(13)] = 0x1111_1111u32 as i32;
            ibase[at(15)] = 0x2222_2222u32 as i32;
            ibase[at(22)] = 0x3333_3333u32 as i32;
            ibase[at(24)] = 0x4444_4444u32 as i32;

            let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
            let ifilex = 1;
            fcb[fcb_word(2, 1)] = newbas[k];

            let mut indbas = 10;
            let mut indclr = -999;
            let mut indcbp = -999;
            let mut nblock = 5;

            // The driver seeds both candidate buffers with the same header
            // words, so the case is decided by which INDBAS DBMMGR leaves.
            ibase[at(14)] = 6;
            ibase[at(13)] = blk[k];
            ibase[at(24)] = 6;
            ibase[at(23)] = blk[k];

            let mut opseen = -999;
            let mut msgseen = -999;
            dsrdpb(
                &ibase,
                &mut indbas,
                &mut indclr,
                &mut indcbp,
                &mut nblock,
                |opcode, indbas| {
                    opseen = opcode;
                    *indbas = fcb[fcb_word(2, ifilex)];
                },
                |msg| msgseen = msg,
            );

            // WRITE(6,900) K, OPSEEN, MSGSEEN, INDBAS, NBLOCK, INDCLR, INDCBP
            out.push_str(&format!(
                "CASE {} OP={:>3} MSG={:>5} INDBAS={:>4} NBLOCK={:>4} INDCLR={:>4} INDCBP={:>4}\n",
                k + 1,
                opseen,
                msgseen,
                indbas,
                nblock,
                indclr,
                indcbp
            ));
            // WRITE(6,901) IBASE(13), IBASE(14), IBASE(23), IBASE(24)
            //   FORMAT('HDR ',4(1X,Z8.8))
            out.push_str(&format!(
                "HDR  {:08X} {:08X} {:08X} {:08X}\n",
                ibase[at(13)] as u32,
                ibase[at(14)] as u32,
                ibase[at(23)] as u32,
                ibase[at(24)] as u32
            ));
        }
        out
    }

    #[test]
    fn dsrdpb_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsrdpb_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsrdpb.txt");
        assert_eq!(got, want, "DSRDPB output differs from Fortran golden");
    }

    #[test]
    fn dsrdpb_decrements_nblock_before_comparing() {
        // NBLOCK starts at 5 and the header holds 4: the comparison is
        // against the decremented value, so no message is reported.
        let mut ibase = vec![0i32; 32];
        ibase[at(14)] = 6;
        ibase[at(13)] = 4;
        let mut indbas = 10;
        let mut indclr = 0;
        let mut indcbp = 0;
        let mut nblock = 5;
        let mut msgs = Vec::new();

        dsrdpb(
            &ibase,
            &mut indbas,
            &mut indclr,
            &mut indcbp,
            &mut nblock,
            |_opcode, _indbas| {},
            |msg| msgs.push(msg),
        );

        assert_eq!(nblock, 4);
        assert!(msgs.is_empty(), "no message expected when the block matches");
    }

    #[test]
    fn dsrdpb_reports_102_on_a_block_mismatch() {
        let mut ibase = vec![0i32; 32];
        ibase[at(14)] = 6;
        ibase[at(13)] = 9;
        let mut indbas = 10;
        let mut indclr = 0;
        let mut indcbp = 0;
        let mut nblock = 5;
        let mut msgs = Vec::new();

        dsrdpb(
            &ibase,
            &mut indbas,
            &mut indclr,
            &mut indcbp,
            &mut nblock,
            |_opcode, _indbas| {},
            |msg| msgs.push(msg),
        );

        assert_eq!(msgs, vec![MSG_BLOCK_MISMATCH]);
        assert_eq!(MSG_BLOCK_MISMATCH, 102);
    }

    #[test]
    fn dsrdpb_rebuilds_indclr_from_the_post_dbmmgr_indbas() {
        // IBASE(INDBAS+4) = 6 and INDBAS = 20 after DBMMGR moved it, so
        // INDCLR = 6 + 20 - 1 = 25 and INDCBP follows.
        let mut ibase = vec![0i32; 32];
        ibase[at(14)] = 6;
        ibase[at(13)] = 4;
        ibase[at(24)] = 6;
        ibase[at(23)] = 4;
        let mut indbas = 10;
        let mut indclr = 0;
        let mut indcbp = 0;
        let mut nblock = 5;

        dsrdpb(
            &ibase,
            &mut indbas,
            &mut indclr,
            &mut indcbp,
            &mut nblock,
            |_opcode, indbas| *indbas = 20,
            |_msg| {},
        );

        assert_eq!(indclr, 25);
        assert_eq!(indcbp, 25);
    }
}
