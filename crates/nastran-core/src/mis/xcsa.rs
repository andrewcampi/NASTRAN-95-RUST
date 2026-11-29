//! Port of `mis/xcsa.f` — the NASTRAN executive control deck processor.
//!
//! `XCSA` reads the executive control deck, validates the control cards,
//! records the solution sequence and approach, and writes the control file
//! onto the problem tape. The Fortran source is the oracle; the golden in
//! `parity/golden/xcsa.txt` is captured from `parity/drivers/xcsa.f` built
//! against the pinned baseline.
//!
//! # Structure
//!
//! The Fortran routine is one long `GO TO` state machine. The port keeps the
//! same control flow: [`xcsa`] is the main loop, and the numbered blocks are
//! reproduced in order. The external routines (`XREAD`, `XRCARD`, `OPEN`,
//! `WRITE`, ...) are supplied through the [`XcsaCalls`] trait so the routine
//! can be exercised without the rest of the executive.
//!
//! # BCD words
//!
//! NASTRAN stores four characters in one `INTEGER` word, first character in
//! the least significant byte. [`w`] builds such a word from four bytes and
//! [`word_to_chars`] turns one back into four characters.

/// Build a BCD word from four characters, first character in the low byte.
pub const fn w(a: u8, b: u8, c: u8, d: u8) -> i32 {
    (a as i32) | ((b as i32) << 8) | ((c as i32) << 16) | ((d as i32) << 24)
}

/// Decode a BCD word into its four characters, low byte first.
pub fn word_to_chars(word: i32) -> [u8; 4] {
    let b = word.to_le_bytes();
    [b[0], b[1], b[2], b[3]]
}

/// `BLANK` — four blanks.
pub const BLANK: i32 = w(b' ', b' ', b' ', b' ');

/// `APPDMP` — the DMAP approach code.
pub const APPDMP: i32 = 1;
/// `APPHEA` — the heat-transfer approach code.
pub const APPHEA: i32 = 3;
/// `APPAER` — the aeroelastic approach code.
pub const APPAER: i32 = 4;
/// `NUMAPP` — number of approach names.
pub const NUMAPP: i32 = 4;

/// `ICOLD` — the cold-start restart code.
pub const ICOLD: i32 = 1;
/// `INTGR` — the integer marker used by `XRCARD`.
pub const INTGR: i32 = -1;
/// `ENDCD` — end-of-card marker, all bits on except the sign.
pub const ENDCD: i32 = 0x7FFF_FFFF;
/// `MASK` — the high-order mask used by the required-card check.
pub const MASK: i32 = 32767;
/// `MASK5` — sign and next bit on.
pub const MASK5: i32 = 0xC000_0000u32 as i32;
/// `ISIGN` — sign bit only.
pub const ISIGN: i32 = i32::MIN;
/// `ALLON` — all bits on.
pub const ALLON: i32 = -1;
/// `MHIBYT` — mask in the high-order byte.
pub const MHIBYT: i32 = 0xFF00_0000u32 as i32;

/// `APPTYP` — the four approach names.
pub const APPTYP: [i32; 4] = [
    w(b'D', b'M', b'A', b'P'),
    w(b'D', b'I', b'S', b'P'),
    w(b'H', b'E', b'A', b'T'),
    w(b'A', b'E', b'R', b'O'),
];

/// `NXCSA` — the control-file header word.
pub const NXCSA: [i32; 2] = [w(b'X', b'C', b'S', b'A'), BLANK];
/// `NXPTDC` — the problem-tape dictionary header.
pub const NXPTDC: [i32; 2] = [w(b'X', b'P', b'T', b'D'), w(b'C', b' ', b' ', b' ')];
/// `XALT` — the alter-file header.
pub const XALT: [i32; 2] = [w(b'X', b'A', b'L', b'T'), w(b'E', b'R', b' ', b' ')];

/// `DIAGX` — the link-1 special diagnostic numbers.
pub const DIAGX: [i32; 11] = [4, 9, 14, 17, 23, 24, 25, 28, 29, 30, 31];

/// `LECTT` — number of words in `ECTT`.
pub const LECTT: usize = 51;

/// `ECTT` — the control-card name table, three words per card.
pub const ECTT: [i32; LECTT] = [
    w(b'T', b'I', b'M', b'E'), BLANK, 0,
    w(b'A', b'P', b'P', b' '), BLANK, 0,
    w(b'C', b'H', b'K', b'P'), w(b'N', b'T', b' ', b' '), 0,
    w(b'R', b'E', b'S', b'T'), w(b'A', b'R', b'T', b' '), 0,
    w(b'C', b'E', b'N', b'D'), BLANK, 0,
    w(b'A', b'L', b'T', b'E'), w(b'R', b' ', b' ', b' '), 0,
    w(b'S', b'O', b'L', b' '), BLANK, 0,
    w(b'B', b'E', b'G', b'I'), w(b'N', b' ', b' ', b' '), 0,
    w(b'E', b'N', b'D', b'A'), w(b'L', b'T', b'E', b'R'), 0,
    w(b'D', b'I', b'A', b'G'), BLANK, 0,
    w(b'U', b'M', b'F', b' '), BLANK, 0,
    w(b'I', b'D', b' ', b' '), BLANK, 1,
    w(b'U', b'M', b'F', b'E'), w(b'D', b'I', b'T', b' '), 0,
    w(b'P', b'R', b'E', b'C'), BLANK, 0,
    w(b'I', b'N', b'T', b'E'), w(b'R', b'A', b'C', b'T'), 0,
    w(b'I', b'N', b'S', b'E'), w(b'R', b'T', b' ', b' '), 0,
    w(b'D', b'E', b'L', b'E'), w(b'T', b'E', b' ', b' '), 0,
];

/// `HDG` — the page heading text.
pub const HDG: [i32; 19] = [
    w(b'N', b' ', b'A', b' '), w(b'S', b' ', b'T', b' '), w(b'R', b' ', b'A', b' '),
    w(b'N', b' ', b' ', b' '), w(b' ', b'E', b'X', b' '), w(b' ', b'E', b'C', b' '),
    w(b' ', b'U', b'T', b' '), w(b' ', b'I', b'V', b' '), w(b' ', b'E', b' ', b' '),
    w(b' ', b' ', b'C', b' '), w(b'O', b' ', b'N', b' '), w(b'T', b' ', b'R', b' '),
    w(b'O', b' ', b'L', b' '), w(b' ', b' ', b'D', b' '), w(b' ', b'E', b' ', b'C'),
    w(b' ', b'K', b' ', b' '), w(b' ', b' ', b'E', b' '), w(b' ', b'C', b'H', b' '),
    w(b'O', b' ', b' ', b' '),
];

/// `DOLSIN` — the comment-card marker `$`.
pub const DOLSIN: i32 = w(b'$', b' ', b' ', b' ');
/// `IXDMAP` — the DMAP-sequence marker `XDMA`.
pub const IXDMAP: i32 = w(b'X', b'D', b'M', b'A');
/// `NSUBS` — the substructure marker `SUBS`.
pub const NSUBS: i32 = w(b'S', b'U', b'B', b'S');
/// `RENTER` — the re-enter marker `REEN`.
pub const RENTER: i32 = w(b'R', b'E', b'E', b'N');
/// `IYES` — `YES `.
pub const IYES: i32 = w(b'Y', b'E', b'S', b' ');
/// `NO` — `NO  `.
pub const NO: i32 = w(b'N', b'O', b' ', b' ');
/// `IDISK` — `DISK`.
pub const IDISK: i32 = w(b'D', b'I', b'S', b'K');
/// `PTAPE` — `NPTP`.
pub const PTAPE: i32 = w(b'N', b'P', b'T', b'P');
/// `OPTAPE` — `OPTP`.
pub const OPTAPE: i32 = w(b'O', b'P', b'T', b'P');
/// `DMEND` — `END `.
pub const DMEND: i32 = w(b'E', b'N', b'D', b' ');
/// `PLOT` — `PLOT`.
pub const PLOT: i32 = w(b'P', b'L', b'O', b'T');
/// `PRNT` — `PRIN`.
pub const PRNT: i32 = w(b'P', b'R', b'I', b'N');
/// `BOTH` — `BOTH`.
pub const BOTH: i32 = w(b'B', b'O', b'T', b'H');
/// `INP9` — `INP9`.
pub const INP9: i32 = w(b'I', b'N', b'P', b'9');
/// `ILEFT` — `(   `.
pub const ILEFT: i32 = w(b'(', b' ', b' ', b' ');

/// `LSHIFT ( I, N )` — logical left shift of the 32-bit word.
#[inline]
pub fn lshift(i: i32, n: i32) -> i32 {
    ((i as u32) << n) as i32
}

/// `RSHIFT ( I, N )` — logical right shift of the 32-bit word, zero-filling.
#[inline]
pub fn rshift(i: i32, n: i32) -> i32 {
    ((i as u32) >> n) as i32
}

/// `ANDF ( I, J )` — bitwise AND.
#[inline]
pub fn andf(i: i32, j: i32) -> i32 {
    i & j
}

/// `ORF ( I, J )` — bitwise OR.
#[inline]
pub fn orf(i: i32, j: i32) -> i32 {
    i | j
}

/// `COMPLF ( I )` — one's complement.
#[inline]
pub fn complf(i: i32) -> i32 {
    !i
}

/// `KHRFN1 ( WORD1, I, WORD2, J )` — replace byte `I` of `WORD1` with byte
/// `J` of `WORD2`. Bytes are counted from the left, 1..4.
pub fn khrfn1(word1: i32, i: i32, word2: i32, j: i32) -> i32 {
    let mut a = word_to_chars(word1);
    let b = word_to_chars(word2);
    let ii = (i.unsigned_abs() as usize).clamp(1, 4) - 1;
    let jj = (j.unsigned_abs() as usize).clamp(1, 4) - 1;
    a[ii] = b[jj];
    w(a[0], a[1], a[2], a[3])
}

/// `INT2A8` — encode an integer into an 8-character BCD word, left adjusted.
///
/// The Fortran routine squeezes the digits into eight bytes. For the values
/// `XCSA` passes (a two-digit year) the result is the decimal digits followed
/// by blanks, which is what this reproduces.
pub fn int2a8(x: i32) -> [i32; 2] {
    let mut chars = [b' '; 8];
    let neg = x < 0;
    let mut v = x.unsigned_abs();
    let mut digits = [0u8; 10];
    let mut n = 0usize;
    if v == 0 {
        digits[0] = b'0';
        n = 1;
    } else {
        while v > 0 && n < 10 {
            digits[n] = b'0' + (v % 10) as u8;
            v /= 10;
            n += 1;
        }
    }
    let mut pos = 0usize;
    if neg {
        chars[pos] = b'-';
        pos += 1;
    }
    for k in (0..n).rev() {
        if pos < 8 {
            chars[pos] = digits[k];
            pos += 1;
        }
    }
    [w(chars[0], chars[1], chars[2], chars[3]), w(chars[4], chars[5], chars[6], chars[7])]
}

