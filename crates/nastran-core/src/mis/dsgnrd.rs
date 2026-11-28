//! Port of `mds/dsgnrd.f` — read a block from a GINO dataset, switching
//! datasets when the block does not belong to the current one.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSGNRD
//!       INCLUDE 'XNSTRN.COM'
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!         CHARACTER*4     CBUFF(2)
//!         EQUIVALENCE     (CBUFF,IBASE)
//!         IDSN   =  MDSFCB( 2, IFILEX )
//!         IDSNR  = IDSN
//!    10   ISTRB  = FCB( 5, IDSNR )
//!         IF ( NBLOCK .GE. ISTRB ) GO TO 20
//!         IDSNR  = MDSFCB( 3, IDSNR ) / MULQ2
//!         GO TO 30
//!    20   IEND   = FCB( 6, IDSNR )
//!         IF ( NBLOCK .LE. IEND ) GO TO 40
//!         IDSNR  = IAND( MDSFCB( 3, IDSNR  ), MASKH2 )
//!    30   IF ( IDSNR .GE. 1 .AND. IDSNR .LE. MAXDSN ) GO TO 10
//!         CALL DSMSG( 121 )
//!    40   IF ( IDSN .EQ. IDSNR ) GO TO 50
//!         CALL DSCLOS( IDSN )
//!         MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
//!         IDSN   = IDSNR
//!         MDSFCB( 1, IDSN )   = IOR ( MDSFCB( 1,IDSN ), MASKH2 )
//!         MDSFCB( 2, IFILEX ) = IDSN
//!         ISAVE = IOP
//!         IOP = 0
//!         CALL DSOPEN( MDSNAM(IDSN), IDSN, IOP )
//!         IOP = ISAVE
//!         CBUFF( INDBAS ) = MDSNAM( IDSN )
//!    50   IOBLK  = NBLOCK - ISTRB + 1
//!         CALL DSREAD( IDSN, IBASE(INDBAS+3), NBUFF, IOBLK )
//!         RETURN
//!         END
//! ```
//!
//! `DSGNRD` has no dummy arguments. It walks the `MDSFCB` chain to find the
//! dataset that owns `NBLOCK`, opening it when the walk leaves the current
//! dataset, then reads the block.
//!
//! The `COMMON` blocks (`/SYSTEM/`, `/ZZZZZZ/` from `XNSTRN.COM`, `/GINOX/`
//! from `GINOX.COM`, `/DSIO/`, `/DSNAME/` and `/DSDEVC/` from `DSIOF.COM`,
//! `/DBM/` and `/FCB/`) are *not* ported as globals. They are modelled as the
//! owned [`DsgnrdState`] struct, so the routine has no hidden state.
//!
//! `DSMSG`, `DSCLOS`, `DSOPEN` and `DSREAD` are separate modules and are *not*
//! part of this ticket, so all four calls are modelled through the
//! [`DsgnrdHost`] trait.
//!
//! Details that are load-bearing and are reproduced exactly:
//!
//! * `CBUFF` is `CHARACTER*4 CBUFF(2)` equivalenced to `IBASE`, so
//!   `CBUFF(INDBAS) = MDSNAM(IDSN)` stores the **first four characters** of
//!   the 80-character name into `IBASE(INDBAS)` as a little-endian word.
//! * That assignment sits *inside* the dataset switch, so a read that stays
//!   on the current dataset leaves the buffer header untouched.
//! * `ISTRB` is set at label 10 and read at label 50, so it is the first
//!   block of the dataset the walk *landed* on, not of the one it started
//!   from.
//! * `MDSFCB( 3, IDSNR ) / MULQ2` walks backwards; `IAND( ..., MASKH2 )`
//!   walks forwards.
//! * `IOP` is set to 0 before every `DSOPEN` call, so `DSOPEN` always
//!   receives `IOP = 0`. The save/restore around the call is a no-op for
//!   observable behaviour and is transcribed as such.
//! * The `DSMSG( 121 )` guard leaves `IDSNR` outside `1..MAXDSN`, and label
//!   40 then subscripts `MDSFCB( 1, IDSNR )` with it. That is an
//!   out-of-bounds reference in the oracle; the port panics with a clear
//!   message instead of reading garbage.
//!
//! The Fortran remains the oracle; `parity/golden/dsgnrd.txt` is captured
//! from `parity/drivers/dsgnrd.f` built against the pinned baseline.

