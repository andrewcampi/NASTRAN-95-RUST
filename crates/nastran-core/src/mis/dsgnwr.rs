//! Port of `mds/dsgnwr.f` — write a block to a GINO dataset, switching
//! datasets when the block does not belong to the current one.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSGNWR
//!         COMMON /SYSTEM/ ISYBUF, IWR
//!       INCLUDE 'XNSTRN.COM'
//!       INCLUDE 'GINOX.COM'
//!       INCLUDE 'DSIOF.COM'
//!         CHARACTER*4     CBUFF(3)
//!         EQUIVALENCE     (CBUFF,IBASE)
//!         IDSN   = MDSFCB( 2,IFILEX )
//!         IDSNR  = IDSN
//!    10   ISTRB  = FCB( 5,IDSNR  )
//!         IF ( NBLOCK .GE. ISTRB ) GO TO 20
//!         INEXT  = MDSFCB( 3,IDSNR  ) / MULQ2
//!         GO TO 40
//!    20   IALLOC = FCB( 7, IDSNR )
//!         IF ( NBLOCK .LE. ( IALLOC+ISTRB-1 ) ) GO TO 50
//!         IF ( IDSN .EQ. 8 ) CALL DSMSG( 9 )
//!         INEXT  = IAND( MDSFCB( 3,IDSNR ), MASKH2 )
//!         IF ( INEXT .NE. 0 ) GO TO 40
//!         MAXPR1 = MAXPRI + 1
//!         DO 30 I = MAXPR1, MAXFCB
//!         IAVAIL = MDSFCB( 3,I )
//!         IF ( IAVAIL .NE. 0 ) GO TO 30
//!         IFIRST = IALLOC + ISTRB
//!         IALLOC = 20000000
//!         FCB( 5,I ) = IFIRST
//!         FCB( 6,I ) = IFIRST-1
//!         MDSFCB( 3,I ) = IDSNR * MULQ2
//!         INEXT  = I
//!         MDSFCB( 3,IDSNR ) = IOR( MDSFCB( 3,IDSNR ), I )
//!         GO TO 40
//!    30   CONTINUE
//!    40   IDSNR  = INEXT
//!         IF ( IDSNR .GE. 1 .AND. IDSNR .LE. MAXDSN ) GO TO 10
//!         CALL DSMSG ( 122 )
//!    50   IF ( IDSN .EQ. IDSNR ) GO TO 60
//!         CALL DSCLOS( IDSN )
//!         MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
//!         IDSN   = IDSNR
//!         MDSFCB( 1,IDSN )   =  IOR( MDSFCB( 1,IDSN ), MASKH2 )
//!         MDSFCB( 2,IFILEX ) = IDSN
//!         CALL DSMSG( 8 )
//!         IDEVIC = 0
//!         DO 55 KK = 1, NUMDEV
//!         MDSNAM(IDSN)(1:2) = DEV(KK)
//!         ISAVE = IOP
//!         IOP = 0
//!         CALL DSOPEN( MDSNAM( IDSN ), IDSN, IOP )
//!         IOP = ISAVE
//!         CBUFF( INDBAS ) = MDSNAM( IDSN )
//!         CALL DSWRIT( IDSN, IBASE( INDBAS+3 ), NBUFF, IOBLK, ICCER )
//!         IF ( ICCER .EQ. 0 ) GO TO 60
//!         CALL DSCLOS (IDSN)
//!    55   CONTINUE
//!    57   WRITE ( IWR, 901 )
//!   901   FORMAT(///,' NO MORE DISK SPACE AVAILABLE, JOB ABORTED.')
//!         CALL DSMSG( 122 )
//!    60   IOBLK  = NBLOCK - ISTRB + 1
//!         CALL DSWRIT( IDSN, IBASE( INDBAS+3 ), NBUFF, IOBLK, ICCER )
//!         IF ( ICCER .NE. 0 ) GO TO 70
//!         LASBLK = FCB( 6,IDSN )
//!         IF ( LASBLK .GE. NBLOCK ) GO TO 7000
//!         FCB( 6,IDSN ) = FCB( 6,IDSN ) + 1
//!         GO TO 7000
//!    70   IF ( ICCER .NE. 28 ) CALL DSMSG( 101 )
//!         IF ( IDSN .LE. 21 .AND. IDSN .NE. 8 .AND. IDSN .NE. 9) GO TO 80
//!         ITEST = INDEX( MDSNAM(8), 'ZAP' )
//!         IF ( IDSN .EQ. 8  .AND. ITEST .EQ. 0 ) GO TO 80
//!         FCB( 7,IFILEX ) = FCB( 6,IFILEX )
//!         IDSNR = IDSN
//!         GO TO 10
//!    80   WRITE ( IWR, 902 )
//!   902   FORMAT(///,' NO MORE DISK SPACE AVAILABLE IN DEFAULT DIRECTORY',
//!      &             ' FOR PERMANENT FILES',/,' JOB ABORTED')
//!         CALL DSMSG( 122 )
//!  7000   RETURN
//!         END
//! ```
//!
//! `DSGNWR` has no dummy arguments. It walks the `MDSFCB` chain to find the
//! dataset that owns `NBLOCK`, allocating a new dataset when the chain runs
//! out, then writes the buffer and advances the last-block counter.
//!
//! The `COMMON` blocks (`/SYSTEM/`, `/ZZZZZZ/` from `XNSTRN.COM`, `/GINOX/`
//! from `GINOX.COM`, `/DSIO/`, `/DSNAME/` and `/DSDEVC/` from `DSIOF.COM`,
//! `/DBM/` and `/FCB/`) are *not* ported as globals. They are modelled as the
//! owned [`DsgnwrState`] struct, so the routine has no hidden state.
//!
//! `DSMSG`, `DSCLOS`, `DSOPEN` and `DSWRIT` are separate modules and are *not*
//! part of this ticket, so all four calls are modelled through the
//! [`DsgnwrHost`] trait.
//!
//! Details that are load-bearing and are reproduced exactly:
//!
//! * `CBUFF` is `CHARACTER*4 CBUFF(3)` equivalenced to `IBASE`, so
//!   `CBUFF(INDBAS) = MDSNAM(IDSN)` stores the **first four characters** of
//!   the 80-character name into `IBASE(INDBAS)` as a little-endian word.
//! * `IOP` is an uninitialised local in the oracle; it is set to 0 before
//!   every `DSOPEN` call, so `DSOPEN` always receives `IOP = 0`. The
//!   save/restore around the call is a no-op for observable behaviour and is
//!   transcribed as such.
//! * The `DO 30` allocation loop exits with `GO TO 40` on the first free
//!   `MDSFCB` column, so at most one dataset is allocated per call.
//! * When the `DO 55` device loop exhausts every device, control falls
//!   through label 57 into label 60 and the write is attempted anyway.
//!
//! The Fortran remains the oracle; `parity/golden/dsgnwr.txt` is captured
//! from `parity/drivers/dsgnwr.f` built against the pinned baseline.