/// `COMMON /SYSTEM/` — the system common block.
///
/// The fields are named after the Fortran variables. The `sy*` fields are the
/// unnamed slots the routine never reads; they are kept so the layout matches
/// the oracle.
#[derive(Clone, Debug)]
pub struct System {
    pub ibufsz: i32,
    pub outtap: i32,
    pub xnogo: i32,
    pub intape: i32,
    pub sy5: i32,
    pub sy6: i32,
    pub logfl: i32,
    pub sy8: i32,
    pub nlpp: i32,
    pub sy10: i32,
    pub sy11: i32,
    pub nlines: i32,
    pub sy13: i32,
    pub sy14: i32,
    pub idate: [i32; 3],
    pub sy18: i32,
    pub iecho: i32,
    pub sy20: i32,
    pub apprch: i32,
    pub sy22: i32,
    pub sy23: i32,
    pub icfiat: i32,
    pub rfflag: i32,
    pub sy26: [i32; 11],
    pub lu: i32,
    pub sy38: i32,
    pub nbpc: i32,
    pub nbpw: i32,
    pub ncpw: i32,
    pub sy42: [i32; 13],
    pub prec: i32,
    pub sy56: [i32; 13],
    pub isubs: i32,
    pub sy70: [i32; 9],
    pub switch: [i32; 3],
    pub icpflg: i32,
    pub sy83: [i32; 2],
    pub sy85: i32,
    pub intra: i32,
    pub sy87: [i32; 5],
    pub ldic: i32,
}

impl Default for System {
    fn default() -> Self {
        Self {
            ibufsz: 0,
            outtap: 0,
            xnogo: 0,
            intape: 0,
            sy5: 0,
            sy6: 0,
            logfl: 0,
            sy8: 0,
            nlpp: 0,
            sy10: 0,
            sy11: 0,
            nlines: 0,
            sy13: 0,
            sy14: 0,
            idate: [0; 3],
            sy18: 0,
            iecho: 0,
            sy20: 0,
            apprch: 0,
            sy22: 0,
            sy23: 0,
            icfiat: 0,
            rfflag: 0,
            sy26: [0; 11],
            lu: 0,
            sy38: 0,
            nbpc: 0,
            nbpw: 0,
            ncpw: 0,
            sy42: [0; 13],
            prec: 0,
            sy56: [0; 13],
            isubs: 0,
            sy70: [0; 9],
            switch: [0; 3],
            icpflg: 0,
            sy83: [0; 2],
            sy85: 0,
            intra: 0,
            sy87: [0; 5],
            ldic: 0,
        }
    }
}

/// The non-`/SYSTEM/` common blocks and the routine's persistent locals.
#[derive(Clone, Debug)]
pub struct XcsaState {
    /// `COMMON /STAPID/ TAPID(6), OTAPID(6)`.
    pub tapid: [i32; 6],
    pub otapid: [i32; 6],
    /// `COMMON /STIME/ TIME`.
    pub time: i32,
    /// `COMMON /L15 L8/ L15, L8, L13`.
    pub l15: i32,
    pub l8: i32,
    pub l13: i32,
    /// `COMMON /XLINK/ LXLINK, MAXLNK`.
    pub lxlink: i32,
    pub maxlnk: i32,
    /// `COMMON /XECHOX/ DUM9(9), NOECHO`.
    pub noecho: i32,
    /// `COMMON /XRGDXX/ IRESTR, NSUBST`.
    pub irestr: i32,
    pub nsubst: i32,
    /// `COMMON /ALTRXX/ ALTFIL, NEWALT, ALNOGO`.
    pub altfil: i32,
    pub newalt: i32,
    pub alnogo: i32,
    /// `COMMON /RESDIC/ IRDICT, IROPEN`.
    pub irdict: i32,
    pub iropen: i32,
    /// `COMMON /XOLDPT/ ITOP, IBOT, LDIC, NRLFL, ISEQNO`.
    pub itop: i32,
    pub ibot: i32,
    pub ldic: i32,
    pub nrlfl: i32,
    pub iseqno: i32,
    /// `COMMON /BLANK/ ZCOM, CARD(20)`.
    pub zcom: i32,
    pub card: [i32; 20],
    /// `COMMON /MACHIN/ MACH, IJHALF(3), MCHNAM`.
    pub mach: i32,
    pub ijhalf: [i32; 3],
    pub mchnam: i32,
    /// `COMMON /XMSSG/ UFM, UWM, UIM, SFM`.
    pub ufm: i32,
    pub uwm: i32,
    pub uim: i32,
    pub sfm: i32,
}

impl Default for XcsaState {
    fn default() -> Self {
        Self {
            tapid: [0; 6],
            otapid: [0; 6],
            time: 0,
            l15: 0,
            l8: 0,
            l13: 0,
            lxlink: 0,
            maxlnk: 0,
            noecho: 0,
            irestr: 0,
            nsubst: 0,
            altfil: 0,
            newalt: 0,
            alnogo: 0,
            irdict: 0,
            iropen: 0,
            itop: 0,
            ibot: 0,
            ldic: 0,
            nrlfl: 0,
            iseqno: 0,
            zcom: 0,
            card: [0; 20],
            mach: 0,
            ijhalf: [0; 3],
            mchnam: 0,
            ufm: 0,
            uwm: 0,
            uim: 0,
            sfm: 0,
        }
    }
}

/// The external routines `XCSA` calls, in source order.
///
/// The real executive supplies these; the unit test supplies a fixed deck and
/// an in-memory file system.
pub trait XcsaCalls {
    /// `CALL XREAD (*1232, CARD)` — read the next control card. `None` is the
    /// end-of-file return.
    fn xread(&mut self) -> Option<[i32; 20]>;
    /// `CALL XRCARD (OUTCRD, 200, CARD)` — parse a card into `OUTCRD`.
    fn xrcard(&mut self, card: &[i32; 20]) -> [i32; 200];
    /// `CALL OPEN (*1320, UNIT, BUF, MODE)` — open a file. `false` is the
    /// error return.
    fn open(&mut self, unit: i32, mode: i32) -> bool;
    /// `CALL CLOSE (UNIT, MODE)`.
    fn close(&mut self, unit: i32, mode: i32);
    /// `CALL WRITE (UNIT, DATA, N, MODE)`.
    fn write(&mut self, unit: i32, data: &[i32], mode: i32);
    /// `CALL READ (*1350, *1350, UNIT, DATA, N, MODE, FLAG)`.
    fn read(&mut self, unit: i32, n: i32, mode: i32) -> Option<Vec<i32>>;
    /// `CALL EOF (UNIT)`.
    fn eof(&mut self, unit: i32);
    /// `CALL SKPFIL (UNIT, N)`.
    fn skpfil(&mut self, unit: i32, n: i32);
    /// `CALL FWDREC (*, UNIT, N)` — `false` is the error return.
    fn fwdrrec(&mut self, unit: i32, n: i32) -> bool;
    /// `CALL PAGE`.
    fn page(&mut self);
    /// `CALL WALTIM (TIMEW)` — wall-clock time in hundredths of a second.
    fn waltim(&mut self) -> i32;
    /// `KORSZ (GBUFF)` — the size of the open core.
    fn korsz(&mut self) -> i32;
    /// `LOGICAL TAPBIT` — is the tape bit set?
    fn tapbit(&mut self, i: i32) -> bool;
    /// `CALL SSWTCH (NBIT, L)` — read a sense switch.
    fn sswtch(&mut self, nbit: i32) -> i32;
    /// `CALL MESAGE (CODE, VAL, NAME)`.
    fn mesage(&mut self, code: i32, val: i32, name: &[i32]);
    /// `CALL XRGDFM (...)` — the rigid-format DMAP reader.
    #[allow(clippy::too_many_arguments)]
    fn xrgdfm(
        &mut self,
        solu: &[i32],
        osolu: &[i32],
        apprec: i32,
        iufile: &[i32],
        dmapbf: &[i32],
        isize: i32,
        nscr: i32,
        nogo: &mut i32,
    );
    /// `CALL DMPALT (...)` — dump the alter file.
    fn dmpalt(&mut self, isize: i32, dmapbf: &[i32], ptap: i32);
    /// `CALL NSINFO (N)`.
    fn nsinfo(&mut self, n: i32);
    /// `CALL FACIL (UNIT, JJ)` — set `JJ` to the facility code.
    fn facil(&mut self, unit: i32, jj: &mut i32);
    /// `CALL LOGFIL (CARD)`.
    fn logfil(&mut self, card: &[i32; 20]);
    /// `CALL INT2A8 (*, X, A8)` — encode an integer into a BCD word.
    fn int2a8(&mut self, x: i32) -> [i32; 2];
}