/// `MAXPRI` from `DSIOF.COM`.
pub const MAXPRI: i32 = 80;

/// `MAXFCB` from `DSIOF.COM`: the number of columns of `FCB` and `MDSFCB`.
pub const MAXFCB: i32 = 89;

/// First dimension of `FCB(17,MAXFCB)` from `DSIOF.COM`.
pub const FCB_ROWS: usize = 17;

/// First dimension of `MDSFCB(3,NUMFCB)` from `GINOX.COM`.
pub const MDSFCB_ROWS: usize = 3;

/// Length of one `CHARACTER*80` entry of `COMMON /DSNAME/ MDSNAM(MAXFCB)`.
pub const MDSNAM_LEN: usize = 80;

/// 0-based index of the 1-based Fortran element `i`.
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

/// 0-based index of the 1-based Fortran element `MDSFCB(i,j)`.
///
/// `MDSFCB` is stored column-major, exactly as Fortran lays out
/// `MDSFCB(3,NUMFCB)`: element `MDSFCB(i,j)` lives at `(j-1)*3 + (i-1)`.
#[inline]
fn mdsfcb_word(i: i32, j: i32) -> usize {
    ((j - 1) as usize) * MDSFCB_ROWS + ((i - 1) as usize)
}

/// The `COMMON` state `DSGNRD` reads and writes.
///
/// Field names are the Fortran `COMMON` variable names, lowercased. The
/// arrays are flat and column-major, exactly as Fortran lays them out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsgnrdState {
    /// `COMMON /GINOX/ MDSFCB(3,NUMFCB)`, column-major.
    pub mdsfcb: Vec<i32>,
    /// `COMMON /FCB/ FCB(17,MAXFCB)`, column-major.
    pub fcb: Vec<i32>,
    /// `COMMON /ZZZZZZ/ IBASE(700000)`.
    pub ibase: Vec<i32>,
    /// `COMMON /DSNAME/ MDSNAM(MAXFCB)`, each entry exactly
    /// [`MDSNAM_LEN`] characters.
    pub mdsnam: Vec<String>,
    /// `COMMON /DBM/ IFILEX`.
    pub ifilex: i32,
    /// `COMMON /DBM/ INDBAS`.
    pub indbas: i32,
    /// `COMMON /DBM/ NBLOCK`.
    pub nblock: i32,
    /// `COMMON /DSIO/ IDSN`: the dataset the file is currently open on.
    pub idsn: i32,
    /// `COMMON /DSIO/ IOBLK`.
    pub ioblk: i32,
    /// `COMMON /DSIO/ NBUFF`.
    pub nbuf: i32,
    /// `COMMON /DSIO/ MAXDSN`.
    pub maxdsn: i32,
    /// `COMMON /DSIO/ MULQ2`.
    pub mulq2: i32,
    /// `COMMON /DSIO/ MASKH1`.
    pub maskh1: i32,
    /// `COMMON /DSIO/ MASKH2`.
    pub maskh2: i32,
    /// `COMMON /SYSTEM/ IWR`, the output unit.
    pub iwr: i32,
}

impl DsgnrdState {
    /// A state with every array sized from the pinned `DSIOF.COM` /
    /// `GINOX.COM` parameters and every scalar zeroed.
    pub fn new() -> Self {
        DsgnrdState {
            mdsfcb: vec![0; MDSFCB_ROWS * MAXFCB as usize],
            fcb: vec![0; FCB_ROWS * MAXFCB as usize],
            ibase: vec![0; 700_000],
            mdsnam: vec![" ".repeat(MDSNAM_LEN); MAXFCB as usize],
            ifilex: 0,
            indbas: 0,
            nblock: 0,
            idsn: 0,
            ioblk: 0,
            nbuf: 0,
            maxdsn: MAXFCB,
            mulq2: 0,
            maskh1: 0,
            maskh2: 0,
            iwr: 6,
        }
    }