/// `MAXPRI` from `DSIOF.COM`.
pub const MAXPRI: i32 = 80;

/// `MAXFCB` from `DSIOF.COM`: the number of columns of `FCB` and `MDSFCB`.
pub const MAXFCB: i32 = 89;

/// First dimension of `FCB(17,MAXFCB)` from `DSIOF.COM`.
pub const FCB_ROWS: usize = 17;

/// First dimension of `MDSFCB(3,NUMFCB)` from `GINOX.COM`.
pub const MDSFCB_ROWS: usize = 3;

/// Number of `CHARACTER*2` device names in `COMMON /DSDEVC/ DEV(10)`.
pub const DEV_LEN: usize = 10;

/// Length of one `CHARACTER*80` entry of `COMMON /DSNAME/ MDSNAM(MAXFCB)`.
pub const MDSNAM_LEN: usize = 80;

/// The `IALLOC` sentinel the allocation loop stores: `IALLOC = 20000000`.
pub const IALLOC_SENTINEL: i32 = 20_000_000;

/// The `ICCER` value that means "no more disk space": `IF ( ICCER .NE. 28 )`.
pub const ICCER_DISK_FULL: i32 = 28;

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

/// The `COMMON` state `DSGNWR` reads and writes.
///
/// Field names are the Fortran `COMMON` variable names, lowercased. The
/// arrays are flat and column-major, exactly as Fortran lays them out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsgnwrState {
    /// `COMMON /GINOX/ MDSFCB(3,NUMFCB)`, column-major.
    pub mdsfcb: Vec<i32>,
    /// `COMMON /FCB/ FCB(17,MAXFCB)`, column-major.
    pub fcb: Vec<i32>,
    /// `COMMON /ZZZZZZ/ IBASE(700000)`.
    pub ibase: Vec<i32>,
    /// `COMMON /DSNAME/ MDSNAM(MAXFCB)`, each entry exactly
    /// [`MDSNAM_LEN`] characters.
    pub mdsnam: Vec<String>,
    /// `COMMON /DSDEVC/ DEV(10)`, each entry exactly two characters.
    pub dev: Vec<String>,
    /// `COMMON /DSDEVC/ NUMDEV`.
    pub numdev: i32,
    /// `COMMON /DBM/ IFILEX`.
    pub ifilex: i32,
    /// `COMMON /DBM/ INDBAS`.
    pub indbas: i32,
    /// `COMMON /DBM/ NBLOCK`.
    pub nblock: i32,
    /// `COMMON /DSIO/ IOBLK`.
    pub ioblk: i32,
    /// `COMMON /DSIO/ NBUFF`.
    pub nbuf: i32,
    /// `MAXPRI` from `DSIOF.COM`.
    pub maxpri: i32,
    /// `MAXFCB` from `DSIOF.COM`.
    pub maxfcb: i32,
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

