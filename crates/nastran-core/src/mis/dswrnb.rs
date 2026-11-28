//! Port of `mds/dswrnb.f` — close out the current in-memory block.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSWRNB
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
//!         CALL DBMMGR( 4 )
//!         NBLOCK  = FCB( 4, IFILEX )
//!         INDCLR  = INDBAS + 5
//!         IBASE( INDBAS+3 ) = NBLOCK
//!         INDCBP  = INDCLR
//!         RETURN
//!         END
//! ```
//!
//! `DSWRNB` has no dummy arguments. It stores the used length of the current
//! buffer in the buffer header, hands the buffer to `DBMMGR` with `OPCODE = 4`
//! (WRITE), and then re-reads `INDBAS` — which `DBMMGR` may have moved — to
//! finish the header and reset the clear pointer.
//!
//! The `COMMON` blocks (`/DSIO/` from `DSIOF.COM`, `/ZZZZZZ/` from
//! `XNSTRN.COM`) are *not* ported as globals. `IBASE`, `INDBAS`, `INDCLR`,
//! `INDCBP`, `NBLOCK`, `FCB` and `IFILEX` are explicit parameters, so the
//! routine has no hidden state.
//!
//! `DBMMGR` is a separate module and is *not* part of this ticket, so the
//! call is modelled as a caller-supplied callback. The callback receives the
//! opcode (`4`) and a mutable reference to `INDBAS`, which is exactly the
//! state the real `DBMMGR` is allowed to change for this call: its `7000`
//! tail does `INDBAS = FCB(2,IFILEX)`.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `IBASE(INDBAS+4)` is written **before** the `DBMMGR` call, so it lands in
//!   the buffer that was current on entry even when `DBMMGR` moves `INDBAS`.
//! * `IBASE(INDBAS+3)` is written **after** the call, so it lands in the
//!   buffer `DBMMGR` left behind.
//!
//! The Fortran remains the oracle; `parity/golden/dswrnb.txt` is captured
//! from `parity/drivers/dswrnb.f` built against the pinned baseline.

/// `MAXFCB` from `DSIOF.COM`: the number of columns of `FCB`.
pub const MAXFCB: usize = 89;

/// First dimension of `FCB(17,MAXFCB)` from `DSIOF.COM`.
pub const FCB_ROWS: usize = 17;

/// 0-based index of the 1-based Fortran word `IBASE(i)`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// 0-based index of the 1-based Fortran element `FCB(i,j)`.
///
/// `FCB` is stored column-major, exactly as Fortran lays out
/// `FCB(17,MAXFCB)`: element `FCB(i,j)` lives at `(j-1)*FCB_ROWS + (i-1)`.
#[inline]
fn fcb_word(i: i32, j: i32) -> usize {
    ((j - 1) as usize) * FCB_ROWS + ((i - 1) as usize)
}