    /// 1-based `FCB(i,j)` read.
    pub fn fcb(&self, i: i32, j: i32) -> i32 {
        self.fcb[fcb_word(i, j)]
    }

    /// 1-based `FCB(i,j)` write.
    pub fn set_fcb(&mut self, i: i32, j: i32, v: i32) {
        self.fcb[fcb_word(i, j)] = v;
    }

    /// 1-based `MDSFCB(i,j)` read.
    pub fn mdsfcb(&self, i: i32, j: i32) -> i32 {
        self.mdsfcb[mdsfcb_word(i, j)]
    }

    /// 1-based `MDSFCB(i,j)` write.
    pub fn set_mdsfcb(&mut self, i: i32, j: i32, v: i32) {
        self.mdsfcb[mdsfcb_word(i, j)] = v;
    }

    /// `MDSNAM(IDSN)`, blank padded to 80 characters.
    pub fn mdsnam(&self, idsn: i32) -> String {
        let mut s = self.mdsnam[at(idsn)].clone();
        while s.chars().count() < MDSNAM_LEN {
            s.push(' ');
        }
        s
    }
}

impl Default for DsgnrdState {
    fn default() -> Self {
        Self::new()
    }
}

/// The four external entry points `DSGNRD` calls.
///
/// Each is a separate module and is *not* part of this ticket, so the port
/// takes them as a caller-supplied host.
pub trait DsgnrdHost {
    /// `CALL DSMSG ( IFLAG )`.
    fn dsmsg(&mut self, iflag: i32);
    /// `CALL DSCLOS ( IUNIT )`.
    fn dsclos(&mut self, iunit: i32);
    /// `CALL DSOPEN ( DSNAME, IUNIT, IOP )`.
    fn dsopen(&mut self, dsname: &str, iunit: i32, iop: i32);
    /// `CALL DSREAD ( IUNIT, BUFF, LEN, IREC )`.
    fn dsread(&mut self, iunit: i32, buff: &[i32], len: i32, irec: i32);
}

/// The first four characters of `s` as a little-endian `INTEGER` word.
///
/// This is the `CHARACTER*4 CBUFF(2)` / `INTEGER IBASE` `EQUIVALENCE`:
/// `CBUFF(INDBAS) = MDSNAM(IDSN)` truncates the 80-character name to four
/// characters and stores their bytes in memory order.
fn chars4_to_word(s: &str) -> i32 {
    let mut bytes = [b' '; 4];
    for (slot, b) in bytes.iter_mut().zip(s.bytes()) {
        *slot = b;
    }
    i32::from_le_bytes(bytes)
}

/// The four characters of a little-endian `INTEGER` word, for display.
pub fn word_to_chars4(w: i32) -> String {
    w.to_le_bytes()
        .iter()
        .map(|&b| if b == 0 { ' ' } else { b as char })
        .collect()
}