impl DsgnwrState {
    /// A state with every array sized from the pinned `DSIOF.COM` /
    /// `GINOX.COM` parameters and every scalar zeroed.
    pub fn new() -> Self {
        DsgnwrState {
            mdsfcb: vec![0; MDSFCB_ROWS * MAXFCB as usize],
            fcb: vec![0; FCB_ROWS * MAXFCB as usize],
            ibase: vec![0; 700_000],
            mdsnam: vec![" ".repeat(MDSNAM_LEN); MAXFCB as usize],
            dev: vec!["  ".to_string(); DEV_LEN],
            numdev: 0,
            ifilex: 0,
            indbas: 0,
            nblock: 0,
            ioblk: 0,
            nbuf: 0,
            maxpri: MAXPRI,
            maxfcb: MAXFCB,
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
}

impl Default for DsgnwrState {
    fn default() -> Self {
        Self::new()
    }
}

/// The four external entry points `DSGNWR` calls.
///
/// Each is a separate module and is *not* part of this ticket, so the port
/// takes them as a caller-supplied host.
pub trait DsgnwrHost {
    /// `CALL DSMSG ( IFLAG )`.
    fn dsmsg(&mut self, iflag: i32);
    /// `CALL DSCLOS ( IUNIT )`.
    fn dsclos(&mut self, iunit: i32);
    /// `CALL DSOPEN ( DSNAME, IUNIT, IOP )`.
    fn dsopen(&mut self, dsname: &str, iunit: i32, iop: i32);
    /// `CALL DSWRIT ( IUNIT, BUFF, LEN, IREC, ICCERR )`, returning `ICCERR`.
    fn dswrit(&mut self, iunit: i32, buff: &[i32], len: i32, irec: i32) -> i32;
}

/// The first four characters of `s` as a little-endian `INTEGER` word.
///
/// This is the `CHARACTER*4 CBUFF(3)` / `INTEGER IBASE` `EQUIVALENCE`:
/// `CBUFF(INDBAS) = MDSNAM(IDSN)` truncates the 80-character name to four
/// characters and stores their bytes in memory order.
fn chars4_to_word(s: &str) -> i32 {
    let mut bytes = [b' '; 4];
    for (slot, b) in bytes.iter_mut().zip(s.bytes()) {
        *slot = b;
    }
    i32::from_le_bytes(bytes)
}

/// 1-based position of `needle` in `haystack`, or 0 when absent.
///
/// This is Fortran's `INDEX( MDSNAM(8), 'ZAP' )`.
fn index_of(haystack: &str, needle: &str) -> i32 {
    match haystack.find(needle) {
        Some(byte_pos) => (haystack[..byte_pos].chars().count() + 1) as i32,
        None => 0,
    }
}

/// Replace the first two characters of `s` with `prefix`.
///
/// This is `MDSNAM(IDSN)(1:2) = DEV(KK)`.
fn set_prefix(s: &mut String, prefix: &str) {
    let mut chars: Vec<char> = s.chars().collect();
    for (slot, c) in chars.iter_mut().zip(prefix.chars()) {
        *slot = c;
    }
    *s = chars.into_iter().collect();
}

/// Port of `SUBROUTINE DSGNWR`.
///
/// Returns the exact text the Fortran writes to `IWR` (the two "no more disk
/// space" messages), and drives `host` through the same `DSMSG` / `DSCLOS` /
/// `DSOPEN` / `DSWRIT` call sequence the oracle performs.
///
/// The statements are in the exact source order of `mds/dsgnwr.f`; the
/// `GO TO 10` restart from label 70 is modelled as an outer loop.
///
/// # Panics
///
/// Panics if `INDBAS` or the `NBUFF`-word buffer at `IBASE(INDBAS+3)` falls
/// outside `ibase`, which in Fortran would be an out-of-bounds reference into
/// the `ZZZZZZ` common block.
pub fn dsgnwr(state: &mut DsgnwrState, host: &mut dyn DsgnwrHost) -> String {
    let mut out = String::new();

    // IDSN = MDSFCB( 2, IFILEX )
    let mut idsn = state.mdsfcb(2, state.ifilex);
    // IDSNR = IDSN
    let mut idsnr = idsn;

    // The `GO TO 10` at label 70 restarts the whole walk.
    'restart: loop {
        // ---- labels 10 .. 40: walk the MDSFCB chain ---------------------
        let mut istrb;
        loop {
            // 10 ISTRB = FCB( 5, IDSNR )
            istrb = state.fcb(5, idsnr);

            let mut inext;
            // IF ( NBLOCK .GE. ISTRB ) GO TO 20
            if state.nblock >= istrb {
                // 20 IALLOC = FCB( 7, IDSNR )
                let mut ialloc = state.fcb(7, idsnr);

                // IF ( NBLOCK .LE. ( IALLOC+ISTRB-1 ) ) GO TO 50
                if state.nblock <= ialloc + istrb - 1 {
                    break;
                }

                // IF ( IDSN .EQ. 8 ) CALL DSMSG( 9 )
                if idsn == 8 {
                    host.dsmsg(9);
                }

                // INEXT = IAND( MDSFCB( 3,IDSNR ), MASKH2 )
                inext = state.mdsfcb(3, idsnr) & state.maskh2;

                // IF ( INEXT .NE. 0 ) GO TO 40
                if inext == 0 {
                    // MAXPR1 = MAXPRI + 1
                    let maxpr1 = state.maxpri + 1;
                    // DO 30 I = MAXPR1, MAXFCB
                    for i in maxpr1..=state.maxfcb {
                        // IAVAIL = MDSFCB( 3,I )
                        let iavail = state.mdsfcb(3, i);
                        // IF ( IAVAIL .NE. 0 ) GO TO 30
                        if iavail != 0 {
                            continue;
                        }
                        // IFIRST = IALLOC + ISTRB
                        let ifirst = ialloc + istrb;
                        // IALLOC = 20000000
                        ialloc = IALLOC_SENTINEL;
                        // FCB( 5,I ) = IFIRST
                        state.set_fcb(5, i, ifirst);
                        // FCB( 6,I ) = IFIRST-1
                        state.set_fcb(6, i, ifirst - 1);
                        // MDSFCB( 3,I ) = IDSNR * MULQ2
                        state.set_mdsfcb(3, i, idsnr * state.mulq2);
                        // INEXT = I
                        inext = i;
                        // MDSFCB( 3,IDSNR ) = IOR( MDSFCB( 3,IDSNR ), I )
                        let merged = state.mdsfcb(3, idsnr) | i;
                        state.set_mdsfcb(3, idsnr, merged);
                        // GO TO 40
                        break;
                    }
                    // 30 CONTINUE -- falling out of the loop leaves INEXT at
                    // the IAND result, which is 0.
                    let _ = ialloc;
                }
            } else {
                // INEXT = MDSFCB( 3,IDSNR ) / MULQ2
                inext = state.mdsfcb(3, idsnr) / state.mulq2;
            }

            // 40 IDSNR = INEXT
            idsnr = inext;
            // IF ( IDSNR .GE. 1 .AND. IDSNR .LE. MAXDSN ) GO TO 10
            if idsnr >= 1 && idsnr <= state.maxdsn {
                continue;
            }
            // CALL DSMSG ( 122 )
            host.dsmsg(122);
            break;
        }

        // ---- label 50: switch datasets if the owner changed -------------
        // IF ( IDSN .EQ. IDSNR ) GO TO 60
        if idsn != idsnr {
            // CALL DSCLOS( IDSN )
            host.dsclos(idsn);
            // MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
            let masked = state.mdsfcb(1, idsn) & state.maskh1;
            state.set_mdsfcb(1, idsn, masked);
            // IDSN = IDSNR
            idsn = idsnr;
            // MDSFCB( 1,IDSN ) = IOR( MDSFCB( 1,IDSN ), MASKH2 )
            let merged = state.mdsfcb(1, idsn) | state.maskh2;
            state.set_mdsfcb(1, idsn, merged);
            // MDSFCB( 2,IFILEX ) = IDSN
            state.set_mdsfcb(2, state.ifilex, idsn);
            // CALL DSMSG( 8 )
            host.dsmsg(8);

            // IDEVIC = 0  -- assigned and never read by the oracle.

            let mut switched = false;
            // DO 55 KK = 1, NUMDEV
            for kk in 1..=state.numdev {
                // MDSNAM(IDSN)(1:2) = DEV(KK)
                let prefix = state.dev[at(kk)].clone();
                set_prefix(&mut state.mdsnam[at(idsn)], &prefix);

                // ISAVE = IOP / IOP = 0 / CALL DSOPEN( MDSNAM(IDSN), IDSN, IOP )
                // IOP is an uninitialised local in the oracle and is always
                // set to 0 before the call, so DSOPEN always sees 0.
                let name = state.mdsnam[at(idsn)].clone();
                host.dsopen(&name, idsn, 0);
                // IOP = ISAVE  -- restores a value that is never read again.

                // CBUFF( INDBAS ) = MDSNAM( IDSN )
                state.ibase[at(state.indbas)] = chars4_to_word(&name);

                // CALL DSWRIT( IDSN, IBASE( INDBAS+3 ), NBUFF, IOBLK, ICCER )
                let iccer = {
                    let start = at(state.indbas + 3);
                    let end = start + state.nbuf as usize;
                    host.dswrit(idsn, &state.ibase[start..end], state.nbuf, state.ioblk)
                };
                // IF ( ICCER .EQ. 0 ) GO TO 60
                if iccer == 0 {
                    switched = true;
                    break;
                }
                // CALL DSCLOS (IDSN)
                host.dsclos(idsn);
            }
            // 55 CONTINUE

            if !switched {
                // 57 WRITE ( IWR, 901 )
                //    FORMAT(///,' NO MORE DISK SPACE AVAILABLE, JOB ABORTED.')
                out.push_str("\n\n\n NO MORE DISK SPACE AVAILABLE, JOB ABORTED.\n");
                // CALL DSMSG( 122 )
                host.dsmsg(122);
            }
        }

        // ---- label 60: write the block ---------------------------------
        // IOBLK = NBLOCK - ISTRB + 1
        state.ioblk = state.nblock - istrb + 1;
        // CALL DSWRIT( IDSN, IBASE( INDBAS+3 ), NBUFF, IOBLK, ICCER )
        let iccer = {
            let start = at(state.indbas + 3);
            let end = start + state.nbuf as usize;
            host.dswrit(idsn, &state.ibase[start..end], state.nbuf, state.ioblk)
        };
        // IF ( ICCER .NE. 0 ) GO TO 70
        if iccer == 0 {
            // LASBLK = FCB( 6,IDSN )
            let lasblk = state.fcb(6, idsn);
            // IF ( LASBLK .GE. NBLOCK ) GO TO 7000
            if lasblk < state.nblock {
                // FCB( 6,IDSN ) = FCB( 6,IDSN ) + 1
                let bumped = state.fcb(6, idsn) + 1;
                state.set_fcb(6, idsn, bumped);
            }
            // GO TO 7000
            return out;
        }

        // ---- label 70: the write failed --------------------------------
        // IF ( ICCER .NE. 28 ) CALL DSMSG( 101 )
        if iccer != ICCER_DISK_FULL {
            host.dsmsg(101);
        }
        // IF ( IDSN .LE. 21 .AND. IDSN .NE. 8 .AND. IDSN .NE. 9) GO TO 80
        if !(idsn <= 21 && idsn != 8 && idsn != 9) {
            // ITEST = INDEX( MDSNAM(8), 'ZAP' )
            let itest = index_of(&state.mdsnam[at(8)], "ZAP");
            // IF ( IDSN .EQ. 8 .AND. ITEST .EQ. 0 ) GO TO 80
            if !(idsn == 8 && itest == 0) {
                // FCB( 7,IFILEX ) = FCB( 6,IFILEX )
                let last = state.fcb(6, state.ifilex);
                state.set_fcb(7, state.ifilex, last);
                // IDSNR = IDSN
                idsnr = idsn;
                // GO TO 10
                continue 'restart;
            }
        }

        // ---- label 80: give up -----------------------------------------
        // WRITE ( IWR, 902 )
        //   FORMAT(///,' NO MORE DISK SPACE AVAILABLE IN DEFAULT DIRECTORY',
        //              ' FOR PERMANENT FILES',/,' JOB ABORTED')
        out.push_str(
            "\n\n\n NO MORE DISK SPACE AVAILABLE IN DEFAULT DIRECTORY FOR PERMANENT FILES\n JOB ABORTED\n",
        );
        // CALL DSMSG( 122 )
        host.dsmsg(122);
        // 7000 RETURN
        return out;
    }
}

#[cfg(test)]
mod tests_support {
    use super::*;