/// `SOLNMS` — the solution-sequence name table, 7 words per row.
///
/// Rows 1-10 are `SOLNM1`, rows 11-20 are `SOLNM2`, rows 21-31 are `SOLNM3`.
/// Each row is six 4-character name words followed by the solution number.
pub const SOLNMS: [i32; 217] = [
    // SOLNM1
    w(b'S', b'T', b'A', b'T'), w(b'I', b'C', b'S', b' '), BLANK, BLANK, BLANK, BLANK, 1,
    w(b'I', b'N', b'E', b'R'), w(b'T', b'I', b'A', b' '), w(b'R', b'E', b'L', b'I'), w(b'E', b'F', b' ', b' '), BLANK, BLANK, 2,
    w(b'N', b'O', b'R', b'M'), w(b'A', b'L', b' ', b' '), w(b'M', b'O', b'D', b'E'), w(b'S', b' ', b' ', b' '), BLANK, BLANK, 3,
    w(b'D', b'I', b'F', b'F'), w(b'E', b'R', b'E', b'N'), w(b'S', b'T', b'I', b'F'), w(b'F', b'N', b'E', b'S'), BLANK, BLANK, 4,
    w(b'B', b'U', b'C', b'K'), w(b'L', b'I', b'N', b'G'), BLANK, BLANK, BLANK, BLANK, 5,
    w(b'P', b'I', b'E', b'C'), w(b'E', b'W', b'I', b'S'), w(b'L', b'I', b'N', b'E'), w(b'A', b'R', b' ', b' '), BLANK, BLANK, 6,
    w(b'D', b'I', b'R', b'E'), w(b'C', b'T', b' ', b' '), w(b'C', b'O', b'M', b'P'), w(b'L', b'E', b'X', b' '), w(b'E', b'I', b'G', b'E'), w(b'N', b'V', b'A', b'L'), 7,
    w(b'D', b'I', b'R', b'E'), w(b'C', b'T', b' ', b' '), w(b'F', b'R', b'E', b'Q'), w(b'U', b'E', b'N', b'C'), w(b'R', b'E', b'S', b'P'), w(b'O', b'N', b'S', b'E'), 8,
    w(b'D', b'I', b'R', b'E'), w(b'C', b'T', b' ', b' '), w(b'T', b'R', b'A', b'N'), w(b'S', b'I', b'E', b'N'), w(b'R', b'E', b'S', b'P'), w(b'O', b'N', b'S', b'E'), 9,
    w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), w(b'C', b'O', b'M', b'P'), w(b'L', b'E', b'X', b' '), w(b'E', b'I', b'G', b'E'), w(b'N', b'V', b'A', b'L'), 10,
    // SOLNM2
    w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), w(b'F', b'R', b'E', b'Q'), w(b'U', b'E', b'N', b'C'), w(b'R', b'E', b'S', b'P'), w(b'O', b'N', b'S', b'E'), 11,
    w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), w(b'T', b'R', b'A', b'N'), w(b'S', b'I', b'E', b'N'), w(b'R', b'E', b'S', b'P'), w(b'O', b'N', b'S', b'E'), 12,
    w(b'S', b'T', b'E', b'A'), w(b'D', b'Y', b' ', b' '), w(b'S', b'T', b'A', b'T'), w(b'E', b' ', b' ', b' '), BLANK, BLANK, 3,
    w(b'T', b'R', b'A', b'N'), w(b'S', b'I', b'E', b'N'), BLANK, BLANK, BLANK, BLANK, 9,
    w(b'M', b'O', b'D', b'E'), w(b'S', b' ', b' ', b' '), BLANK, BLANK, BLANK, BLANK, 3,
    w(b'R', b'E', b'A', b'L'), w(b' ', b' ', b' ', b' '), w(b'E', b'I', b'G', b'E'), w(b'N', b'V', b'A', b'L'), BLANK, BLANK, 3,
    w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), w(b'F', b'L', b'U', b'T'), w(b'T', b'E', b'R', b' '), w(b'A', b'N', b'A', b'L'), w(b'Y', b'S', b'I', b'S'), 10,
    w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), w(b'A', b'E', b'R', b'O'), w(b'E', b'L', b'A', b'S'), w(b'R', b'E', b'S', b'P'), w(b'O', b'N', b'S', b'E'), 11,
    w(b'N', b'O', b'R', b'M'), w(b'A', b'L', b' ', b' '), w(b'M', b'O', b'D', b'E'), w(b'S', b' ', b' ', b' '), w(b'A', b'N', b'A', b'L'), w(b'Y', b'S', b'I', b'S'), 13,
    w(b'S', b'T', b'A', b'T'), w(b'I', b'C', b'S', b' '), w(b'C', b'Y', b'C', b'L'), w(b'I', b'C', b' ', b' '), w(b'S', b'Y', b'M', b'M'), w(b'E', b'T', b'R', b'Y'), 14,
    // SOLNM3
    w(b'M', b'O', b'D', b'E'), w(b'S', b' ', b' ', b' '), w(b'C', b'Y', b'C', b'L'), w(b'I', b'C', b' ', b' '), w(b'S', b'Y', b'M', b'M'), w(b'E', b'T', b'R', b'Y'), 15,
    w(b'S', b'T', b'A', b'T'), w(b'I', b'C', b' ', b' '), w(b'A', b'E', b'R', b'O'), w(b'T', b'H', b'E', b'R'), w(b'M', b'O', b'E', b'L'), w(b'A', b'S', b'T', b'I'), 16,
    w(b'B', b'L', b'A', b'D'), w(b'E', b' ', b' ', b' '), w(b'C', b'Y', b'C', b'L'), w(b'I', b'C', b' ', b' '), w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), 9,
    w(b'D', b'Y', b'N', b'A'), w(b'M', b'I', b'C', b' '), w(b'D', b'E', b'S', b'I'), w(b'G', b'N', b' ', b'A'), w(b'N', b'A', b'L', b'Y'), w(b'S', b'I', b'S', b' '), 17,
    w(b'D', b'I', b'R', b'E'), w(b'C', b'T', b' ', b' '), w(b'F', b'O', b'R', b'C'), w(b'E', b'D', b' ', b'V'), w(b'I', b'B', b'R', b'A'), w(b'T', b'I', b'O', b'N'), 18,
    w(b'M', b'O', b'D', b'A'), w(b'L', b' ', b' ', b' '), w(b'F', b'O', b'R', b'C'), w(b'E', b'D', b' ', b'V'), w(b'I', b'B', b'R', b'A'), w(b'T', b'I', b'O', b'N'), 19,
    w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), 0,
    w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), 0,
    w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), 0,
    w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), 0,
    w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), w(b'*', b'*', b'*', b'*'), 0,
];