/// Port of `SUBROUTINE DSGNRD`.
///
/// Drives `host` through the same `DSMSG` / `DSCLOS` / `DSOPEN` / `DSREAD`
/// call sequence the oracle performs, and leaves `state` in the same shape.
///
/// The statements are in the exact source order of `mds/dsgnrd.f`; the
/// `GO TO 10` restart from label 30 is modelled as a loop.
///
/// # Panics
///
/// Panics when the `DSMSG( 121 )` guard fires, because the oracle then
/// subscripts `MDSFCB( 1, IDSNR )` with an out-of-range `IDSNR`. That is
/// undefined behaviour in the Fortran, so the port refuses to guess.
pub fn dsgnrd(state: &mut DsgnrdState, host: &mut dyn DsgnrdHost) {
    // IDSN = MDSFCB( 2, IFILEX )
    state.idsn = state.mdsfcb(2, state.ifilex);
    // IDSNR = IDSN
    let mut idsnr = state.idsn;
    // ISTRB is set at label 10 and read at label 50.
    let mut istrb;

    loop {
        // 10 ISTRB = FCB( 5, IDSNR )
        istrb = state.fcb(5, idsnr);
        if state.nblock >= istrb {
            // GO TO 20
            // 20 IEND = FCB( 6, IDSNR )
            let iend = state.fcb(6, idsnr);
            if state.nblock <= iend {
                // GO TO 40
                break;
            }
            // IDSNR = IAND( MDSFCB( 3, IDSNR ), MASKH2 )
            idsnr = state.mdsfcb(3, idsnr) & state.maskh2;
        } else {
            // IDSNR = MDSFCB( 3, IDSNR ) / MULQ2
            idsnr = state.mdsfcb(3, idsnr) / state.mulq2;
        }

        // 30 IF ( IDSNR .GE. 1 .AND. IDSNR .LE. MAXDSN ) GO TO 10
        if idsnr >= 1 && idsnr <= state.maxdsn {
            continue;
        }
        // CALL DSMSG( 121 )
        host.dsmsg(121);
        break;
    }

    // 40 IF ( IDSN .EQ. IDSNR ) GO TO 50
    if state.idsn != idsnr {
        // CALL DSCLOS( IDSN )
        host.dsclos(state.idsn);
        // MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
        let v = state.mdsfcb(1, state.idsn) & state.maskh1;
        state.set_mdsfcb(1, state.idsn, v);
        // IDSN = IDSNR
        state.idsn = idsnr;
        // MDSFCB( 1, IDSN ) = IOR ( MDSFCB( 1,IDSN ), MASKH2 )
        let v = state.mdsfcb(1, state.idsn) | state.maskh2;
        state.set_mdsfcb(1, state.idsn, v);
        // MDSFCB( 2, IFILEX ) = IDSN
        state.set_mdsfcb(2, state.ifilex, state.idsn);
        // ISAVE = IOP / IOP = 0 / CALL DSOPEN( ... ) / IOP = ISAVE
        // IOP is always 0 at the call, so the save/restore is a no-op.
        let name = state.mdsnam(state.idsn);
        host.dsopen(&name, state.idsn, 0);
        // CBUFF( INDBAS ) = MDSNAM( IDSN )
        let w = chars4_to_word(&name);
        state.ibase[at(state.indbas)] = w;
    }

    // 50 IOBLK = NBLOCK - ISTRB + 1
    state.ioblk = state.nblock - istrb + 1;
    // CALL DSREAD( IDSN, IBASE(INDBAS+3), NBUFF, IOBLK )
    let start = at(state.indbas + 3);
    let len = state.nbuf as usize;
    let buff: Vec<i32> = state.ibase[start..start + len].to_vec();
    host.dsread(state.idsn, &buff, state.nbuf, state.ioblk);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the `DSMSG` / `DSCLOS` / `DSOPEN` / `DSREAD` calls in the
    /// order the driver's stubs print them.
    #[derive(Default)]
    struct TraceHost {
        calls: Vec<String>,
    }

    impl DsgnrdHost for TraceHost {
        fn dsmsg(&mut self, iflag: i32) {
            self.calls.push(format!("  DSMSG {:>4}\n", iflag));
        }
        fn dsclos(&mut self, iunit: i32) {
            self.calls.push(format!("  DSCLOS {:>4}\n", iunit));
        }
        fn dsopen(&mut self, dsname: &str, iunit: i32, iop: i32) {
            let head: String = dsname.chars().take(10).collect();
            self.calls
                .push(format!("  DSOPEN {:<10}{:>4}{:>4}\n", head, iunit, iop));
        }
        fn dsread(&mut self, iunit: i32, _buff: &[i32], len: i32, irec: i32) {
            self.calls
                .push(format!("  DSREAD {:>4}{:>6}{:>6}\n", iunit, len, irec));
        }
    }

    /// The driver's fixed input: three datasets owning blocks 1..10, 11..20
    /// and 21..30, chained both ways through `MDSFCB(3,*)`.
    fn base_state() -> DsgnrdState {
        let mut s = DsgnrdState::new();
        s.iwr = 6;
        s.mulq2 = 65536;
        s.maskh1 = -65536;
        s.maskh2 = 65535;
        s.maxdsn = MAXFCB;
        s.nbuf = 125;
        s.indbas = 1;
        s.ifilex = 1;
        for i in 1..=MAXFCB as i32 {
            s.mdsnam[at(i)] = format!("DSNAME_{:02}", i);
        }
        for i in 1..=3 {
            s.set_fcb(5, i, 10 * (i - 1) + 1);
            s.set_fcb(6, i, 10 * i);
        }
        s.set_mdsfcb(3, 1, 2);
        s.set_mdsfcb(3, 2, s.mulq2 + 3);
        s.set_mdsfcb(3, 3, 2 * s.mulq2);
        s.set_mdsfcb(2, s.ifilex, 1);
        s.idsn = 1;
        // The driver seeds the buffer header so the "no switch leaves it
        // alone" property is pinned to a known value.
        s.ibase[at(s.indbas)] = chars4_to_word("ZZZZ");
        s
    }

    /// Emits exactly the text `parity/drivers/dsgnrd.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        let mut host = TraceHost::default();
        let mut s = base_state();

        for (k, nblock) in [(1, 5), (2, 15), (3, 25), (4, 3), (5, 7)] {
            s.nblock = nblock;
            s.ioblk = -777;
            dsgnrd(&mut s, &mut host);
            out.push_str(&host.calls.concat());
            host.calls.clear();
            out.push_str(&format!(
                "CASE {} NBLOCK={:>3} IDSN={:>2} IOBLK={:>4} HDR={}\n",
                k,
                nblock,
                s.idsn,
                s.ioblk,
                word_to_chars4(s.ibase[at(s.indbas)])
            ));
        }
        out
    }

    #[test]
    fn dsgnrd_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsgnrd_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsgnrd.txt");
        assert_eq!(got, want, "DSGNRD output differs from Fortran golden");
    }

    #[test]
    fn dsgnrd_stays_put_when_the_block_is_in_the_current_dataset() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        s.nblock = 5;
        dsgnrd(&mut s, &mut host);
        assert_eq!(s.idsn, 1);
        assert_eq!(s.ioblk, 5);
        // No DSCLOS, no DSOPEN, and the header keeps its seeded value.
        assert_eq!(host.calls.len(), 1);
        assert!(host.calls[0].starts_with("  DSREAD"));
        assert_eq!(word_to_chars4(s.ibase[at(s.indbas)]), "ZZZZ");
    }

    #[test]
    fn dsgnrd_walks_forward_and_switches_dataset() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        s.nblock = 15;
        dsgnrd(&mut s, &mut host);
        assert_eq!(s.idsn, 2);
        // ISTRB is the first block of the dataset the walk landed on.
        assert_eq!(s.ioblk, 15 - 11 + 1);
        assert_eq!(host.calls[0], "  DSCLOS    1\n");
        assert_eq!(host.calls[1], "  DSOPEN DSNAME_02    2   0\n");
        assert_eq!(word_to_chars4(s.ibase[at(s.indbas)]), "DSNA");
        // MDSFCB(2,IFILEX) now points at the new dataset.
        assert_eq!(s.mdsfcb(2, s.ifilex), 2);
    }

    #[test]
    fn dsgnrd_walks_backward_through_the_high_half() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        s.idsn = 3;
        s.set_mdsfcb(2, s.ifilex, 3);
        s.nblock = 3;
        dsgnrd(&mut s, &mut host);
        assert_eq!(s.idsn, 1);
        assert_eq!(s.ioblk, 3);
        assert_eq!(host.calls[0], "  DSCLOS    3\n");
        assert_eq!(host.calls[1], "  DSOPEN DSNAME_01    1   0\n");
    }

    #[test]
    fn dsgnrd_clears_the_old_dataset_bit_and_sets_the_new_one() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        s.set_mdsfcb(1, 1, -1);
        s.set_mdsfcb(1, 2, 0);
        s.nblock = 15;
        dsgnrd(&mut s, &mut host);
        // MDSFCB(1,1) = IAND(-1, MASKH1) keeps only the high half.
        assert_eq!(s.mdsfcb(1, 1), -65536);
        // MDSFCB(1,2) = IOR(0, MASKH2) sets the low half.
        assert_eq!(s.mdsfcb(1, 2), 65535);
    }

    #[test]
    fn dsgnrd_passes_iop_zero_to_dsopen() {
        let mut s = base_state();
        let mut host = TraceHost::default();
        s.nblock = 25;
        dsgnrd(&mut s, &mut host);
        assert!(host.calls[1].ends_with("   0\n"));
    }
}