    /// The call log the driver's stubs build: `(kind, value)` pairs where
    /// kind 1 = DSMSG, 2 = DSCLOS, 3 = DSOPEN unit, 4 = DSOPEN iop,
    /// 5 = DSWRIT unit, 6 = DSWRIT record, 7 = DSWRIT length,
    /// 8 = DSWRIT first buffer word.
    #[derive(Default)]
    pub struct LoggingHost {
        pub log: Vec<(i32, i32)>,
        pub iccq: Vec<i32>,
        nicc: usize,
    }

    impl LoggingHost {
        fn push(&mut self, kind: i32, value: i32) {
            self.log.push((kind, value));
        }
    }

    impl DsgnwrHost for LoggingHost {
        fn dsmsg(&mut self, iflag: i32) {
            self.push(1, iflag);
        }
        fn dsclos(&mut self, iunit: i32) {
            self.push(2, iunit);
        }
        fn dsopen(&mut self, _dsname: &str, iunit: i32, iop: i32) {
            self.push(3, iunit);
            self.push(4, iop);
        }
        fn dswrit(&mut self, iunit: i32, buff: &[i32], len: i32, irec: i32) -> i32 {
            self.push(5, iunit);
            self.push(6, irec);
            self.push(7, len);
            self.push(8, buff[0]);
            let iccer = self.iccq.get(self.nicc).copied().unwrap_or(0);
            self.nicc += 1;
            iccer
        }
    }