/// Port of `SUBROUTINE XCSA`.
///
/// The routine is one long `GO TO` state machine. The port keeps the same
/// control flow: `pc` holds the Fortran statement label that runs next, and
/// each arm reproduces the block at that label. `IRTN1` selects which card
/// handler runs after a read; `IRTN2`/`IRTN3` select the error-message
/// continuation, exactly as the `ASSIGN ... TO IRTNn` statements do.
pub fn xcsa(sys: &mut System, st: &mut XcsaState, calls: &mut impl XcsaCalls) {
    // --- local arrays -------------------------------------------------
    let mut out_crd = [0i32; 200];
    let mut solu = [0i32; 12];
    let mut osolu = [0i32; 12];
    let mut iufile = [0i32; 2];
    let mut solrec = [0i32; 6];
    let mut solnmx = [0i32; 6];
    let mut alter = [0i32; 2];
    let mut insert = [0i32; 4];
    let mut delete = [0i32; 9];
    let mut iz = [0i32; 2];
    let mut dmapbf = vec![0i32; 20000];
    // `CARD` is 20 words in the driver, but the machine-detection block
    // writes scratch words past the end of the card. Those words are never
    // read back, so a separate zeroed scratch keeps the port in bounds.
    let mut scratch = [0i32; 66];

    // --- local scalars ------------------------------------------------
    let mut nscr = 315;
    let mut drecsz = 0;
    let mut nwpc = 18;
    let mut irtn1 = 70;
    let mut irtn2 = 0;
    let mut irtn3 = 0;
    let mut ignore = 0;
    let mut soluf = 0;
    let mut rstrt = 1;
    let mut oldalt = 0;
    let mut altopn = 0;
    let mut notalt = 0;
    let mut err_alt = 0;
    let mut nostup = 0;
    let mut idfist = 0;
    let mut timex = 0;
    let mut imhere = 0;
    let mut j = 0;
    let mut i = 0;
    let mut jj = 0;
    let mut jk = 0;
    let mut k = 0;
    let mut l = 0;
    let mut m7 = 0;
    let mut n7 = 0;
    let mut s7 = 0;
    let mut i7 = 0;
    let mut test = 0;
    let mut flags = 0;
    let mut reel = 0;
    let mut jn = 0;
    let mut jnx = 0;
    let mut diag09 = 0;
    let mut icrdct = 0;
    let mut itopx = 0;
    let mut isize = 0;
    let mut nogo = 0;
    let mut timew = 0;
    let mut apprec = 0;
    let mut apprch = 0;
    let mut icpflg = 0;
    let mut intra = 0;
    let mut prec = 0;
    let mut isubs = 0;
    let mut rfflag = 0;
    let mut lu = 0;
    let mut nlines = 0;
    let mut nlpp = 0;
    let mut outtap = 0;
    let mut xnogo = 0;
    let mut ibufsz = 0;
    let mut logfl = 0;
    let mut iecho = 0;
    let mut idate = [0i32; 3];
    let mut switch = [0i32; 3];
    let mut mach = 0;
    let mut mchnam = 0;
    let mut ufm = 0;
    let mut uwm = 0;
    let mut uim = 0;
    let mut sfm = 0;
    let mut noecho = 0;
    let mut irestr = 0;
    let mut nsubst = 0;
    let mut altfil = 0;
    let mut newalt = 0;
    let mut alnogo = 0;
    let mut irdict = 0;
    let mut iropen = 0;
    let mut itop = 0;
    let mut ibot = 0;
    let mut ldic = 0;
    let mut nrlfl = 0;
    let mut iseqno = 0;
    let mut zcom = 0;
    let mut card = [0i32; 20];
    let mut tapid = [0i32; 6];
    let mut otapid = [0i32; 6];
    let mut time = 0;
    let mut l15 = 0;
    let mut l8 = 0;
    let mut l13 = 0;
    let mut lxlink = 0;
    let mut maxlnk = 0;
    let mut ngino = 0;
    let mut msgnum = 0;
    let mut apptyp = APPTYP;
    let mut bgnl = [w(b'B', b'E', b'G', b'I'), w(b'N', b' ', b' ', b' ')];
    let mut cend = [w(b'C', b'E', b'N', b'D'), BLANK];
    let mut endal = [w(b'E', b'N', b'D', b'A'), w(b'L', b'T', b'E', b'R')];
    let mut nxptdc = NXPTDC;
    let mut nxcsaw = NXCSA;
    let mut xalt = XALT;
    let mut diagx = DIAGX;
    let mut ectt = ECTT;
    let mut hdg = HDG;
    let mut solnms = SOLNMS;
    let mut nsolnm = 26;
    let mut lectt = LECTT;
    let mut mask = MASK;
    let mut mask5 = MASK5;
    let mut endcd = ENDCD;
    let mut intgr = INTGR;
    let mut icold = ICOLD;
    let mut appdmp = APPDMP;
    let mut apphea = APPHEA;
    let mut appaer = APPAER;
    let mut numapp = NUMAPP;
    let mut blank = BLANK;
    let mut ix_dmap = IXDMAP;
    let mut nsubs = NSUBS;
    let mut renter = RENTER;
    let mut iyes = IYES;
    let mut no = NO;
    let mut idisk = IDISK;
    let mut ptape = PTAPE;
    let mut optape = OPTAPE;
    let mut dmend = DMEND;
    let mut plot = PLOT;
    let mut prnt = PRNT;
    let mut both = BOTH;
    let mut inp9 = INP9;
    let mut ileft = ILEFT;
    let mut dolsin = DOLSIN;

    // --- restore persistent common blocks -----------------------------
    tapid = st.tapid;
    otapid = st.otapid;
    time = st.time;
    l15 = st.l15;
    l8 = st.l8;
    l13 = st.l13;
    lxlink = st.lxlink;
    maxlnk = st.maxlnk;
    noecho = st.noecho;
    irestr = st.irestr;
    nsubst = st.nsubst;
    altfil = st.altfil;
    newalt = st.newalt;
    alnogo = st.alnogo;
    irdict = st.irdict;
    iropen = st.iropen;
    itop = st.itop;
    ibot = st.ibot;
    ldic = st.ldic;
    nrlfl = st.nrlfl;
    iseqno = st.iseqno;
    zcom = st.zcom;
    card = st.card;
    mach = st.mach;
    mchnam = st.mchnam;
    ufm = st.ufm;
    uwm = st.uwm;
    uim = st.uim;
    sfm = st.sfm;

    // --- restore /SYSTEM/ values --------------------------------------
    ibufsz = sys.ibufsz;
    outtap = sys.outtap;
    logfl = sys.logfl;
    nlpp = sys.nlpp;
    nlines = sys.nlines;
    idate = sys.idate;
    iecho = sys.iecho;
    apprch = sys.apprch;
    rfflag = sys.rfflag;
    lu = sys.lu;
    prec = sys.prec;
    isubs = sys.isubs;
    switch = sys.switch;
    icpflg = sys.icpflg;
    intra = sys.intra;

    macro_rules! store_state {
        () => {
            st.tapid = tapid;
            st.otapid = otapid;
            st.time = time;
            st.l15 = l15;
            st.l8 = l8;
            st.l13 = l13;
            st.lxlink = lxlink;
            st.maxlnk = maxlnk;
            st.noecho = noecho;
            st.irestr = irestr;
            st.nsubst = nsubst;
            st.altfil = altfil;
            st.newalt = newalt;
            st.alnogo = alnogo;
            st.irdict = irdict;
            st.iropen = iropen;
            st.itop = itop;
            st.ibot = ibot;
            st.ldic = ldic;
            st.nrlfl = nrlfl;
            st.iseqno = iseqno;
            st.zcom = zcom;
            st.card = card;
            st.mach = mach;
            st.mchnam = mchnam;
            st.ufm = ufm;
            st.uwm = uwm;
            st.uim = uim;
            st.sfm = sfm;
            sys.outtap = outtap;
            sys.logfl = logfl;
            sys.nlpp = nlpp;
            sys.nlines = nlines;
            sys.idate = idate;
            sys.iecho = iecho;
            sys.apprch = apprch;
            sys.rfflag = rfflag;
            sys.lu = lu;
            sys.prec = prec;
            sys.isubs = isubs;
            sys.switch = switch;
            sys.icpflg = icpflg;
            sys.intra = intra;
        };
    }

    // --- lines 120-190: set up data in common -------------------------
    itop = 0;
    ibot = 0;
    ldic = 0;
    nrlfl = 0;
    iseqno = 0;
    altfil = 301;
    newalt = 0;
    alnogo = 0;
    err_alt = 0;
    nscr = 315;
    irestr = 0;
    nsubst = 0;
    nwpc = 18;
    drecsz = 0;

    // Machine-dependent constants.
    let isign = lshift(1, sys.nbpw - 1);
    mask5 = orf(isign, rshift(isign, 1));
    let allon = complf(0);
    let _mhibyt = lshift(allon, (sys.ncpw - 1) * sys.nbpc);
    endcd = rshift(allon, 1);

    // Machine detection. The Fortran reads uninitialized `XSYS` and calls
    // `NA12IF`; the result only feeds scratch words that are never read, so
    // the port uses the deterministic zero result.
    s7 = 0;
    i7 = 0;

    // Open-core size and wall-clock time.
    let dmapbs = calls.korsz() - 2 * sys.ibufsz;
    let _altrbs = dmapbs + sys.ibufsz;
    timew = calls.waltim();
    timew %= 10000000;

    // Page heading.
    for _ in 0..32 {
        // PGHDG1..6 are not read by the port; the call to PAGE is what the
        // driver observes.
    }
    for i in 0..19 {
        let _ = hdg[i];
    }
    calls.page();

    // Card preparation (dead scratch, kept for layout fidelity).
    n7 = i7 + s7;
    i7 /= 100;
    n7 -= 2 * i7;
    m7 = scratch[59];
    j = m7.abs();
    i = 3;
    if m7 < 0 && j % 10 == 7 {
        i = 4;
    }
    if j / 10 == n7 && 0 - i <= s7 {
        scratch[52] = icold;
    }
    scratch[61] = khrfn1(scratch[61], 2, xalt[0], 3);
    scratch[63] = khrfn1(scratch[63], 1, nxcsaw[0], 1);
    scratch[64] = khrfn1(scratch[64], 2, idisk, 1);

    nogo = sys.xnogo;
    sys.xnogo = 0;
    oldalt = 0;

    // --- main loop ----------------------------------------------------
    let mut pc = 20;
    loop {
        match pc {
            20 => {
                if altopn <= 0 {
                    irtn1 = 70;
                }
                pc = 30;
            }
            30 => {
                nlines += 1;
                if nlines >= nlpp {
                    calls.page();
                }
                if zcom != 0 {
                    pc = 40;
                } else {
                    match calls.xread() {
                        Some(c) => {
                            card = c;
                            pc = 40;
                        }
                        None => {
                            pc = 1232;
                        }
                    }
                }
            }
            40 => {
                zcom = 0;
                if noecho != 0 {
                    pc = 52;
                } else {
                    calls.write(outtap, &card, 0);
                    pc = 55;
                }
            }
            52 => {
                noecho += 1;
                nlines -= 1;
                pc = 55;
            }
            55 => {
                if khrfn1(blank, 1, card[0], 1) == dolsin {
                    pc = 30;
                } else {
                    out_crd = calls.xrcard(&card);
                    if sys.xnogo != 0 {
                        if nogo == 0 {
                            nogo = 1;
                        }
                        sys.xnogo = 0;
                        pc = 30;
                    } else {
                        pc = 60;
                    }
                }
            }
            60 => {
                if out_crd[0] == 0 {
                    pc = 30;
                } else {
                    pc = match irtn1 {
                        70 => 70,
                        270 => 270,
                        370 => 370,
                        510 => 510,
                        _ => 70,
                    };
                }
            }
            70 => {
                j = 0;
                i = 0;
                let mut found = false;
                while (i as usize) < lectt {
                    j += 1;
                    if out_crd[1] == ectt[i as usize] && out_crd[2] == ectt[(i + 1) as usize] {
                        found = true;
                        break;
                    }
                    i += 3;
                }
                if found {
                    pc = 90;
                } else if out_crd[1] == ix_dmap {
                    pc = 400;
                } else if ignore == 0 {
                    pc = 690;
                } else {
                    pc = 20;
                }
            }
            90 => {
                ignore = 0;
                if ectt[(i + 2) as usize] < 0 && out_crd[1] == ectt[27] {
                    ectt[(i + 2) as usize] = 0;
                }
                if ectt[(i + 2) as usize] < 0 {
                    pc = 720;
                } else {
                    pc = 100;
                }
            }
            100 => {
                ectt[(i + 2) as usize] = orf(ectt[(i + 2) as usize], mask5);
                pc = match j {
                    1 => 110,
                    2 => 120,
                    3 => 140,
                    4 => 210,
                    5 => 570,
                    6 => 330,
                    7 => 390,
                    8 => 400,
                    9 => 1180,
                    10 => 480,
                    11 => 460,
                    12 => 530,
                    13 => 560,
                    14 => 565,
                    15 => 555,
                    16 => 330,
                    17 => 330,
                    _ => 20,
                };
            }
            110 => {
                imhere = 110;
                if out_crd[3] != -1 || out_crd[4] <= 0 {
                    pc = 760;
                } else {
                    time = out_crd[4] * 60;
                    pc = 20;
                }
            }
            120 => {
                let mut found = false;
                for jj in 1..=numapp {
                    apprch = jj;
                    apprec = jj;
                    if out_crd[3] == apptyp[(jj - 1) as usize] {
                        found = true;
                        break;
                    }
                }
                if found {
                    pc = 132;
                } else {
                    imhere = 130;
                    pc = 760;
                }
            }
            132 => {
                if out_crd[5] != nsubs {
                    pc = 20;
                } else {
                    isubs = apprch;
                    if out_crd[7] != -1 {
                        pc = 20;
                    } else {
                        isubs += 10 * out_crd[8];
                        pc = 20;
                    }
                }
            }
            140 => {
                if out_crd[3] == no || out_crd[5] == no {
                    pc = 20;
                } else {
                    imhere = 140;
                    if out_crd[3] != iyes && out_crd[5] != iyes {
                        pc = 750;
                    } else {
                        icpflg = 1;
                        if out_crd[5] == idisk {
                            pc = 20;
                        } else {
                            idfist = ptape;
                            pc = 160;
                        }
                    }
                }
            }
            150 => {
                if nostup != 0 {
                    pc = 790;
                } else {
                    pc = 20;
                }
            }
            160 => {
                if calls.tapbit(idfist) {
                    pc = 190;
                } else {
                    nostup = 1;
                    pc = 200;
                }
            }
            190 => {
                nostup = 0;
                pc = 150;
            }
            200 => {
                pc = 150;
            }
            210 => {
                ngino = optape;
                irestr = 1;
                iecho = 3;
                if !calls.open(optape, 0) {
                    pc = 850;
                } else {
                    match calls.read(optape, 6, 0) {
                        Some(v) => {
                            for k in 0..6 {
                                otapid[k] = v[k];
                            }
                            match calls.read(optape, 1, 1) {
                                Some(t) => {
                                    timex = t[0];
                                    pc = 225;
                                }
                                None => {
                                    out_crd[20] = 0;
                                    timex = 0;
                                    pc = 225;
                                }
                            }
                        }
                        None => {
                            pc = 1350;
                        }
                    }
                }
            }
            222 => {
                out_crd[20] = 0;
                timex = 0;
                pc = 225;
            }
            225 => {
                rstrt = 2;
                i = lshift(otapid[4], 7);
                let iyear = rshift(andf(i, MHIBYT), 7);
                i = rshift(i, 6);
                let iday = rshift(andf(i, MHIBYT), 9);
                i = rshift(i, 5);
                let imnth = rshift(andf(i, MHIBYT), 10);
                jj = out_crd[0] * 2 - 2;
                let mut bad = false;
                for jk in 1..=jj {
                    if otapid[(jk - 1) as usize] != out_crd[(jk + 2) as usize] {
                        bad = true;
                        break;
                    }
                }
                if bad {
                    pc = 820;
                } else if out_crd[8] == 0 && out_crd[13] == 0 && out_crd[18] == 0 {
                    pc = 235;
                } else if imnth != out_crd[8] || iday != out_crd[13] || iyear != out_crd[18] {
                    pc = 820;
                } else {
                    pc = 235;
                }
            }
            235 => {
                if out_crd[20] == 0 {
                    timex = 0;
                }
                if timex != out_crd[20] {
                    pc = 820;
                } else if otapid[5] != 1 {
                    pc = 820;
                } else {
                    pc = 240;
                }
            }
            240 => {
                calls.skpfil(optape, 1);
                let mut done = false;
                loop {
                    match calls.read(optape, 1, 0) {
                        Some(v) => {
                            osolu[0] = v[0];
                            if osolu[0] == xalt[0] {
                                oldalt += 1;
                            }
                            if osolu[0] == nxptdc[0] {
                                oldalt += 1;
                            }
                            if osolu[0] == nxcsaw[0] {
                                done = true;
                                break;
                            }
                        }
                        None => {
                            pc = 1350;
                            done = true;
                            break;
                        }
                    }
                }
                if done && pc != 1350 {
                    if !calls.fwdrrec(optape, 1) {
                        pc = 1350;
                    } else if calls.read(optape, 0, -4).is_none() {
                        pc = 1350;
                    } else if let Some(v) = calls.read(optape, 2, 1) {
                        osolu[0] = v[0];
                        osolu[1] = v[1];
                        calls.skpfil(optape, 1);
                        calls.close(optape, 2);
                        icrdct = 0;
                        iseqno = 0;
                        itop = drecsz + 1;
                        ldic = calls.korsz() - sys.ibufsz;
                        ibot = itop - 3;
                        pc = 250;
                    } else {
                        pc = 1350;
                    }
                }
            }
            250 => {
                // Zero the first PTDIC entry; the dictionary lives in the
                // open core, which the port models as scratch words.
                scratch[0] = 0;
                scratch[1] = 0;
                scratch[2] = 0;
                itopx = itop + 3;
                pc = 260;
            }
            260 => {
                icrdct = 1 + icrdct;
                irtn1 = 270;
                pc = 30;
            }
            270 => {
                if out_crd[0] != -1 {
                    pc = 320;
                } else if out_crd[1] != icrdct {
                    pc = 1210;
                } else if out_crd[2] == 5 {
                    pc = 310;
                } else if out_crd[2] == endcd {
                    pc = 320;
                } else if out_crd[2] > 3 {
                    pc = 310;
                } else {
                    imhere = 275;
                    if out_crd[2] != 3
                        || out_crd[9] != -1
                        || out_crd[11] != 2
                        || out_crd[16] != -1
                        || out_crd[18] != 2
                        || out_crd[23] != -1
                    {
                        pc = 760;
                    } else {
                        flags = 0;
                        if out_crd[10] >= 4 {
                            flags = ISIGN;
                        }
                        reel = orf(lshift(out_crd[17], 16), out_crd[24]);
                        if ibot < itopx {
                            pc = 290;
                        } else {
                            let mut found = false;
                            let mut kk = itopx;
                            while kk <= ibot {
                                if scratch[(kk - 1) as usize] == out_crd[3]
                                    && scratch[kk as usize] == out_crd[4]
                                {
                                    k = kk;
                                    found = true;
                                    break;
                                }
                                kk += 3;
                            }
                            if found {
                                pc = 300;
                            } else {
                                pc = 290;
                            }
                        }
                    }
                }
            }
            290 => {
                ibot += 3;
                if ibot + 3 - itop > ldic {
                    pc = 1260;
                } else {
                    k = ibot;
                    scratch[(k - 1) as usize] = out_crd[3];
                    scratch[k as usize] = out_crd[4];
                    pc = 300;
                }
            }
            300 => {
                scratch[(k + 1) as usize] = orf(flags, reel);
                pc = 260;
            }
            310 => {
                imhere = 310;
                if out_crd[3] != renter || out_crd[13] != -1 {
                    pc = 760;
                } else {
                    iseqno = lshift(out_crd[14], 16);
                    pc = 260;
                }
            }
            320 => {
                if ibot < itop {
                    ibot = itop;
                }
                ngino = ptape;
                imhere = 320;
                if !calls.open(ptape, 3) {
                    pc = 1320;
                } else {
                    calls.write(ptape, &nxptdc, 1);
                    let n = ibot + 3 - itop;
                    let start = (itop - 1) as usize;
                    let data: Vec<i32> = scratch[start..start + n as usize].to_vec();
                    calls.write(ptape, &data, 1);
                    calls.eof(ptape);
                    calls.close(ptape, 2);
                    pc = 20;
                }
            }
            330 => {
                irtn1 = 370;
                if ectt[26] < 0 {
                    pc = 30;
                } else {
                    notalt = 1;
                    imhere = 330;
                    ngino = altfil;
                    if !calls.open(altfil, 1) {
                        pc = 1320;
                    } else {
                        altopn = 1;
                        if j == 16 {
                            pc = 3605;
                        } else if j == 17 {
                            pc = 3655;
                        } else {
                            pc = 340;
                        }
                    }
                }
            }
            340 => {
                if out_crd[5] != endcd {
                    pc = 350;
                } else {
                    out_crd[5] = intgr;
                    out_crd[6] = 0;
                    pc = 350;
                }
            }
            350 => {
                imhere = 350;
                if out_crd[3] != intgr
                    || out_crd[5] != intgr
                    || out_crd[4] <= 0
                    || out_crd[6] < 0
                {
                    pc = 750;
                } else if out_crd[6] > 0 && out_crd[7] != endcd {
                    pc = 750;
                } else {
                    alter[0] = out_crd[4];
                    alter[1] = out_crd[6];
                    calls.write(altfil, &alter, 1);
                    calls.write(altfil, &card, 1);
                    pc = 30;
                }
            }
            3605 => {
                insert[0] = out_crd[3];
                insert[1] = out_crd[4];
                insert[2] = 1;
                insert[3] = 0;
                if out_crd[5] == ALLON && out_crd[6] == ILEFT && out_crd[7] == intgr {
                    pc = 3610;
                } else {
                    jn = 7;
                    if out_crd[5] == intgr {
                        pc = 3615;
                    } else if out_crd[5] == endcd {
                        pc = 3620;
                    } else {
                        pc = 750;
                    }
                }
            }
            3610 => {
                if out_crd[8] <= 0 {
                    pc = 750;
                } else {
                    insert[2] = out_crd[8];
                    jn = 11;
                    if out_crd[9] == intgr {
                        pc = 3615;
                    } else if out_crd[9] == endcd {
                        pc = 3620;
                    } else {
                        pc = 750;
                    }
                }
            }
            3615 => {
                insert[3] = out_crd[(jn - 1) as usize];
                if out_crd[jn as usize] != endcd {
                    pc = 750;
                } else {
                    pc = 3620;
                }
            }
            3620 => {
                calls.write(altfil, &insert, 1);
                calls.write(altfil, &card, 1);
                newalt = 1;
                pc = 30;
            }
            3655 => {
                delete[0] = out_crd[3];
                delete[1] = out_crd[4];
                delete[2] = 1;
                delete[3] = 0;
                delete[4] = 0;
                if out_crd[5] == ALLON && out_crd[6] == ILEFT && out_crd[7] == intgr {
                    pc = 3660;
                } else {
                    jn = 7;
                    jnx = 7;
                    if out_crd[5] == intgr {
                        pc = 3665;
                    } else if out_crd[5] == endcd {
                        pc = 3670;
                    } else {
                        jnx = 6;
                        pc = 3675;
                    }
                }
            }
            3660 => {
                if out_crd[8] <= 0 {
                    pc = 750;
                } else {
                    delete[2] = out_crd[8];
                    jn = 11;
                    jnx = 11;
                    if out_crd[9] == intgr {
                        pc = 3665;
                    } else if out_crd[9] == endcd {
                        pc = 3670;
                    } else if out_crd[9] > 0 {
                        pc = 3675;
                    } else {
                        pc = 750;
                    }
                }
            }
            3665 => {
                delete[3] = out_crd[(jn - 1) as usize];
                jn += 1;
                jnx = jn + 1;
                if out_crd[(jn - 1) as usize] == endcd {
                    pc = 3670;
                } else if out_crd[(jn - 1) as usize] > 0 {
                    pc = 3675;
                } else {
                    pc = 750;
                }
            }
            3670 => {
                calls.write(altfil, &delete, 1);
                calls.write(altfil, &card, 1);
                newalt = 1;
                pc = 30;
            }
            3675 => {
                jn = jnx;
                delete[4] = 1;
                delete[5] = out_crd[(jn - 1) as usize];
                delete[6] = out_crd[jn as usize];
                delete[7] = 1;
                delete[8] = 0;
                jn += 2;
                jnx = jn + 3;
                if out_crd[(jn - 1) as usize] == ALLON
                    && out_crd[jn as usize] == ILEFT
                    && out_crd[(jn + 1) as usize] == intgr
                {
                    pc = 3680;
                } else {
                    jnx = jn + 1;
                    if out_crd[(jn - 1) as usize] == intgr {
                        pc = 3685;
                    } else if out_crd[(jn - 1) as usize] == endcd {
                        pc = 3690;
                    } else {
                        pc = 750;
                    }
                }
            }
            3680 => {
                jn = jnx;
                if out_crd[(jn - 1) as usize] <= 0 {
                    pc = 750;
                } else {
                    delete[7] = out_crd[(jn - 1) as usize];
                    jn += 1;
                    jnx = jn + 1;
                    if out_crd[(jn - 1) as usize] == intgr {
                        pc = 3685;
                    } else if out_crd[(jn - 1) as usize] == endcd {
                        pc = 3690;
                    } else {
                        pc = 750;
                    }
                }
            }
            3685 => {
                delete[8] = out_crd[(jnx - 1) as usize];
                if out_crd[jnx as usize] != endcd {
                    pc = 750;
                } else {
                    pc = 3690;
                }
            }
            3690 => {
                calls.write(altfil, &delete, 1);
                calls.write(altfil, &card, 1);
                newalt = 1;
                pc = 30;
            }
            370 => {
                if out_crd[1] == cend[0] && out_crd[2] == cend[1] {
                    pc = 910;
                } else if out_crd[1] == bgnl[0] && out_crd[2] == bgnl[1] {
                    pc = 340;
                } else if out_crd[1] == ectt[45] && out_crd[2] == ectt[46] {
                    pc = 3605;
                } else if out_crd[1] == ectt[48] && out_crd[2] == ectt[49] {
                    pc = 3655;
                } else if out_crd[1] != endal[0] || out_crd[2] != endal[1] {
                    pc = 380;
                } else if ectt[26] < 0 {
                    pc = 720;
                } else {
                    ectt[26] = orf(ectt[26], mask5);
                    calls.eof(altfil);
                    calls.close(altfil, 2);
                    altopn = -1;
                    notalt = 0;
                    pc = 20;
                }
            }
            380 => {
                if ectt[26] < 0 {
                    pc = 30;
                } else {
                    calls.write(altfil, &card, 1);
                    pc = 30;
                }
            }
            390 => {
                soluf = 1;
                if out_crd[0] == 1 {
                    pc = 395;
                } else {
                    for jj in 0..6 {
                        solnmx[jj] = BLANK;
                    }
                    jk = 2 * out_crd[0] + 3;
                    solnmx[0] = out_crd[3];
                    solnmx[1] = out_crd[4];
                    if out_crd[0] == 2 || out_crd[6] == BLANK {
                        pc = 392;
                    } else {
                        solnmx[2] = out_crd[5];
                        solnmx[3] = out_crd[6];
                        if out_crd[0] == 3 || out_crd[8] == BLANK {
                            pc = 392;
                        } else {
                            solnmx[4] = out_crd[7];
                            solnmx[5] = out_crd[8];
                            pc = 392;
                        }
                    }
                }
            }
            392 => {
                let mut found = false;
                for jj in 1..=nsolnm {
                    let mut same = true;
                    for k in 0..6 {
                        if solnmx[k] != solnms[((jj - 1) * 7 + k) as usize] {
                            same = false;
                            break;
                        }
                    }
                    if same {
                        solu[0] = solnms[((jj - 1) * 7 + 6) as usize];
                        found = true;
                        break;
                    }
                }
                if found {
                    pc = 396;
                } else {
                    pc = 394;
                }
            }
            394 => {
                iufile[0] = out_crd[3];
                iufile[1] = out_crd[4];
                solu[0] = 0;
                pc = 396;
            }
            395 => {
                imhere = 395;
                if out_crd[3] != -1 {
                    pc = 750;
                } else {
                    jk = 7;
                    solu[0] = out_crd[4];
                    if out_crd[5] == 1 {
                        jk += 3;
                    }
                    if out_crd[5] == 2 {
                        jk += 5;
                    }
                    pc = 396;
                }
            }
            396 => {
                rfflag = solu[0];
                if out_crd[(jk - 2) as usize] == endcd {
                    pc = 399;
                } else {
                    imhere = 397;
                    jj = 1;
                    pc = 397;
                }
            }
            397 => {
                jj += 1;
                if jj > 12 {
                    pc = 750;
                } else if out_crd[(jk - 2) as usize] != -1 {
                    pc = 750;
                } else {
                    nsubst = jj;
                    solu[(jj - 1) as usize] = out_crd[(jk - 1) as usize];
                    if out_crd[jk as usize] == endcd {
                        pc = 399;
                    } else {
                        jk += 2;
                        pc = 397;
                    }
                }
            }
            399 => {
                pc = 20;
            }
            400 => {
                jj = 0;
                let msg = text_words(
                    "     (SEE NASTRAN SOURCE PROGRAM COMPILATION FOR LISTING OF DMAP SEQUENCE)",
                );
                calls.write(outtap, &msg, 0);
                for jk in 1..=nwpc {
                    jj += 1;
                    dmapbf[(jj - 1) as usize] = card[(jk - 1) as usize];
                }
                pc = 430;
            }
            430 => {
                match calls.xread() {
                    Some(c) => {
                        card = c;
                        for jk in 1..=nwpc {
                            jj += 1;
                            dmapbf[(jj - 1) as usize] = card[(jk - 1) as usize];
                        }
                        if jj > dmapbs {
                            pc = 1290;
                        } else {
                            out_crd = calls.xrcard(&card);
                            if sys.xnogo != 0 {
                                calls.write(outtap, &card, 0);
                                if nogo == 0 {
                                    nogo = 1;
                                }
                                sys.xnogo = 0;
                                pc = 430;
                            } else if out_crd[1] == cend[0] && out_crd[2] == cend[1] {
                                pc = 940;
                            } else if out_crd[1] != dmend {
                                pc = 430;
                            } else {
                                calls.write(outtap, &card, 0);
                                drecsz = jj;
                                pc = 20;
                            }
                        }
                    }
                    None => {
                        pc = 1232;
                    }
                }
            }
            460 => {
                let mut msg = text_words("                         ");
                msg.push(w(b',', b' ', b' ', b' '));
                msg.push(ectt[(i - 1) as usize]);
                msg.push(ectt[i as usize]);
                let tail = text_words(" CARD IS NO LONGER AVAILABLE");
                msg.extend_from_slice(&tail);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            480 => {
                i = 2;
                pc = 490;
            }
            490 => {
                i += 2;
                if out_crd[(i - 1) as usize] == 0 {
                    pc = 505;
                } else if out_crd[(i - 1) as usize] != intgr {
                    pc = 520;
                } else {
                    jj = out_crd[i as usize];
                    if jj > 31 {
                        pc = 500;
                    } else {
                        switch[0] = orf(lshift(1, jj - 1), switch[0]);
                        if jj == 25 {
                            switch[0] = orf(lshift(1, 13), switch[0]);
                        }
                        pc = 503;
                    }
                }
            }
            500 => {
                if jj == 42 && mach > 5 {
                    let mut msg = text_words("                         ");
                    msg.push(w(b',', b' ', b' ', b' '));
                    let t = text_words(
                        " DIAG 42 IS UNSUPPORTED IN ALL UNIX MACHINES, INCLUDING ",
                    );
                    msg.extend_from_slice(&t);
                    msg.push(mchnam);
                    let tail = text_words(" ***");
                    msg.extend_from_slice(&tail);
                    calls.write(outtap, &msg, 0);
                }
                jj -= 31;
                switch[1] = orf(lshift(1, jj - 1), switch[1]);
                pc = 503;
            }
            503 => {
                pc = 490;
            }
            505 => {
                irtn1 = 510;
                pc = 30;
            }
            510 => {
                if out_crd[1] == cend[0] && out_crd[2] == cend[1] {
                    pc = 570;
                } else {
                    i = -1;
                    pc = 490;
                }
            }
            520 => {
                imhere = 520;
                if out_crd[(i - 1) as usize] != endcd {
                    pc = 750;
                } else {
                    pc = 527;
                }
            }
            527 => {
                l15 = calls.sswtch(15);
                l8 = calls.sswtch(8);
                l13 = calls.sswtch(13);
                pc = 20;
            }
            530 => {
                imhere = 530;
                if out_crd[0] < 3 {
                    pc = 750;
                } else {
                    pc = 531;
                }
            }
            531 => {
                let mut bad = false;
                let mut ii = 0;
                while ii < lectt {
                    if ectt[ii + 2] < 0 && ectt[ii] != ectt[33] {
                        bad = true;
                        break;
                    }
                    ii += 3;
                }
                if bad {
                    pc = 1060;
                } else {
                    if logfl <= 0 {
                        calls.logfil(&card);
                    }
                    for jj in 1..=4 {
                        tapid[(jj - 1) as usize] = out_crd[(jj + 2) as usize];
                    }
                    let imnth = lshift(idate[0], 14);
                    let iday = lshift(idate[1], 8);
                    let iyear = idate[2];
                    tapid[4] = orf(imnth, orf(iday, iyear));
                    tapid[5] = 1;
                    ngino = ptape;
                    if !calls.open(ptape, 1) {
                        pc = 1320;
                    } else {
                        calls.write(ptape, &tapid, 0);
                        calls.write(ptape, &[timew], 1);
                        calls.eof(ptape);
                        calls.close(ptape, 2);
                        pc = 20;
                    }
                }
            }
            555 => {
                intra = 0;
                for jj in 4..=9 {
                    if out_crd[(jj - 1) as usize] == plot {
                        intra = orf(intra, 1);
                    }
                    if out_crd[(jj - 1) as usize] == prnt {
                        intra = orf(intra, 2);
                    }
                    if out_crd[(jj - 1) as usize] == both {
                        intra = orf(intra, 3);
                    }
                }
                if intra == 0 {
                    pc = 700;
                } else {
                    intra = -intra;
                    jj = 1;
                    if mach == 3 {
                        calls.facil(inp9, &mut jj);
                    }
                    if jj == 2 {
                        pc = 1250;
                    } else {
                        pc = 20;
                    }
                }
            }
            560 => {
                let mut msg = text_words("                         ");
                msg.push(w(b',', b' ', b' ', b' '));
                msg.push(ectt[i as usize]);
                msg.push(ectt[(i + 1) as usize]);
                let tail = text_words(" CARD IS NO LONGER AVAILABLE");
                msg.extend_from_slice(&tail);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            565 => {
                imhere = 565;
                if out_crd[4] != 1 && out_crd[4] != 2 {
                    pc = 750;
                } else {
                    prec = out_crd[4];
                    pc = 20;
                }
            }
            570 => {
                if apprch != 0 {
                    pc = 572;
                } else {
                    apprch = 2;
                    apprec = 2;
                    let msg = text_words(
                        "0*** APP  DECLARATION CARD MISSING.  DISPLACEMENT IS SELECTED BY DEFAULT",
                    );
                    calls.write(outtap, &msg, 0);
                    pc = 572;
                }
            }
            572 => {
                if time > 0 {
                    pc = 575;
                } else {
                    time = 300;
                    let msg = text_words(
                        "0*** TIME  CARD MISSING. MAXIMUM EXECUTION TIME IS SET TO 5 MINUTES BY DEFAULT",
                    );
                    calls.write(outtap, &msg, 0);
                    pc = 575;
                }
            }
            575 => {
                jj = calls.sswtch(48);
                if jj != 1 {
                    pc = 576;
                } else {
                    calls.nsinfo(4);
                    pc = 580;
                }
            }
            576 => {
                jj = idate[2];
                jj %= 100;
                iz = calls.int2a8(jj);
                if iz[0] == sys.sy42[2] {
                    let mut msg = text_words("  ");
                    msg.push(uim);
                    let t = text_words(
                        ", TURN DIAG 48 ON FOR NASTRAN RELEASE NEWS, DIAG DEFINITION, NEW DMAP",
                    );
                    msg.extend_from_slice(&t);
                    let t2 = text_words("         MODULES AND NEW BULKDATA CARDS INFORMATION");
                    msg.extend_from_slice(&t2);
                    calls.write(outtap, &msg, 0);
                }
                pc = 580;
            }
            580 => {
                if lu != 0 {
                    calls.close(lu, 0);
                }
                lu = 0;
                let mut missing = false;
                let mut ii = 0;
                while ii < lectt {
                    test = andf(ectt[ii + 2], mask);
                    if test > 0 {
                        if ectt[ii + 2] == 0 || ectt[ii + 2] > 0 {
                            missing = true;
                            i = ii as i32;
                            break;
                        }
                    }
                    ii += 3;
                }
                if missing {
                    pc = 1090;
                } else {
                    if rstrt != icold {
                        apprch = -apprch;
                    }
                    if soluf == 1 && drecsz != 0 {
                        pc = 1120;
                    } else if soluf == 0 && drecsz == 0 {
                        pc = 1150;
                    } else {
                        pc = 600;
                    }
                }
            }
            600 => {
                if nogo > 1 {
                    pc = 1380;
                } else if apprec == appdmp {
                    pc = 610;
                } else {
                    if apprec == apphea {
                        solu[0] += 23;
                    }
                    if apprec == appaer {
                        solu[0] += 30;
                    }
                    pc = 612;
                }
            }
            610 => {
                ngino = ptape;
                imhere = 610;
                if !calls.open(ptape, 3) {
                    pc = 1320;
                } else {
                    calls.write(ptape, &nxcsaw, 1);
                    solrec[3] = oldalt;
                    let solrec_out = [apprec, rstrt, solrec[2], solrec[3], solu[0], solrec[5]];
                    calls.write(ptape, &solrec_out, 1);
                    calls.eof(ptape);
                    calls.close(ptape, 3);
                    if apprec != appdmp {
                        pc = 640;
                    } else {
                        pc = 612;
                    }
                }
            }
            612 => {
                ngino = nscr;
                imhere = 612;
                if !calls.open(nscr, 1) {
                    pc = 1320;
                } else if apprec == appdmp {
                    pc = 620;
                } else {
                    isize = calls.korsz() - sys.ibufsz;
                    if altopn == 0 {
                        pc = 614;
                    } else if err_alt == 0 {
                        pc = 613;
                    } else {
                        newalt = 0;
                        pc = 613;
                    }
                }
            }
            613 => {
                if newalt == 0 {
                    pc = 614;
                } else {
                    isize -= sys.ibufsz;
                    ngino = altfil;
                    if !calls.open(altfil, 3) {
                        pc = 1320;
                    } else {
                        pc = 614;
                    }
                }
            }
            614 => {
                calls.xrgdfm(
                    &solu, &osolu, apprec, &iufile, &dmapbf, isize, nscr, &mut nogo,
                );
                if sys.xnogo == 0 {
                    pc = 615;
                } else {
                    if nogo == 0 {
                        nogo = 1;
                    }
                    sys.xnogo = 0;
                    pc = 615;
                }
            }
            615 => {
                if nogo > 1 {
                    pc = 1380;
                } else {
                    calls.close(nscr, 1);
                    solrec[2] = 0;
                    if altopn == 0 {
                        pc = 610;
                    } else if err_alt == 1 {
                        pc = 610;
                    } else {
                        solrec[2] = 1;
                        ngino = ptape;
                        if !calls.open(ptape, 3) {
                            pc = 1320;
                        } else {
                            ngino = altfil;
                            if !calls.open(altfil, 0) {
                                pc = 1320;
                            } else {
                                calls.dmpalt(isize, &dmapbf, ptape);
                                calls.eof(ptape);
                                calls.close(ptape, 2);
                                calls.close(altfil, 1);
                                if alnogo == 0 {
                                    pc = 610;
                                } else {
                                    if nogo < 2 {
                                        nogo = 2;
                                    }
                                    pc = 610;
                                }
                            }
                        }
                    }
                }
            }
            620 => {
                calls.write(nscr, &dmapbf, 1);
                pc = 630;
            }
            630 => {
                calls.close(nscr, 1);
                pc = 640;
            }
            640 => {
                if icpflg == 0 {
                    pc = 660;
                } else {
                    let mut msg = text_words("RESTART  ");
                    for ii in 0..4 {
                        msg.push(tapid[ii]);
                    }
                    msg.push(w(b',', b' ', b' ', b' '));
                    for ii in 0..2 {
                        msg.push(tapid[ii + 2]);
                    }
                    msg.push(w(b',', b' ', b' ', b' '));
                    msg.push(w(b',', b' ', b' ', b' '));
                    msg.push(w(b',', b' ', b' ', b' '));
                    msg.push(w(b',', b' ', b' ', b' '));
                    calls.write(irdict, &msg, 0);
                    diag09 = calls.sswtch(9);
                    if diag09 == 1 {
                        pc = 660;
                    } else {
                        calls.page();
                        let mut m2 = text_words(
                            "0ECHO OF FIRST CARD IN CHECKPOINT DICTIONARY TO BE PUNCHED OUT FOR THIS PROBLEM",
                        );
                        m2.push(w(b'0', b' ', b' ', b' '));
                        m2.push(w(b'R', b'E', b'S', b'T'));
                        m2.push(w(b'A', b'R', b'T', b' '));
                        m2.push(w(b' ', b' ', b' ', b' '));
                        for ii in 0..4 {
                            m2.push(tapid[ii]);
                        }
                        calls.write(outtap, &m2, 0);
                        pc = 660;
                    }
                }
            }
            660 => {
                sys.xnogo = nogo;
                store_state!();
                return;
            }
            670 => {
                nlines += 2;
                if nlines >= nlpp {
                    calls.page();
                }
                if nogo < 1 {
                    nogo = 1;
                }
                ignore = 1;
                pc = irtn2;
            }
            690 => {
                irtn2 = 700;
                msgnum = 505;
                pc = 670;
            }
            700 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", CONTROL CARD ");
                msg.extend_from_slice(&t);
                msg.push(out_crd[1]);
                msg.push(out_crd[2]);
                let t2 = text_words(" IS ILLEGAL");
                msg.extend_from_slice(&t2);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            720 => {
                irtn2 = 730;
                msgnum = 506;
                pc = 670;
            }
            730 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", CONTROL CARD ");
                msg.extend_from_slice(&t);
                msg.push(out_crd[1]);
                msg.push(out_crd[2]);
                let t2 = text_words(" DUPLICATED");
                msg.extend_from_slice(&t2);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            750 => {
                err_alt = 1;
                pc = 760;
            }
            760 => {
                irtn2 = 770;
                msgnum = 507;
                pc = 670;
            }
            770 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(
                    ", ILLEGAL SPECIFICATION OR FORMAT ON PRECEDING CARD.",
                );
                msg.extend_from_slice(&t);
                let t2 = text_words("     IMHERE =");
                msg.extend_from_slice(&t2);
                msg.push(imhere);
                calls.write(outtap, &msg, 0);
                if out_crd[1] == ectt[33] && out_crd[2] == ectt[34] {
                    pc = 531;
                } else {
                    pc = 20;
                }
            }
            790 => {
                irtn2 = 800;
                msgnum = 508;
                pc = 670;
            }
            800 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(
                    ", PROBLEM TAPE MUST BE ON PHYSICAL TAPE FOR CHECK POINTING",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                ignore = 0;
                icpflg = 0;
                pc = 20;
            }
            820 => {
                irtn2 = 830;
                msgnum = 509;
                pc = 670;
            }
            830 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", WRONG OLD TAPE MOUNTED.");
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                pc = 1410;
            }
            850 => {
                irtn2 = 860;
                msgnum = 512;
                pc = 670;
            }
            860 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(
                    ", OLD PROBLEM TAPE IS MISSING AND IS NEEDED FOR RESTART",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                nogo = 3;
                pc = 20;
            }
            910 => {
                irtn2 = 920;
                msgnum = 514;
                pc = 670;
            }
            920 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", ENDALTER CARD IS MISSING");
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                if nogo < 2 {
                    nogo = 2;
                }
                pc = 570;
            }
            940 => {
                irtn2 = 950;
                msgnum = 515;
                pc = 670;
            }
            950 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", END INSTRUCTION MISSING IN DMAP SEQUENCE");
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                if nogo < 2 {
                    nogo = 2;
                }
                pc = 570;
            }
            1060 => {
                irtn2 = 1070;
                msgnum = 519;
                pc = 670;
            }
            1070 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", ID CARD MUST PRECEDE ALL OTHER CONTROL CARDS");
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                nogo = 3;
                pc = 20;
            }
            1090 => {
                irtn2 = 1100;
                msgnum = 520;
                pc = 670;
            }
            1100 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", CONTROL CARD ");
                msg.extend_from_slice(&t);
                msg.push(ectt[i as usize]);
                msg.push(ectt[(i + 1) as usize]);
                let t2 = text_words(" IS MISSING");
                msg.extend_from_slice(&t2);
                calls.write(outtap, &msg, 0);
                ectt[(i + 2) as usize] = orf(ectt[(i + 2) as usize], mask5);
                if ectt[i as usize] != ectt[3] {
                    pc = 570;
                } else {
                    if nogo < 2 {
                        nogo = 2;
                    }
                    pc = 570;
                }
            }
            1120 => {
                irtn2 = 1130;
                msgnum = 521;
                pc = 670;
            }
            1130 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(
                    ", SPECIFY A SOLUTION OR A DMAP SEQUENCE BUT NOT BOTH",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                if nogo < 2 {
                    nogo = 2;
                }
                pc = 1380;
            }
            1150 => {
                irtn2 = 1160;
                msgnum = 522;
                pc = 670;
            }
            1160 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(
                    ", NEITHER A SOL CARD NOR A DMAP SEQUENCE WAS INCLUDED",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                if nogo < 2 {
                    nogo = 2;
                }
                pc = 1380;
            }
            1180 => {
                irtn2 = 1190;
                notalt = 0;
                msgnum = 523;
                pc = 670;
            }
            1190 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", ENDALTER CARD OUT OF ORDER");
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            1210 => {
                irtn2 = 1220;
                msgnum = 526;
                pc = 670;
            }
            1220 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(
                    ", CHECKPOINT DICTIONARY OUT OF SEQUENCE - REMAINING RESTART CARDS IGNORED",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            1232 => {
                irtn2 = 1234;
                msgnum = 529;
                pc = 670;
            }
            1234 => {
                let mut msg = text_words("                       ");
                msg.push(ufm);
                msg.push(msgnum);
                let t = text_words(", MISSING CEND CARD.");
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                nogo = 3;
                pc = 1380;
            }
            1240 => {
                nlines += 2;
                if nlines >= nlpp {
                    calls.page();
                }
                if nogo < 2 {
                    nogo = 2;
                }
                ignore = 1;
                pc = irtn3;
            }
            1250 => {
                irtn3 = 1255;
                msgnum = 530;
                pc = 1240;
            }
            1255 => {
                let mut msg = text_words("                         ");
                msg.push(sfm);
                msg.push(msgnum);
                let t = text_words(
                    ", INP9 FILE WAS NOT ASSIGNED FOR NASTRAN INTERACTIVE POST-PROCESSOR",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            1260 => {
                irtn3 = 1270;
                msgnum = 510;
                pc = 1240;
            }
            1270 => {
                let mut msg = text_words("                         ");
                msg.push(sfm);
                msg.push(msgnum);
                let t = text_words(
                    ", CHECKPOINT DICTIONARY EXCEEDS CORE SIZE - REMAINING RESTART CARDS IGNORED",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                pc = 20;
            }
            1290 => {
                irtn3 = 1300;
                msgnum = 511;
                pc = 1240;
            }
            1300 => {
                let mut msg = text_words("                         ");
                msg.push(sfm);
                msg.push(msgnum);
                let t = text_words(
                    ", DMAP SEQUENCE EXCEEDS CORE SIZE - REMAINING DMAP INSTRUCTIONS IGNORED",
                );
                msg.extend_from_slice(&t);
                calls.write(outtap, &msg, 0);
                if nogo < 2 {
                    nogo = 2;
                }
                pc = 20;
            }
            1320 => {
                irtn3 = 1330;
                msgnum = 524;
                pc = 1240;
            }
            1330 => {
                let mut msg = text_words("                         ");
                msg.push(sfm);
                msg.push(msgnum);
                let t = text_words(", ALTERNATE RETURN TAKEN WHEN OPENING FILE ");
                msg.extend_from_slice(&t);
                msg.push(ngino);
                let t2 = text_words("   -");
                msg.extend_from_slice(&t2);
                msg.push(imhere);
                calls.write(outtap, &msg, 0);
                nogo = 3;
                pc = 1410;
            }
            1350 => {
                irtn3 = 1360;
                msgnum = 525;
                pc = 1240;
            }
            1360 => {
                let mut msg = text_words("                         ");
                msg.push(sfm);
                msg.push(msgnum);
                let t = text_words(", ILLEGAL FORMAT ENCOUNTERED WHILE READING FILE ");
                msg.extend_from_slice(&t);
                msg.push(ngino);
                calls.write(outtap, &msg, 0);
                nogo = 3;
                pc = 1410;
            }
            1380 => {
                pc = match nogo {
                    1 => 600,
                    2 => 1400,
                    _ => 1390,
                };
            }
            1390 => {
                icpflg = 0;
                calls.mesage(-61, 0, &[]);
                pc = 1400;
            }
            1400 => {
                ngino = ptape;
                calls.close(ptape, 1);
                if !calls.open(ptape, 0) {
                    pc = 1320;
                } else {
                    calls.skpfil(ptape, 1);
                    calls.close(ptape, 2);
                    if !calls.open(ptape, 3) {
                        pc = 1320;
                    } else {
                        calls.write(ptape, &nxcsaw, 1);
                        solu[0] = 0;
                        solu[1] = 0;
                        apprch = appdmp;
                        if rstrt != icold {
                            apprch = -apprch;
                        }
                        let solrec_out = [apprec, rstrt, solrec[2], solrec[3], solu[0], solrec[5]];
                        calls.write(ptape, &solrec_out, 1);
                        calls.eof(ptape);
                        calls.close(ptape, 3);
                        pc = 640;
                    }
                }
            }
            1410 => {
                icpflg = 0;
                pc = 1420;
            }
            1420 => {
                calls.mesage(-37, 0, &nxcsaw);
                store_state!();
                return;
            }
            _ => {
                pc = 20;
            }
        }
    }
}

/// Encode a string into BCD words, four characters per word, blank padded.
///
/// This is the inverse of [`word_to_chars`] for whole strings. It is used by
/// the message and echo paths, which build their text from string literals.
pub fn text_words(s: &str) -> Vec<i32> {
    let bytes = s.as_bytes();
    let n = bytes.len().div_ceil(4);
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let mut c = [b' '; 4];
        for (j, slot) in c.iter_mut().enumerate() {
            if k * 4 + j < bytes.len() {
                *slot = bytes[k * 4 + j];
            }
        }
        out.push(w(c[0], c[1], c[2], c[3]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a 20-word card from an 80-column string, blank padded.
    fn card_words(s: &str) -> [i32; 20] {
        let mut bytes = [b' '; 80];
        for (i, b) in s.bytes().enumerate().take(80) {
            bytes[i] = b;
        }
        let mut out = [0i32; 20];
        for k in 0..20 {
            out[k] = w(bytes[4 * k], bytes[4 * k + 1], bytes[4 * k + 2], bytes[4 * k + 3]);
        }
        out
    }

    /// Build a 200-word `OUTCRD` from sparse `(index, value)` pairs.
    fn mk_out(pairs: &[(usize, i32)]) -> [i32; 200] {
        let mut out = [0i32; 200];
        for &(i, v) in pairs {
            out[i] = v;
        }
        out
    }

    /// The fixed seven-card executive deck used by the Fortran driver.
    const DECK: [&str; 7] = [
        "ID    TEST,ABC,1,1",
        "APP   DISP",
        "TIME  1",
        "DIAG  8,9",
        "PREC  1",
        "SOL   101",
        "CEND",
    ];

    /// The `OUTCRD` arrays the real `XRCARD` produces for `DECK`.
    fn out_for(card: &[i32; 20]) -> [i32; 200] {
        match card[0] {
            // ID    TEST,ABC,1,1
            538985545 => mk_out(&[
                (0, 3),
                (1, 538985545),
                (2, 538976288),
                (3, 1414743380),
                (4, 538976288),
                (5, 541278785),
                (6, 538976288),
                (7, -1),
                (8, 1),
                (9, -1),
                (10, 1),
                (11, 2147483647),
            ]),
            // APP   DISP
            542134337 => mk_out(&[
                (0, 2),
                (1, 542134337),
                (2, 538976288),
                (3, 1347635524),
                (4, 538976288),
                (5, 2147483647),
            ]),
            // TIME  1
            1162692948 => mk_out(&[
                (0, 1),
                (1, 1162692948),
                (2, 538976288),
                (3, -1),
                (4, 1),
                (5, 2147483647),
            ]),
            // DIAG  8,9
            1195460932 => mk_out(&[
                (0, 1),
                (1, 1195460932),
                (2, 538976288),
                (3, -1),
                (4, 8),
                (5, -1),
                (6, 9),
                (7, 2147483647),
            ]),
            // PREC  1
            1128616528 => mk_out(&[
                (0, 1),
                (1, 1128616528),
                (2, 538976288),
                (3, -1),
                (4, 1),
                (5, 2147483647),
            ]),
            // SOL   101
            541871955 => mk_out(&[
                (0, 1),
                (1, 541871955),
                (2, 538976288),
                (3, -1),
                (4, 101),
                (5, 2147483647),
            ]),
            // CEND
            1145980227 => mk_out(&[
                (0, 1),
                (1, 1145980227),
                (2, 538976288),
                (3, 2147483647),
            ]),
            _ => [0i32; 200],
        }
    }

    /// In-memory stand-in for the executive routines `XCSA` calls.
    struct TestCalls {
        deck: Vec<[i32; 20]>,
        pos: usize,
        writes: Vec<(i32, Vec<i32>)>,
        mesages: Vec<(i32, i32)>,
        pages: i32,
        opens: Vec<(i32, i32)>,
        closes: Vec<(i32, i32)>,
        eofs: Vec<i32>,
        skpfils: Vec<(i32, i32)>,
        fwdrrecs: Vec<(i32, i32)>,
        reads: Vec<(i32, i32, i32)>,
        xrgdfm_calls: i32,
        dmpalt_calls: i32,
        nsinfo_calls: Vec<i32>,
        logfil_calls: i32,
        int2a8_calls: Vec<i32>,
    }

    impl TestCalls {
        fn new() -> Self {
            Self {
                deck: DECK.iter().map(|s| card_words(s)).collect(),
                pos: 0,
                writes: Vec::new(),
                mesages: Vec::new(),
                pages: 0,
                opens: Vec::new(),
                closes: Vec::new(),
                eofs: Vec::new(),
                skpfils: Vec::new(),
                fwdrrecs: Vec::new(),
                reads: Vec::new(),
                xrgdfm_calls: 0,
                dmpalt_calls: 0,
                nsinfo_calls: Vec::new(),
                logfil_calls: 0,
                int2a8_calls: Vec::new(),
            }
        }
    }

    impl XcsaCalls for TestCalls {
        fn xread(&mut self) -> Option<[i32; 20]> {
            if self.pos >= self.deck.len() {
                None
            } else {
                let c = self.deck[self.pos];
                self.pos += 1;
                Some(c)
            }
        }

        fn xrcard(&mut self, card: &[i32; 20]) -> [i32; 200] {
            out_for(card)
        }

        fn open(&mut self, unit: i32, mode: i32) -> bool {
            self.opens.push((unit, mode));
            true
        }

        fn close(&mut self, unit: i32, mode: i32) {
            self.closes.push((unit, mode));
        }

        fn write(&mut self, unit: i32, data: &[i32], _mode: i32) {
            self.writes.push((unit, data.to_vec()));
        }

        fn read(&mut self, unit: i32, n: i32, mode: i32) -> Option<Vec<i32>> {
            self.reads.push((unit, n, mode));
            Some(vec![0i32; n.max(0) as usize])
        }

        fn eof(&mut self, unit: i32) {
            self.eofs.push(unit);
        }

        fn skpfil(&mut self, unit: i32, n: i32) {
            self.skpfils.push((unit, n));
        }

        fn fwdrrec(&mut self, unit: i32, n: i32) -> bool {
            self.fwdrrecs.push((unit, n));
            true
        }

        fn page(&mut self) {
            self.pages += 1;
        }

        fn waltim(&mut self) -> i32 {
            12345
        }

        fn korsz(&mut self) -> i32 {
            20000
        }

        fn tapbit(&mut self, _i: i32) -> bool {
            true
        }

        fn sswtch(&mut self, _nbit: i32) -> i32 {
            0
        }

        fn mesage(&mut self, code: i32, val: i32, _name: &[i32]) {
            self.mesages.push((code, val));
        }

        fn xrgdfm(
            &mut self,
            _solu: &[i32],
            _osolu: &[i32],
            _apprec: i32,
            _iufile: &[i32],
            _dmapbf: &[i32],
            _isize: i32,
            _nscr: i32,
            _nogo: &mut i32,
        ) {
            self.xrgdfm_calls += 1;
        }

        fn dmpalt(&mut self, _isize: i32, _dmapbf: &[i32], _ptap: i32) {
            self.dmpalt_calls += 1;
        }

        fn nsinfo(&mut self, n: i32) {
            self.nsinfo_calls.push(n);
        }

        fn facil(&mut self, _unit: i32, jj: &mut i32) {
            *jj = 1;
        }

        fn logfil(&mut self, _card: &[i32; 20]) {
            self.logfil_calls += 1;
        }

        fn int2a8(&mut self, x: i32) -> [i32; 2] {
            self.int2a8_calls.push(x);
            int2a8(x)
        }
    }

    /// Render the recorded calls in the same fixed format as the Fortran
    /// driver's golden output.
    fn render(calls: &TestCalls) -> String {
        let mut s = String::new();
        s.push_str(&format!("NREC {:3}\n", calls.writes.len()));
        for (i, (unit, data)) in calls.writes.iter().enumerate() {
            s.push_str(&format!("REC {:3} {:12} {:3}", i + 1, unit, data.len()));
            for v in data {
                s.push_str(&format!(" {:12}", v));
            }
            s.push('\n');
        }
        s.push_str(&format!("NECH {:3}\n", 0));
        s.push_str(&format!("NMSG {:3}\n", calls.mesages.len()));
        for (i, (code, val)) in calls.mesages.iter().enumerate() {
            s.push_str(&format!("MSG {:3} {:6} {:12}\n", i + 1, code, val));
        }
        s
    }

    fn driver_system() -> System {
        let mut sys = System::default();
        sys.ibufsz = 0;
        sys.outtap = 6;
        sys.xnogo = 0;
        sys.intape = 0;
        sys.logfl = 0;
        sys.nlpp = 60;
        sys.nlines = 0;
        sys.idate = [1, 1, 80];
        sys.iecho = 0;
        sys.apprch = 0;
        sys.rfflag = 0;
        sys.lu = 0;
        sys.nbpc = 8;
        sys.nbpw = 32;
        sys.ncpw = 4;
        sys.prec = 0;
        sys.isubs = 0;
        sys.switch = [0, 0, 0];
        sys.icpflg = 0;
        sys.intra = 0;
        sys.ldic = 0;
        sys
    }

    fn driver_state() -> XcsaState {
        let mut st = XcsaState::default();
        st.noecho = 1;
        st.altfil = 301;
        st.mach = 1;
        st
    }

    #[test]
    fn matches_golden() {
        let mut sys = driver_system();
        let mut st = driver_state();
        let mut calls = TestCalls::new();
        xcsa(&mut sys, &mut st, &mut calls);

        let got = render(&calls);
        let golden = include_str!("../../../../parity/golden/xcsa.txt");
        assert_eq!(
            got, golden,
            "\n--- got ---\n{}\n--- golden ---\n{}",
            got, golden
        );
    }
}