/// Port of `SUBROUTINE DSWRNB`.
///
/// * `ibase` — `COMMON /ZZZZZZ/ IBASE(700000)` from `XNSTRN.COM`, 0-based
///   here; the 1-based subscripts of the oracle are converted with [`at`].
/// * `indbas` — `INDBAS` from `COMMON /DBM/`. Passed by mutable reference
///   because `DBMMGR` may move it.
/// * `indclr` — `INDCLR` from `COMMON /DBM/`, updated to `INDBAS + 5`.
/// * `indcbp` — `INDCBP` from `COMMON /DBM/`, updated to the new `INDCLR`.
/// * `nblock` — `NBLOCK` from `COMMON /DBM/`, updated from `FCB(4,IFILEX)`.
/// * `fcb` — the flat column-major `FCB(17,MAXFCB)` array.
/// * `ifilex` — `IFILEX` from `COMMON /DBM/`.
/// * `dbmmgr` — the `DBMMGR` entry point, called with `OPCODE = 4` and a
///   mutable reference to `INDBAS`.
///
/// The statements are in the exact source order of `mds/dswrnb.f`; the
/// before/after ordering of the two `IBASE` writes around the `DBMMGR` call
/// is preserved verbatim.
///
/// # Panics
///
/// Panics if either 1-based `IBASE` subscript falls outside `ibase`, which in
/// Fortran would be an out-of-bounds reference into the `ZZZZZZ` common block.
pub fn dswrnb<F>(
    ibase: &mut [i32],
    indbas: &mut i32,
    indclr: &mut i32,
    indcbp: &mut i32,
    nblock: &mut i32,
    fcb: &[i32],
    ifilex: i32,
    mut dbmmgr: F,
) where
    F: FnMut(i32, &mut i32),
{
    // IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
    ibase[at(*indbas + 4)] = *indclr - *indbas + 1;

    // CALL DBMMGR( 4 )
    dbmmgr(4, indbas);

    // NBLOCK = FCB( 4, IFILEX )
    *nblock = fcb[fcb_word(4, ifilex)];

    // INDCLR = INDBAS + 5
    *indclr = *indbas + 5;

    // IBASE( INDBAS+3 ) = NBLOCK
    ibase[at(*indbas + 3)] = *nblock;

    // INDCBP = INDCLR
    *indcbp = *indclr;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `DBMMGR` stub used by `parity/drivers/dswrnb.f`: it records the
    /// opcode it was handed and then performs the real routine's `7000` tail,
    /// `INDBAS = FCB(2,IFILEX)`.
    struct RecordingDbmmgr<'a> {
        fcb: &'a [i32],
        ifilex: i32,
        seen: Vec<i32>,
    }

    impl<'a> RecordingDbmmgr<'a> {
        fn new(fcb: &'a [i32], ifilex: i32) -> Self {
            RecordingDbmmgr {
                fcb,
                ifilex,
                seen: Vec::new(),
            }
        }
    }

    /// Emits exactly the text `parity/drivers/dswrnb.f` writes.
    ///
    /// Two cases: one where `DBMMGR` moves `INDBAS` to a different buffer
    /// (`FCB(2,1) = 20`) and one where it already equals `INDBAS`
    /// (`FCB(2,1) = 10`).
    fn driver_output() -> String {
        let newbas: [i32; 2] = [20, 10];
        let mut out = String::new();

        // IBASE is seeded ONCE, before the loop, exactly as the driver does:
        // the second case therefore still sees the words the first case
        // wrote, which is what pins the before/after ordering of the two
        // IBASE writes around the DBMMGR call.
        let mut ibase = vec![0i32; 32];
        // Sentinels at the words DSWRNB must not touch.
        ibase[at(13)] = 0x1111_1111u32 as i32;
        ibase[at(15)] = 0x2222_2222u32 as i32;
        ibase[at(22)] = 0x3333_3333u32 as i32;
        ibase[at(24)] = 0x4444_4444u32 as i32;

        for (k, &newba) in newbas.iter().enumerate() {
            let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
            let ifilex = 1;
            fcb[fcb_word(4, 1)] = 77;
            fcb[fcb_word(2, 1)] = newba;

            let mut indbas = 10;
            let mut indclr = 15;
            let mut indcbp = -999;
            let mut nblock = -999;

            let mut host = RecordingDbmmgr::new(&fcb, ifilex);
            dswrnb(
                &mut ibase,
                &mut indbas,
                &mut indclr,
                &mut indcbp,
                &mut nblock,
                &fcb,
                ifilex,
                |opcode, indbas| {
                    host.seen.push(opcode);
                    *indbas = host.fcb[fcb_word(2, host.ifilex)];
                },
            );

            // WRITE(6,900) K, OPSEEN, INDBAS, NBLOCK, INDCLR, INDCBP
            out.push_str(&format!(
                "CASE {} OP={:>3} INDBAS={:>4} NBLOCK={:>4} INDCLR={:>4} INDCBP={:>4}\n",
                k + 1,
                host.seen[0],
                indbas,
                nblock,
                indclr,
                indcbp
            ));
            // WRITE(6,901) IBASE(14), IBASE(23)  --  FORMAT('WROTE',2I8)
            out.push_str(&format!(
                "WROTE{:>8}{:>8}\n",
                ibase[at(14)],
                ibase[at(23)]
            ));
            // WRITE(6,902) IBASE(13), IBASE(15), IBASE(22), IBASE(24)
            //   FORMAT('KEPT ',4(1X,Z8.8))
            out.push_str(&format!(
                "KEPT  {:08X} {:08X} {:08X} {:08X}\n",
                ibase[at(13)] as u32,
                ibase[at(15)] as u32,
                ibase[at(22)] as u32,
                ibase[at(24)] as u32
            ));
        }
        out
    }

    #[test]
    fn dswrnb_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dswrnb_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dswrnb.txt");
        assert_eq!(got, want, "DSWRNB output differs from Fortran golden");
    }

    #[test]
    fn dswrnb_calls_dbmmgr_with_opcode_four() {
        let mut ibase = vec![0i32; 32];
        let fcb = vec![0i32; FCB_ROWS * MAXFCB];
        let mut indbas = 10;
        let mut indclr = 15;
        let mut indcbp = 0;
        let mut nblock = 0;
        let mut seen = Vec::new();

        dswrnb(
            &mut ibase,
            &mut indbas,
            &mut indclr,
            &mut indcbp,
            &mut nblock,
            &fcb,
            1,
            |opcode, _indbas| seen.push(opcode),
        );

        // OPCODE 4 is the WRITE entry of DBMMGR.
        assert_eq!(seen, vec![4]);
    }

    #[test]
    fn dswrnb_writes_the_header_around_the_dbmmgr_call() {
        // IBASE(INDBAS+4) is written before the call and IBASE(INDBAS+3)
        // after it, so a DBMMGR that moves INDBAS splits the two writes
        // across two buffers.
        let mut ibase = vec![0i32; 32];
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        fcb[fcb_word(4, 1)] = 77;
        fcb[fcb_word(2, 1)] = 20;

        let mut indbas = 10;
        let mut indclr = 15;
        let mut indcbp = 0;
        let mut nblock = 0;

        dswrnb(
            &mut ibase,
            &mut indbas,
            &mut indclr,
            &mut indcbp,
            &mut nblock,
            &fcb,
            1,
            |_opcode, indbas| *indbas = 20,
        );

        // Before the call: IBASE(10+4) = 15 - 10 + 1 = 6.
        assert_eq!(ibase[at(14)], 6);
        // After the call: IBASE(20+3) = NBLOCK = 77.
        assert_eq!(ibase[at(23)], 77);
        // The old buffer's header word 3 is untouched.
        assert_eq!(ibase[at(13)], 0);
        // INDCLR and INDCBP follow the new INDBAS.
        assert_eq!(indclr, 25);
        assert_eq!(indcbp, 25);
    }
}