    /// The fixed state every case starts from, matching the driver's reset
    /// block plus its one-time setup.
    pub fn base_state() -> DsgnwrState {
        let mut s = DsgnwrState::new();
        s.iwr = 6;
        s.mulq2 = 1 << 16;
        s.maskh1 = 0xFFFF_0000u32 as i32;
        s.maskh2 = 0x0000_FFFFu32 as i32;
        s.maxdsn = MAXFCB;
        s.nbuf = 8;
        s.indbas = 1;
        s.ifilex = 1;
        s.numdev = 2;
        s.dev[0] = "AA".to_string();
        s.dev[1] = "BB".to_string();
        s
    }

}

#[cfg(test)]
mod tests {
    use super::tests_support::{base_state, LoggingHost};
    use super::*;

    /// Emits exactly the text `parity/drivers/dsgnwr.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();

        for k in 1..=8 {
            // RESET THE WHOLE STATE
            let mut s = base_state();
            s.ibase[0] = 0x1111_1111u32 as i32;
            let mut host = LoggingHost::default();

            // ---- per-case setup -------------------------------------
            match k {
                1 => {
                    // SIMPLE WRITE: NBLOCK inside the current dataset.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_fcb(5, 5, 1);
                    s.set_fcb(7, 5, 100);
                    s.set_fcb(6, 5, 0);
                    s.nblock = 3;
                }
                2 => {
                    // LASBLK >= NBLOCK: the counter is not advanced.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_fcb(5, 5, 1);
                    s.set_fcb(7, 5, 100);
                    s.set_fcb(6, 5, 10);
                    s.nblock = 3;
                }
                3 => {
                    // NBLOCK < ISTRB: follow the previous pointer to 6.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_mdsfcb(3, 5, 6 * s.mulq2);
                    s.set_fcb(5, 5, 10);
                    s.set_fcb(7, 5, 100);
                    s.set_fcb(5, 6, 1);
                    s.set_fcb(7, 6, 100);
                    s.set_fcb(6, 6, 0);
                    s.nblock = 3;
                }
                4 => {
                    // NBLOCK > IALLOC+ISTRB-1 with a next pointer.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_mdsfcb(3, 5, 6);
                    s.set_fcb(5, 5, 1);
                    s.set_fcb(7, 5, 2);
                    s.set_fcb(5, 6, 1);
                    s.set_fcb(7, 6, 100);
                    s.set_fcb(6, 6, 0);
                    s.nblock = 5;
                }
                5 => {
                    // NBLOCK > IALLOC+ISTRB-1 with no next pointer: allocate.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_fcb(5, 5, 1);
                    s.set_fcb(7, 5, 2);
                    for i in 81..=89 {
                        s.set_mdsfcb(3, i, 1);
                    }
                    s.set_mdsfcb(3, 83, 0);
                    s.set_fcb(7, 83, 100);
                    s.nblock = 5;
                }
                6 => {
                    // Write fails with ICCER = 5 on a low dataset.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_fcb(5, 5, 1);
                    s.set_fcb(7, 5, 100);
                    s.nblock = 3;
                    host.iccq = vec![5];
                }
                7 => {
                    // Write fails with ICCER = 28: no message 101.
                    s.set_mdsfcb(2, 1, 5);
                    s.set_fcb(5, 5, 1);
                    s.set_fcb(7, 5, 100);
                    s.nblock = 3;
                    host.iccq = vec![28];
                }
                _ => {
                    // Write fails on a high dataset: restart the walk.
                    s.set_mdsfcb(2, 1, 30);
                    s.set_fcb(5, 30, 1);
                    s.set_fcb(7, 30, 100);
                    s.set_fcb(6, 30, 0);
                    s.nblock = 3;
                    host.iccq = vec![5, 0];
                }
            }

            // ---- the call under test --------------------------------
            out.push_str(&dsgnwr(&mut s, &mut host));

            // ---- report ---------------------------------------------
            out.push_str(&format!(
                "CASE {} NBLOCK={:>4} IOBLK={:>4}\n",
                k, s.nblock, s.ioblk
            ));
            out.push_str(&format!(
                "IDSN {:>8}{:>8}{:>8}{:>8}\n",
                s.mdsfcb(2, 1),
                s.fcb(6, 5),
                s.fcb(6, 6),
                s.fcb(6, 30)
            ));
            out.push_str(&format!(
                "ALLOC{:>8}{:>8}{:>8}\n",
                s.fcb(5, 83),
                s.fcb(6, 83),
                s.mdsfcb(3, 83)
            ));
            out.push_str(&format!(
                "MDS1  {:08X} {:08X} {:08X}\n",
                s.mdsfcb(1, 5) as u32,
                s.mdsfcb(1, 6) as u32,
                s.mdsfcb(1, 30) as u32
            ));
            out.push_str(&format!("CBUF  {:08X}\n", s.ibase[0] as u32));
            out.push_str(&format!("NLOG {:>3}\n", host.log.len()));
            for (kind, value) in &host.log {
                out.push_str(&format!("  LOG {:>3}{:>8}\n", kind, value));
            }
        }
        out
    }

    #[test]
    fn dsgnwr_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsgnwr_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsgnwr.txt");
        assert_eq!(got, want, "DSGNWR output differs from Fortran golden");
    }
}

#[cfg(test)]
mod capability_tests {
    use super::tests_support::*;
    use super::*;

    #[test]
    fn dsgnwr_allocates_the_first_free_mdsfcb_column() {
        // NBLOCK is past the current dataset's range and the chain has no
        // next pointer, so the DO 30 loop allocates the first free column
        // (83) and packs the chain into MDSFCB(3,5).
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_fcb(5, 5, 1);
        s.set_fcb(7, 5, 2);
        for i in 81..=89 {
            s.set_mdsfcb(3, i, 1);
        }
        s.set_mdsfcb(3, 83, 0);
        s.set_fcb(7, 83, 100);
        s.nblock = 5;

        let mut host = LoggingHost::default();
        dsgnwr(&mut s, &mut host);

        // IFIRST = IALLOC + ISTRB = 2 + 1 = 3, and FCB(6,83) = IFIRST-1 = 2.
        assert_eq!(s.fcb(5, 83), 3);
        // The write then succeeded, so the last-block counter advanced to 3.
        assert_eq!(s.fcb(6, 83), 3);
        // MDSFCB(3,83) = IDSNR * MULQ2 = 5 * 65536.
        assert_eq!(s.mdsfcb(3, 83), 5 * 65536);
        // MDSFCB(3,5) = IOR( 0, 83 ) = 83.
        assert_eq!(s.mdsfcb(3, 5), 83);
        // The walk then switched to dataset 83.
        assert_eq!(s.mdsfcb(2, 1), 83);
    }

    #[test]
    fn dsgnwr_disk_switch_masks_the_open_flags() {
        // Switching from dataset 5 to 6 clears the low half of MDSFCB(1,5)
        // and sets the low half of MDSFCB(1,6).
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_mdsfcb(3, 5, 6 * s.mulq2);
        s.set_fcb(5, 5, 10);
        s.set_fcb(7, 5, 100);
        s.set_fcb(5, 6, 1);
        s.set_fcb(7, 6, 100);
        s.nblock = 3;
        // Give dataset 5 a non-zero low half so the mask is observable.
        s.set_mdsfcb(1, 5, 0x0000_1234);

        let mut host = LoggingHost::default();
        dsgnwr(&mut s, &mut host);

        assert_eq!(s.mdsfcb(1, 5), 0x0000_1234 & s.maskh1);
        assert_eq!(s.mdsfcb(1, 6), s.maskh2);
        assert_eq!(s.mdsfcb(2, 1), 6);
        // DSMSG(8) announces the switch.
        assert!(host.log.contains(&(1, 8)));
        // DSCLOS(5) closes the old dataset.
        assert!(host.log.contains(&(2, 5)));
    }

    #[test]
    fn dsgnwr_cbuff_stores_the_first_four_name_characters() {
        // CBUFF(INDBAS) = MDSNAM(IDSN) truncates the 80-character name to
        // four characters and stores them little-endian.
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_mdsfcb(3, 5, 6 * s.mulq2);
        s.set_fcb(5, 5, 10);
        s.set_fcb(7, 5, 100);
        s.set_fcb(5, 6, 1);
        s.set_fcb(7, 6, 100);
        s.nblock = 3;

        let mut host = LoggingHost::default();
        dsgnwr(&mut s, &mut host);

        // MDSNAM(6)(1:2) = DEV(1) = 'AA', so the first four characters are
        // 'AA' followed by two blanks.
        assert_eq!(s.ibase[0], i32::from_le_bytes([b'A', b'A', b' ', b' ']));
        assert_eq!(s.mdsnam[5].chars().take(4).collect::<String>(), "AA  ");
    }

    #[test]
    fn dsgnwr_restarts_the_walk_after_a_failed_write_on_a_high_dataset() {
        // ICCER = 5 on dataset 30 (> 21) takes the label 70 restart: the
        // last-block counter is copied into FCB(7,IFILEX) and the walk runs
        // again from IDSNR = IDSN.
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 30);
        s.set_fcb(5, 30, 1);
        s.set_fcb(7, 30, 100);
        s.set_fcb(6, 30, 0);
        s.nblock = 3;

        let mut host = LoggingHost::default();
        host.iccq = vec![5, 0];
        let text = dsgnwr(&mut s, &mut host);

        // Two DSWRIT calls: the failing one and the successful retry.
        let writes = host.log.iter().filter(|(k, _)| *k == 5).count();
        assert_eq!(writes, 2);
        // DSMSG(101) is reported for ICCER != 28.
        assert!(host.log.contains(&(1, 101)));
        // The retry succeeded, so no "no more disk space" text was written.
        assert!(text.is_empty(), "unexpected text: {:?}", text);
        // FCB(7,IFILEX) was set from FCB(6,IFILEX) before the restart.
        assert_eq!(s.fcb(7, 1), 0);
    }

    #[test]
    fn dsgnwr_reports_902_when_a_low_dataset_cannot_be_written() {
        // ICCER = 5 on dataset 5 (<= 21, not 8 or 9) goes straight to
        // label 80: the 902 message plus DSMSG(122).
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_fcb(5, 5, 1);
        s.set_fcb(7, 5, 100);
        s.nblock = 3;

        let mut host = LoggingHost::default();
        host.iccq = vec![5];
        let text = dsgnwr(&mut s, &mut host);

        assert_eq!(
            text,
            "\n\n\n NO MORE DISK SPACE AVAILABLE IN DEFAULT DIRECTORY FOR PERMANENT FILES\n JOB ABORTED\n"
        );
        assert!(host.log.contains(&(1, 101)));
        assert!(host.log.contains(&(1, 122)));
    }

    #[test]
    fn dsgnwr_skips_message_101_for_iccer_28() {
        // ICCER = 28 is the "disk full" code and does not report 101.
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_fcb(5, 5, 1);
        s.set_fcb(7, 5, 100);
        s.nblock = 3;

        let mut host = LoggingHost::default();
        host.iccq = vec![28];
        dsgnwr(&mut s, &mut host);

        assert!(!host.log.contains(&(1, 101)));
        assert!(host.log.contains(&(1, 122)));
    }

    #[test]
    fn dsgnwr_advances_the_last_block_counter_only_when_needed() {
        // LASBLK < NBLOCK advances FCB(6,IDSN); LASBLK >= NBLOCK does not.
        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_fcb(5, 5, 1);
        s.set_fcb(7, 5, 100);
        s.set_fcb(6, 5, 0);
        s.nblock = 3;
        dsgnwr(&mut s, &mut LoggingHost::default());
        assert_eq!(s.fcb(6, 5), 1);

        let mut s = base_state();
        s.set_mdsfcb(2, 1, 5);
        s.set_fcb(5, 5, 1);
        s.set_fcb(7, 5, 100);
        s.set_fcb(6, 5, 10);
        s.nblock = 3;
        dsgnwr(&mut s, &mut LoggingHost::default());
        assert_eq!(s.fcb(6, 5), 10);
    }

    #[test]
    fn dsgnwr_index_of_matches_fortran_index() {
        // INDEX returns a 1-based position, or 0 when the needle is absent.
        assert_eq!(index_of("ZAPFILE", "ZAP"), 1);
        assert_eq!(index_of("MYZAP", "ZAP"), 3);
        assert_eq!(index_of("NOPE", "ZAP"), 0);
    }
}
