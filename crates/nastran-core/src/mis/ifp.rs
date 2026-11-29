//! Port of `mis/ifp.f` — the bulk data card reader, checker and sorter.
//!
//! `IFP` is the front end of the bulk data deck: it opens `NPTP`, skips to the
//! `BULKDATA` card, reads one physical card at a time, identifies the card
//! name against the `/IFPX1/` table, checks the approach, routes the card to
//! its GINO output file, accumulates continuation cards, checks the word count
//! and the field formats, and finally writes the trailers, the `PARAM` cards
//! and the multi-entry sort pass.
//!
//! The Fortran is 895 lines of `GO TO`. The port keeps the original label
//! numbers as the arms of a small state machine so the control flow can be
//! checked against the oracle line by line. Every label the Fortran can reach
//! is present.
//!
//! State ownership follows the same rule as the other ports: nothing is a
//! global.
//!
//! * `/IFPDTA/` is [`IfpState`] — it is shared with `IFS1P`..`IFS5P`, so the
//!   secondary routines are callbacks that receive it.
//! * `/IFPX0/`..`/IFPX7/` are [`IfpTables`].
//! * `/BLANK/` (`ENDARA`) and the `/SYSTEM/` fields `IFP` touches live in
//!   [`IfpState`] as well.
//! * `/ZZZZZZ/` is the `&mut [i32]` core buffer passed to [`ifp`].
//!
//! The routines that touch the outside world — `CIFSDD`, `CONMSG`, `PAGE1`,
//! `PAGE2`, `SSWTCH`, `READ`, `RCARD`, `RCARD2`, `WRITE`, `OPEN`, `CLOSE`,
//! `BCKREC`, `IFPMDC`, `IFS1P`..`IFS5P`, `IFPPAR`, `WRTTRL`, `RDTRL`, `GOPEN`,
//! `SORT`, `MESAGE`, `EOF`, `PIDCK`, `MATCK`, `CIDCK`, `SKPFIL`, `IFPPVC`,
//! `CPYFIL` and `EJECT` — are behind the [`IfpIo`] trait, so a test can record
//! them and a real caller can wire them to the file system.
//!
//! The `DATA`-initialised locals (`ICOUNT`, `JCOUNT`, `KCOUNT`, `IT1K`,
//! `IT2K`, `JT1K`, `JT2K`, `KT1K`, `KT2K`) are `SAVE`d by the pinned baseline
//! (`-fno-automatic`), so they live in [`IfpState`] too.
//!
//! The Fortran remains the oracle; `parity/golden/ifp.txt` is captured from
//! `parity/drivers/ifp.f` built against the pinned baseline.

/// `NCDSMX` — number of card names in NASTRAN.
pub const NCDSMX: usize = 359;

/// `NFLS` — number of GINO files `IFP` knows about.
pub const NFLS: usize = 16;

/// `NCDS` — length of the `T1`..`T7` tables.
pub const NCDS: usize = 370;

/// Length of the format acceptance string `F`.
pub const F_LEN: usize = 1469;

/// `LM` initial value.
pub const LM_INIT: i32 = 100;

/// `FNM` — the GINO file names.
pub const FNM: [[i32; 2]; NFLS] = [
    [0x4D4F_4547, 0x2020_2031],
    [0x2054_5045, 0x2020_2020],
    [0x2054_504D, 0x2020_2020],
    [0x2054_4445, 0x2020_2020],
    [0x2054_4944, 0x2020_2020],
    [0x2054_5650, 0x2020_2020],
    [0x414E_5944, 0x5343_494D],
    [0x4D4F_4547, 0x2020_2032],
    [0x4D4F_4547, 0x2020_2033],
    [0x4D4F_4547, 0x2020_2034],
    [0x4D4F_4547, 0x2020_2035],
    [0x4C4F_4F50, 0x2020_2020],
    [0x4352_4F46, 0x2020_2045],
    [0x5054_414D, 0x204C_4F4F],
    [0x4349_5841, 0x2020_2020],
    [0x4650_4649, 0x2045_4C49],
];

/// `IFLE` — the GINO file numbers.
pub const IFLE: [i32; NFLS] = [
    201, 202, 203, 204, 205, 0x5054_504E, 207, 208, 209, 210, 211, 0x4C4F_4F50, 213, 214, 215,
    216,
];

/// `IEND` — the end-of-file marker written to every output file.
pub const IEND: [i32; 3] = [2147483647, 2147483647, 2147483647];

/// `EOFZ` — the card name `IFP` substitutes at end of file.
pub const EOFZ: i32 = 0x5A5A_5A5A;

/// `KKL` — the cards that are written even when `ABORT` is set.
pub const KKL: [i32; 40] = [
    48, 49, 50, 67, 71, 75, 68, 72, 76, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 45, 46, 44, 41, 250, 260,
    39, 42, 121, 34, 37, 43, 31, 0, 0, 0, 0, 0, 0, 0,
];

/// `IBLKDA` — the `BULKDATA` card name.
pub const IBLKDA: [i32; 2] = [0x4B4C_5542, 0x4154_4144];

/// `OOO` — the `A`..`E` characters used by the DIAG 27 dump.
pub const OOO: [i32; 5] = [0x2020_2041, 0x2020_2042, 0x2020_2043, 0x2020_2044, 0x2020_2045];

/// `BLANK` — a single blank.
pub const BLANK: i32 = 0x2020_2020;

/// `KAP` — the approach acceptance multipliers.
pub const KAP: [i32; 4] = [0, -1, 1, -1];

/// `IFPNA1` — `4HIFP 4HBEGN`.
pub const IFPNA1: [i32; 2] = [0x2050_4649, 0x4E47_4542];

/// `IFPNA2` — `4HIFP 4HEND `.
pub const IFPNA2: [i32; 2] = [0x2050_4649, 0x2044_4E45];

/// `IPARM` — `4H1PAR`.
pub const IPARM: i32 = 0x5241_5031;

/// `IVARY` — `4H1VAR`.
pub const IVARY: i32 = 0x5241_5631;

/// `AP` — the approach names.
pub const AP: [[i32; 3]; 4] = [
    [0x5041_4D44, 0x2020_2020, 0x2020_2020],
    [0x5053_4944, 0x4543_414C, 0x544E_454D],
    [0x5441_4548, 0x2020_2020, 0x2020_2020],
    [0x4F52_4541, 0x2020_2020, 0x2020_2020],
];

/// `MENTRY` — the multi-entry card codes.
pub const MENTRY: [i32; 40] = [
    3001, 3701, 3901, 1201, 401, 801, 1301, 501, 901, 5201, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 202,
    302, 402, 502, 2202, 5302, 802, 1002, 2102, 1302, 1402, 1702, 1802, 0, 0, 0, 0, 0, 0, 0,
];

/// `NENTRY` — the multi-entry card names.
pub const NENTRY: [i32; 80] = [
    0x444F_5243, 0x2020_2020, 0x4255_5443, 0x2020_2045, 0x5349_5643, 0x2020_2043, 0x5341_4D43,
    0x2020_3353, 0x4D41_4443, 0x2020_3350, 0x414C_4543, 0x2020_3353, 0x5341_4D43, 0x2020_3453,
    0x4D41_4443, 0x2020_3450, 0x414C_4543, 0x2020_3453, 0x544F_4C50, 0x2020_4C45, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x4D41_4450, 0x2020_2050, 0x414C_4550, 0x2020_2053,
    0x5341_4D50, 0x2020_2053, 0x4D44_5150, 0x2020_4D45, 0x4D44_5150, 0x2031_4D45, 0x4D44_5150,
    0x2032_4D45, 0x4155_5150, 0x2020_3244, 0x4548_5350, 0x2020_5241, 0x524F_5450, 0x2047_5244,
    0x4952_5450, 0x2020_3241, 0x4D52_5450, 0x2020_4D45, 0x4957_5450, 0x2020_5453, 0x5349_5650,
    0x2020_2043, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// `ITYPE1` — `4HELEM 4HENT `.
pub const ITYPE1: [i32; 2] = [0x4D45_4C45, 0x2054_4E45];

/// `ITYPE2` — `4HPROP 4HERTY`.
pub const ITYPE2: [i32; 2] = [0x504F_5250, 0x5452_4548];

/// `NAME` — `4HIFP 4H    `.
pub const NAME: [i32; 2] = [0x2050_4649, 0x2020_2020];

/// `/IFPX0/`..`/IFPX7/` — the card tables.
///
/// `T1`..`T7` are `(2,370)` in Fortran; here they are `[[i32; 2]; NCDS]`
/// indexed from zero, so `T1(1,K)` is `t1[k - 1][0]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfpTables {
    /// `/IFPX1/` — `NCDS` and the card names.
    pub ncds: i32,
    pub t1: [[i32; 2]; NCDS],
    /// `/IFPX2/` — output file number and approach acceptance flag.
    pub t3: [[i32; 2]; NCDS],
    /// `/IFPX3/` — conical shell flag and internal storage.
    pub t4: [[i32; 2]; NCDS],
    /// `/IFPX4/` — min and max words per card.
    pub t5: [[i32; 2]; NCDS],
    /// `/IFPX5/` — format check pointer and field 2 uniqueness flag.
    pub t6: [[i32; 2]; NCDS],
    /// `/IFPX6/` — locate code and trailer bit position.
    pub t7: [[i32; 2]; NCDS],
    /// `/IFPX7/` — the format acceptance string.
    pub f: [i32; F_LEN],
}

impl Default for IfpTables {
    fn default() -> Self {
        Self {
            ncds: NCDS as i32,
            t1: [[0; 2]; NCDS],
            t3: [[0; 2]; NCDS],
            t4: [[0; 2]; NCDS],
            t5: [[0; 2]; NCDS],
            t6: [[0; 2]; NCDS],
            t7: [[0; 2]; NCDS],
            f: [0; F_LEN],
        }
    }
}

impl IfpTables {
    /// `T1(I,K)`.
    #[inline]
    pub fn t1(&self, i: usize, k: usize) -> i32 {
        self.t1[k - 1][i - 1]
    }
    /// `T3(I,K)`.
    #[inline]
    pub fn t3(&self, i: usize, k: usize) -> i32 {
        self.t3[k - 1][i - 1]
    }
    /// `T4(I,K)`.
    #[inline]
    pub fn t4(&self, i: usize, k: usize) -> i32 {
        self.t4[k - 1][i - 1]
    }
    /// `T5(I,K)`.
    #[inline]
    pub fn t5(&self, i: usize, k: usize) -> i32 {
        self.t5[k - 1][i - 1]
    }
    /// `T6(I,K)`.
    #[inline]
    pub fn t6(&self, i: usize, k: usize) -> i32 {
        self.t6[k - 1][i - 1]
    }
    /// `T7(I,K)`.
    #[inline]
    pub fn t7(&self, i: usize, k: usize) -> i32 {
        self.t7[k - 1][i - 1]
    }
    /// `F(I)`.
    #[inline]
    pub fn f(&self, i: usize) -> i32 {
        self.f[i - 1]
    }
}

/// `/IFPDTA/` plus the `/BLANK/`, `/SYSTEM/` and `/IFPX0/` fields `IFP` uses.
///
/// The `DATA`-initialised locals that `-fno-automatic` keeps alive between
/// calls are here as well.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IfpState {
    // ---- /IFPDTA/ ----
    pub id: i32,
    pub n: i32,
    pub k: i32,
    pub kx: i32,
    pub ky: i32,
    pub i: [i32; 100],
    pub m: [i32; 100],
    pub mf: [i32; 100],
    pub m1: [i32; 100],
    pub m1f: [i32; 100],
    pub kn: i32,
    pub baddat: bool,
    pub badfor: bool,
    pub nopen: i32,
    pub nparam: i32,
    pub iax: bool,
    pub nax: i32,
    pub iaxf: i32,
    pub naxf: i32,
    pub lharm: bool,
    pub knt: i32,
    pub kslot1: i32,
    pub kslot2: i32,
    pub kslot3: i32,
    pub kslot4: i32,
    pub kslot5: i32,
    pub gc: [i32; 7],
    pub ll: [i32; 6],

    // ---- /BLANK/ ----
    pub endara: [i32; 40],

    // ---- /SYSTEM/ (the fields IFP touches) ----
    pub n1: i32,
    pub nout: i32,
    pub abort: bool,
    /// `N2(9)`.
    pub line: i32,
    pub iapp: i32,
    /// `N3(3)`.
    pub iumfed: i32,
    pub axiccc: i32,
    pub axifcc: i32,
    pub isubs: i32,

    // ---- /IFPX0/ ----
    pub lbd: i32,
    pub lcc: i32,
    pub ib: [i32; 18],

    // ---- DATA-initialised locals (SAVEd by -fno-automatic) ----
    pub icount: i32,
    pub jcount: i32,
    pub kcount: i32,
    pub it1k: i32,
    pub it2k: i32,
    pub jt1k: i32,
    pub jt2k: i32,
    pub kt1k: i32,
    pub kt2k: i32,
}

impl Default for IfpState {
    fn default() -> Self {
        Self {
            id: 0,
            n: 0,
            k: 0,
            kx: 0,
            ky: 0,
            i: [0; 100],
            m: [0; 100],
            mf: [0; 100],
            m1: [0; 100],
            m1f: [0; 100],
            kn: 0,
            baddat: false,
            badfor: false,
            nopen: 0,
            nparam: 0,
            iax: false,
            nax: 0,
            iaxf: 0,
            naxf: 0,
            lharm: false,
            knt: 0,
            kslot1: 0,
            kslot2: 0,
            kslot3: 0,
            kslot4: 0,
            kslot5: 0,
            gc: [0; 7],
            ll: [0; 6],
            endara: [0; 40],
            n1: 0,
            nout: 0,
            abort: false,
            line: 0,
            iapp: 0,
            iumfed: 0,
            axiccc: 0,
            axifcc: 0,
            isubs: 0,
            lbd: 0,
            lcc: 0,
            ib: [0; 18],
            icount: 0,
            jcount: 0,
            kcount: 0,
            it1k: BLANK,
            it2k: BLANK,
            jt1k: BLANK,
            jt2k: BLANK,
            kt1k: BLANK,
            kt2k: BLANK,
        }
    }
}

/// Result of a `READ` with alternate returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadStatus {
    /// Normal return.
    Normal,
    /// First alternate return — end of file.
    Eof,
    /// Second alternate return — read error.
    Error,
}

/// Result of `IFS1P`..`IFS5P`, which have three alternate returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfsReturn {
    /// Normal return.
    Normal,
    /// `*1360` — bad format.
    BadFormat,
    /// `*680` — card complete.
    CardDone,
    /// `*1100` — bad data.
    BadData,
}

/// The outside world, as `IFP` sees it.
///
/// Every method corresponds to one Fortran `CALL`; the alternate returns are
/// folded into the return value. `open` returns `true` for the `*130` error
/// branch. The secondary routines that share `/IFPDTA/` receive the state and
/// the tables.
pub trait IfpIo: IfpEmit {
    /// `CALL CIFSDD`.
    fn cifsdd(&mut self);
    /// `CALL CONMSG (NAME,CODE,FLAG)`.
    fn conmsg(&mut self, name: [i32; 2], code: i32, flag: i32);
    /// `CALL PAGE1`.
    fn page1(&mut self);
    /// `CALL PAGE2 (N)`.
    fn page2(&mut self, n: i32);
    /// `CALL SSWTCH (N,FLAG)` — returns `FLAG`.
    fn sswtch(&mut self, n: i32) -> i32;
    /// `EJECT(N)`.
    fn eject(&mut self, n: i32) -> i32;
    /// `CALL READ (*A,*B,FILE,BUF,N,FLAG,KDUM)`.
    fn read(&mut self, file: i32, buf: &mut [i32], n: i32, flag: i32) -> ReadStatus;
    /// `CALL RCARD (M1,M1F,NW,JR)`.
    fn rcard(&mut self, m1: &mut [i32; 100], m1f: &mut [i32; 100], nw: &mut i32, jr: &[i32; 20]);
    /// `CALL RCARD2 (M1,M1F,NW,JR)`.
    fn rcard2(&mut self, m1: &mut [i32; 100], m1f: &mut [i32; 100], nw: &mut i32, jr: &[i32; 20]);
    /// `CALL WRITE (FILE,BUF,N,FLAG)`.
    fn write(&mut self, file: i32, buf: &[i32], n: i32, flag: i32);
    /// `CALL OPEN (*130,FILE,BUF,STATUS)` — `true` takes the error branch.
    fn open(&mut self, file: i32, buf: &mut [i32], status: i32) -> bool;
    /// `CALL CLOSE (FILE,MODE)`.
    fn close(&mut self, file: i32, mode: i32);
    /// `CALL BCKREC (FILE)`.
    fn bckrec(&mut self, file: i32);
    /// `CALL IFPMDC`.
    fn ifpmdc(&mut self, st: &mut IfpState, tb: &mut IfpTables);
    /// `CALL IFS1P (*1360,*680,*1100)`.
    fn ifs1p(&mut self, st: &mut IfpState, tb: &mut IfpTables) -> IfsReturn;
    /// `CALL IFS2P (*1360,*680,*1100)`.
    fn ifs2p(&mut self, st: &mut IfpState, tb: &mut IfpTables) -> IfsReturn;
    /// `CALL IFS3P (*1360,*680,*1100)`.
    fn ifs3p(&mut self, st: &mut IfpState, tb: &mut IfpTables) -> IfsReturn;
    /// `CALL IFS4P (*1360,*680,*1100)`.
    fn ifs4p(&mut self, st: &mut IfpState, tb: &mut IfpTables) -> IfsReturn;
    /// `CALL IFS5P (*1360,*680,*1100)`.
    fn ifs5p(&mut self, st: &mut IfpState, tb: &mut IfpTables) -> IfsReturn;
    /// `CALL IFPPAR`.
    fn ifppar(&mut self, st: &mut IfpState, tb: &mut IfpTables);
    /// `CALL WRTTRL (ITRL)`.
    fn wrttrl(&mut self, itrl: &[i32; 7]);
    /// `CALL RDTRL (ITRL)`.
    fn rdtrl(&mut self, itrl: &mut [i32; 7]);
    /// `CALL GOPEN (FILE,BUF,MODE)`.
    fn gopen(&mut self, file: i32, buf: &mut [i32], mode: i32);
    /// `CALL SORT (0,0,NWDS,1,BUF,N)`.
    fn sort(&mut self, buf: &mut [i32], n: i32, nwds: i32);
    /// `CALL MESAGE (CODE,FILE,NAME)`.
    fn mesage(&mut self, code: i32, file: i32, name: [i32; 2]);
    /// `CALL EOF (FILE)`.
    fn eof(&mut self, file: i32);
    /// `CALL PIDCK (PFILE,GEOM2,NOPID,Z)` — `nopid` is `JJ1`.
    fn pidck(&mut self, pfile: i32, geom2: i32, nopid: &mut i32, buf: &mut [i32]);
    /// `CALL MATCK (MFILE,PFILE,A,Z)` — `a` is `BUF[jj]`, `z` is `BUF[jj1]`.
    fn matck(&mut self, mfile: i32, pfile: i32, buf: &mut [i32], jj: usize, jj1: usize);
    /// `CALL CIDCK (BUF[off..],BUF,NOPEN)`.
    fn cidck(&mut self, buf: &mut [i32], off: usize, nopen: i32);
    /// `CALL SKPFIL (FILE,N)`.
    fn skpfil(&mut self, file: i32, n: i32);
    /// `CALL IFPPVC (*190,IPVS,JR)` — `true` takes the `*190` branch.
    fn ifppvc(&mut self, ipvs: &mut i32, jr: &[i32; 20]) -> bool;
    /// `CALL CPYFIL (FROM,TO,BUF,N,FLAG)`.
    fn cpyfil(&mut self, from: i32, to: i32, buf: &mut [i32], n: i32, flag: i32);
}

/// `ORF(A,B)` — bitwise inclusive or.
#[inline]
pub fn orf(a: i32, b: i32) -> i32 {
    a | b
}

/// `ANDF(A,B)` — bitwise and.
#[inline]
pub fn andf(a: i32, b: i32) -> i32 {
    a & b
}

/// `TWO(I)` — the single-bit table from `/TWO/`.
#[inline]
pub fn two(i: usize) -> i32 {
    1i32 << (i - 1)
}

/// 1-based word index into `/ZZZZZZ/`.
#[inline]
fn w(i: i32) -> usize {
    (i - 1) as usize
}

/// `/XMSSG/` — the message prefixes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Xmssg {
    /// `UFM` — the fatal message prefix (`CHARACTER*23`).
    pub ufm: String,
    /// `UWM` — the warning message prefix (`CHARACTER*25`).
    pub uwm: String,
    /// `UIM` — the information message prefix (`CHARACTER*29`).
    pub uim: String,
    /// `SFM` — the system message prefix (`CHARACTER*25`).
    pub sfm: String,
}

impl Default for Xmssg {
    fn default() -> Self {
        Self {
            ufm: " ".repeat(23),
            uwm: " ".repeat(25),
            uim: " ".repeat(29),
            sfm: " ".repeat(25),
        }
    }
}

/// Render a `4H` Hollerith word as four characters.
#[inline]
pub fn a4s(v: i32) -> String {
    v.to_le_bytes().iter().map(|&c| c as char).collect()
}

/// Right-justify an integer in `width` columns, as Fortran `Iw` does.
#[inline]
pub fn iw(v: i32, width: usize) -> String {
    format!("{:>width$}", v, width = width)
}

/// `A25` — a 25-column character field.
#[inline]
fn a25(s: &str) -> String {
    format!("{:<25}", s)
}

/// `A23` — a 23-column character field.
#[inline]
fn a23(s: &str) -> String {
    format!("{:<23}", s)
}

/// `A29` — a 29-column character field.
#[inline]
fn a29(s: &str) -> String {
    format!("{:<29}", s)
}


/// The `NOUT` sink. `IFP` writes its diagnostics through this so a test can
/// capture them in order with the callbacks' own output.
pub trait IfpEmit {
    /// Emit one formatted record.
    fn emit(&mut self, s: &str);
}

/// The non-`COMMON` locals of `IFP`, kept together so the label handlers can
/// share them.
#[derive(Clone, Debug)]
pub struct Ctx {
    pub status: [i32; 16],
    pub ii: [i32; 16],
    pub itrl: [i32; 7],
    pub jr: [i32; 20],
    pub nm: [i32; 2],
    pub inam: [i32; 2],
    pub itype: [i32; 2],
    pub kfil: i32,
    pub j: usize,
    pub l: i32,
    pub k1: i32,
    pub k2: i32,
    pub kb: i32,
    pub kkk: i32,
    pub jf: i32,
    pub lf: i32,
    pub l1: i32,
    pub knt1: i32,
    pub iflag: i32,
    pub kdum: i32,
    pub index: i32,
    pub ileft: i32,
    pub istrt: i32,
    pub ifail: i32,
    pub nwds: i32,
    pub eid: i32,
    pub eidm1: i32,
    pub irept: i32,
    pub nidsm1: i32,
    pub kk: i32,
    pub ipm: i32,
    pub ipn: i32,
    pub jpm: i32,
    pub jpn: i32,
    pub jj: i32,
    pub jj1: i32,
    pub ifile: i32,
    pub jmin: i32,
    pub jmax: i32,
    pub nnn: i32,
    pub l42: i32,
    pub l27: i32,
    pub iap: i32,
    pub jap: i32,
    pub iaxic: i32,
    pub iaxif: i32,
    pub curfil: i32,
    pub kick: i32,
    pub ipvs: i32,
    pub eofflg: bool,
    pub cf: bool,
    pub cl: bool,
    pub nw: i32,
    pub mn: i32,
    pub kerror: i32,
    pub nopen: i32,
    pub lm: i32,
}

impl Default for Ctx {
    fn default() -> Self {
        Self {
            status: [1; 16],
            ii: [0; 16],
            itrl: [0; 7],
            jr: [0; 20],
            nm: [0; 2],
            inam: [0; 2],
            itype: [0; 2],
            kfil: 0,
            j: 0,
            l: 0,
            k1: 0,
            k2: 0,
            kb: 0,
            kkk: 0,
            jf: 0,
            lf: 0,
            l1: 0,
            knt1: 0,
            iflag: 0,
            kdum: 0,
            index: 0,
            ileft: 0,
            istrt: 0,
            ifail: 0,
            nwds: 0,
            eid: 0,
            eidm1: 0,
            irept: 0,
            nidsm1: 0,
            kk: 0,
            ipm: 0,
            ipn: 0,
            jpm: 0,
            jpn: 0,
            jj: 0,
            jj1: 0,
            ifile: 0,
            jmin: 0,
            jmax: 0,
            nnn: 0,
            l42: 0,
            l27: 0,
            iap: 0,
            jap: 0,
            iaxic: 0,
            iaxif: 0,
            curfil: 0,
            kick: 0,
            ipvs: 0,
            eofflg: false,
            cf: false,
            cl: false,
            nw: 0,
            mn: 0,
            kerror: 0,
            nopen: 0,
            lm: LM_INIT,
        }
    }
}

/// `IFP` — read, check and sort the bulk data deck.
///
/// `ibuff` is `COMMON /ZZZZZZ/`; its length must be at least `3*N1` and
/// `NOPEN` is derived from it exactly as `KORSZ(IBUFF) - 3*N1` is in the
/// Fortran.
pub fn ifp(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
) {
    let mut c = Ctx::default();

    io.cifsdd();
    for s in c.status.iter_mut() {
        *s = 1;
    }
    c.status[5] = 3;
    c.status[11] = 3;
    c.curfil = 0;
    c.kick = 0;
    c.ipvs = 0;
    c.eofflg = false;
    st.baddat = false;
    st.badfor = false;
    st.nparam = 0;
    st.kn = 0;
    st.iax = false;
    st.nax = -1;
    st.iaxf = 0;
    st.naxf = -1;
    st.lharm = true;
    st.kslot1 = 0;
    st.kslot2 = 0;
    st.kslot3 = 0;
    st.kslot4 = 0;
    st.kslot5 = 0;
    io.conmsg(IFPNA1, 2, 0);
    c.iap = st.iapp.abs();
    c.jap = KAP.get((c.iap - 1) as usize).copied().unwrap_or(0);
    st.knt = -1;
    c.iaxic = st.axiccc;
    c.iaxif = st.axifcc;
    st.axiccc = 0;
    st.axifcc = 0;
    for v in c.ii.iter_mut() {
        *v = 0;
    }
    for v in st.endara.iter_mut() {
        *v = 0;
    }
    c.nopen = ibuff.len() as i32 - 3 * st.n1;
    st.nopen = c.nopen;
    c.l42 = io.sswtch(42);

    let mut label: i32 = if c.nopen >= 0 { 100 } else { 40 };
    while label != 0 {
        label = dispatch(io, st, tb, xm, ibuff, &mut c, label);
    }
}

/// Route one label to its handler.
fn dispatch(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    match label {
        40..=190 => region_a(io, st, tb, xm, ibuff, c, label),
        200..=459 => region_b(io, st, tb, xm, ibuff, c, label),
        460..=680 => region_c(io, st, tb, xm, ibuff, c, label),
        690..=1060 => region_d(io, st, tb, xm, ibuff, c, label),
        1100..=1460 => region_e(io, st, tb, xm, ibuff, c, label),
        1470..=1690 => region_f(io, st, tb, xm, ibuff, c, label),
        1700..=1840 => region_g(io, st, tb, xm, ibuff, c, label),
        1850..=2060 => region_h(io, st, tb, xm, ibuff, c, label),
        _ => 0,
    }
}

/// Labels 40..190 — open `NPTP`, find `BULKDATA`, read the first card.
fn region_a(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    _tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    match label {
        // 40: no open core.
        40 => {
            io.page2(2);
            io.emit(&format!("{} 303, NO OPEN CORE FOR IFP.", a25(&xm.sfm)));
            st.abort = true;
            0
        }
        // 100: open NPTP and position it.
        100 => {
            c.kfil = IFLE[5];
            if io.open(c.kfil, &mut ibuff[w(st.n1 + 1)..], 0) {
                130
            } else {
                110
            }
        }
        // 110: skip to the BULKDATA card.
        110 => {
            io.skpfil(c.kfil, 1);
            match io.read(c.kfil, &mut c.jr, 2, 1) {
                ReadStatus::Eof => 1390,
                ReadStatus::Error => 160,
                ReadStatus::Normal => {
                    if c.jr[0] == IBLKDA[0] && c.jr[1] == IBLKDA[1] {
                        180
                    } else {
                        c.kick += 1;
                        if c.kick < 5 {
                            110
                        } else {
                            io.page2(2);
                            io.emit(&format!(
                                "{} 304, IFP NOT READING NPTP. FILE BEING READ = {}{}",
                                a25(&xm.sfm),
                                a4s(c.jr[0]),
                                a4s(c.jr[1])
                            ));
                            150
                        }
                    }
                }
            }
        }
        // 130: cannot open a GINO file.
        130 => {
            io.page2(2);
            io.emit(&format!(
                "{} 305, IFP CANNOT OPEN GINO FILE{}",
                a25(&xm.sfm),
                iw(c.kfil, 10)
            ));
            150
        }
        // 150: abort.
        150 => {
            st.abort = true;
            1850
        }
        // 160: read logical record error.
        160 => {
            io.page2(2);
            io.emit(&format!("{} 306, READ LOGICAL RECORD ERROR", a25(&xm.sfm)));
            150
        }
        // 180: read the first bulk data card.
        180 => match io.read(IFLE[5], &mut c.jr, 20, 1) {
            ReadStatus::Eof => 1380,
            ReadStatus::Error => 160,
            ReadStatus::Normal => {
                st.knt += 1;
                if c.jr[0] == IPARM || c.jr[0] == IVARY {
                    if io.ifppvc(&mut c.ipvs, &c.jr) {
                        return 190;
                    }
                }
                if c.l42 == 0 {
                    io.rcard2(&mut st.m1, &mut st.m1f, &mut c.nw, &c.jr);
                } else {
                    io.rcard(&mut st.m1, &mut st.m1f, &mut c.nw, &c.jr);
                }
                if st.m1[0] == 0 && st.m1[1] == 0 {
                    1430
                } else {
                    220
                }
            }
        },
        // 190: PARM cards consumed, skip the property checks.
        190 => {
            io.close(IFLE[5], 1);
            1900
        }
        _ => 0,
    }
}

/// Labels 200..430 — read a card, identify it, check the approach, route it.
fn region_b(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    match label {
        // 200: read and decode one physical card.
        200 => {
            if c.eofflg {
                return 1410;
            }
            match io.read(IFLE[5], &mut c.jr, 20, 1) {
                ReadStatus::Eof => return 1460,
                ReadStatus::Error => return 160,
                ReadStatus::Normal => {}
            }
            st.knt += 1;
            if c.l42 == 0 {
                io.rcard2(&mut st.m1, &mut st.m1f, &mut c.nw, &c.jr);
            } else {
                io.rcard(&mut st.m1, &mut st.m1f, &mut c.nw, &c.jr);
            }
            if st.m1[0] == 0 && st.m1[1] == 0 {
                200
            } else {
                210
            }
        }
        // 210: end of file seen while decoding.
        210 => {
            if c.eofflg {
                1460
            } else {
                220
            }
        }
        // 220: identify the card name.
        220 => {
            let mut found = false;
            for j in 1..=NCDSMX {
                st.k = j as i32;
                if st.m1[0] == tb.t1(1, j) && st.m1[1] == tb.t1(2, j) {
                    found = true;
                    break;
                }
            }
            if found {
                return 280;
            }
            let k = st.k as usize;
            if st.kt1k != tb.t1(1, k) || st.kt2k != tb.t1(2, k) {
                return 240;
            }
            st.kcount += 1;
            if st.kcount - 7 < 0 {
                250
            } else if st.kcount - 7 == 0 {
                270
            } else {
                200
            }
        }
        // 240: a new illegal name.
        240 => {
            let k = st.k as usize;
            st.kt1k = tb.t1(1, k);
            st.kt2k = tb.t1(2, k);
            250
        }
        // 250: report the illegal name.
        250 => {
            io.page2(2);
            io.emit(&format!(
                "{} 307, ILLEGAL NAME FOR BULK DATA CARD {}{}",
                a23(&xm.ufm),
                a4s(st.m1[0]),
                a4s(st.m1[1])
            ));
            st.abort = true;
            200
        }
        // 270: too many repeats, print "MORE".
        270 => {
            io.page2(3);
            io.emit(&format!("{}.\n{}MORE\n{}.", " ".repeat(31), " ".repeat(29), " ".repeat(31)));
            200
        }
        // 280: the card is known.
        280 => {
            st.kcount = 0;
            c.cl = false;
            c.cf = true;
            st.kx = st.k - 100;
            st.ky = st.kx - 100;
            let k = st.k as usize;
            let t = tb.t3(2, k) * c.jap + 1;
            if t < 0 {
                300
            } else if t == 0 {
                320
            } else {
                340
            }
        }
        // 300: card not allowed in this approach.
        300 => {
            let k = st.k as usize;
            let a = (3 * c.iap - 3) as usize;
            io.emit(&format!(
                "{} 308, CARD {}{} NOT ALLOWED IN {}{}{} APPROACH.",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                a4s(AP[a][0]),
                a4s(AP[a][1]),
                a4s(AP[a][2])
            ));
            io.page2(2);
            st.abort = true;
            340
        }
        // 320: card improper in this approach.
        320 => {
            let k = st.k as usize;
            let a = (3 * c.iap - 3) as usize;
            io.emit(&format!(
                "{} 309, CARD {}{} IMPROPER IN {}{}{} APPROACH.",
                a25(&xm.uwm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                a4s(AP[a][0]),
                a4s(AP[a][1]),
                a4s(AP[a][2])
            ));
            io.page2(2);
            340
        }
        // 340: card not allowed with AXIC.
        340 => {
            let k = st.k as usize;
            if !st.iax || tb.t4(1, k) >= 0 {
                return 400;
            }
            io.page2(2);
            io.emit(&format!(
                "{} 310, CARD {}{} NOT ALLOWED IN SAME DECK WITH AXIC CARD.",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k))
            ));
            st.abort = true;
            400
        }
        // 400: establish the output file for this card.
        400 => {
            let k = st.k as usize;
            c.index = tb.t3(1, k);
            if c.index == c.curfil || c.index == 6 {
                return 420;
            }
            if c.curfil == 0 || c.status[(c.curfil - 1) as usize] == 1 {
                return 410;
            }
            io.close(IFLE[(c.curfil - 1) as usize], 2);
            c.status[(c.curfil - 1) as usize] = 3;
            410
        }
        // 410: open the output file.
        410 => {
            c.kfil = IFLE[(c.index - 1) as usize];
            let s = c.status[(c.index - 1) as usize];
            if io.open(c.kfil, ibuff, s) {
                return 130;
            }
            c.curfil = c.index;
            let ci = (c.curfil - 1) as usize;
            c.status[ci] = -c.status[ci];
            if c.status[ci] != -1 {
                return 420;
            }
            io.write(IFLE[ci], &FNM[ci], 2, 1);
            c.ii[ci] = 1;
            c.status[ci] = -3;
            420
        }
        // 420: pick up the card id and the data words.
        420 => {
            st.id = st.m1[2];
            430
        }
        // 430: copy the data words and test field 2 uniqueness.
        430 => {
            c.jf = c.nw - 2;
            for l in c.jf.max(1)..=c.lm {
                st.m[(l - 1) as usize] = 0;
            }
            for l in 1..=c.jf {
                st.m[(l - 1) as usize] = st.m1[(l + 1) as usize];
            }
            let k = st.k as usize;
            if (st.m1[0] == 0 && st.m1[1] == 0) || c.cf || tb.t6(2, k) != 1 {
                return 480;
            }
            if st.id == st.m[0] {
                return 460;
            }
            st.id = st.m[0];
            480
        }
        // 460: non-unique field 2.
        460 => {
            let k = st.k as usize;
            c.knt1 = st.knt + 1;
            io.page2(2);
            io.emit(&format!(
                "{} 311, NON-UNIQUE FIELD 2 ON BULK DATA CARD {}{}{}          H SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.m[0], 8),
                iw(c.knt1, 7)
            ));
            st.abort = true;
            480
        }
        _ => 0,
    }
}

/// Labels 480..680 — gather continuations, check word counts, write the card.
fn region_c(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    let _ = ibuff;
    match label {
        // 480: clear MF and seed LF from the first card's format words.
        480 => {
            for l in 1..=c.lm {
                st.mf[(l - 1) as usize] = 0;
            }
            c.lf = 0;
            let mut next = 540;
            for l in 1..=c.jf {
                if st.m1f[(l + 1) as usize] < 0 {
                    next = 540;
                    break;
                }
                c.lf += 1;
                st.mf[(l - 1) as usize] = st.m1f[(l + 1) as usize];
                next = 540;
            }
            next
        }
        // 510: read the next continuation card.
        510 => {
            if c.eofflg {
                return 1420;
            }
            st.knt += 1;
            match io.read(IFLE[5], &mut c.jr, 20, 1) {
                ReadStatus::Eof => return 550,
                ReadStatus::Error => return 160,
                ReadStatus::Normal => {}
            }
            if c.l42 == 0 {
                io.rcard2(&mut st.m1, &mut st.m1f, &mut c.nw, &c.jr);
            } else {
                io.rcard(&mut st.m1, &mut st.m1f, &mut c.nw, &c.jr);
            }
            if st.m1[0] != 0 || st.m1[1] != 0 {
                return 580;
            }
            let k = st.k as usize;
            if tb.t6(1, k) < 0 && c.lf > 4 {
                return 600;
            }
            if c.jf + c.nw - 2 - c.lm > 0 {
                return 560;
            }
            c.k1 = c.nw - 2;
            for l in 1..=c.k1 {
                c.k2 = c.jf + l;
                st.m[(c.k2 - 1) as usize] = st.m1[(l + 1) as usize];
            }
            c.jf = c.jf + c.nw - 2;
            for l in 1..=c.k1 {
                if st.m1f[(l + 1) as usize] < 0 {
                    return 540;
                }
                c.lf += 1;
                st.mf[(c.lf - 1) as usize] = st.m1f[(l + 1) as usize];
            }
            540
        }
        // 540: terminate the format list and read another card.
        540 => {
            st.mf[c.lf as usize] = -32767;
            510
        }
        // 550: end of file while reading a continuation.
        550 => {
            c.eofflg = true;
            st.m1[0] = EOFZ;
            st.m1[1] = EOFZ;
            590
        }
        // 560: too many continuations.
        560 => {
            let k = st.k as usize;
            io.emit(&format!(
                "{} 312, TOO MANY CONTINUATIONS FOR BULK DATA CARD {}{}{}      SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.m[0], 8),
                iw(st.knt, 7)
            ));
            io.page2(2);
            st.abort = true;
            510
        }
        // 580: a new card name ends the continuation list.
        580 => {
            let k = st.k as usize;
            if st.m1[0] == tb.t1(1, k) && st.m1[1] == tb.t1(2, k) {
                600
            } else {
                590
            }
        }
        // 590: the card is complete.
        590 => {
            c.cl = true;
            600
        }
        // 600: first card of a multi-entry group.
        600 => {
            let k = st.k as usize;
            if !c.cf || tb.t6(2, k) == 2 {
                return 610;
            }
            c.kkk = tb.t3(1, k);
            let kk = (c.kkk - 1) as usize;
            c.ii[kk] += 1;
            c.cf = false;
            if c.kkk == 6 || c.kkk == 12 {
                return 640;
            }
            c.itrl[0] = tb.t7(1, k);
            c.itrl[1] = tb.t7(2, k);
            c.itrl[2] = st.k;
            io.write(IFLE[(c.curfil - 1) as usize], &c.itrl, 3, 0);
            610
        }
        // 610: check the minimum and maximum word counts.
        610 => {
            let k = st.k as usize;
            if tb.t5(1, k) < 0 {
                return 640;
            }
            c.l = c.jf;
            let t = tb.t5(1, k) - c.l;
            if t < 0 {
                630
            } else if t == 0 {
                690
            } else {
                650
            }
        }
        // 630: step the word count by four.
        630 => {
            let k = st.k as usize;
            let t = tb.t5(2, k) - c.l;
            if t < 0 {
                650
            } else if t == 0 {
                690
            } else {
                c.l += 4;
                630
            }
        }
        // 640: variable-length card.
        640 => {
            let k = st.k as usize;
            c.l = -tb.t5(1, k);
            if c.jf >= c.l && c.jf <= tb.t5(2, k) {
                690
            } else {
                650
            }
        }
        // 650: illegal number of words.
        650 => {
            let k = st.k as usize;
            io.emit(&format!(
                "{} 313, ILLEGAL NUMBER OF WORDS ON BULK DATA CARD {}{}{}      SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.m[0], 8),
                iw(st.knt, 7)
            ));
            io.emit(&format!(
                "   T5(1&2,K),K,L,JF ={}{}{}{}{}",
                iw(tb.t5(1, k), 4),
                iw(tb.t5(2, k), 4),
                iw(st.k, 4),
                iw(c.l, 4),
                iw(c.jf, 4)
            ));
            io.page2(2);
            st.abort = true;
            let t = tb.t6(1, k);
            if t < 0 {
                710
            } else {
                680
            }
        }
        // 680: write the card out.
        680 => {
            let k = st.k as usize;
            if !c.cl {
                return 430;
            }
            if tb.t6(2, k) == 2 {
                return 210;
            }
            io.write(IFLE[(c.curfil - 1) as usize], &st.m, 0, 1);
            if tb.t4(2, k) > 0 {
                return 210;
            }
            let kk = (c.kkk - 1) as usize;
            c.ii[kk] -= 1;
            io.bckrec(IFLE[(c.curfil - 1) as usize]);
            210
        }
        _ => 0,
    }
}

/// The two-level computed `GO TO` that selects the per-card checker.
///
/// `CARD_DISPATCH[(K-1)/20]` is the second-level table for that block of
/// twenty card names; the entry is the label of the `IFSnP` call.
const CARD_DISPATCH: [[i32; 20]; 18] = [
    [1030, 1030, 1050, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1030, 1030, 1010, 1010, 1010, 1030, 1010, 1010, 1010],
    [1010, 1010, 1010, 1010, 1010, 1010, 1010, 1030, 1010, 1010, 1010, 1050, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010],
    [1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1050, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010],
    [1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1040, 1040],
    [1010, 1030, 1030, 1030, 1020, 1020, 1020, 1050, 1020, 1040, 1040, 1030, 1020, 1020, 1020, 1020, 1020, 1040, 1050, 1050],
    [1050, 1040, 1050, 1040, 1040, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1020, 1020],
    [1010, 1040, 1030, 1040, 1010, 1030, 1010, 1010, 1010, 1010, 1030, 1030, 1020, 1020, 1010, 1010, 1010, 1030, 1030, 1020],
    [1020, 1010, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1010, 1050, 1050],
    [1050, 1020, 1050, 1050, 1050, 1010, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1010, 1010],
    [1010, 1030, 1030, 1030, 1030, 1050, 1050, 1020, 1040, 1010, 1020, 1020, 1050, 1050, 1040, 1040, 1060, 1050, 1040, 1020],
    [1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1010, 1030, 1040, 1040, 1040, 1040],
    [1040, 1040, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1010, 1040, 1010],
    [1010, 1040, 1010, 1030, 1050, 1050, 1050, 1050, 1010, 1010, 1050, 1050, 1050, 1050, 1050, 1010, 1010, 1010, 1010, 1010],
    [1020, 1020, 1050, 1050, 1050, 1050, 1050, 1010, 1050, 1050, 1050, 1050, 1030, 1030, 1050, 1050, 1050, 1050, 1030, 1020],
    [1020, 1020, 1020, 1030, 1030, 1030, 1030, 1030, 1010, 1030, 1010, 1010, 1010, 1010, 1040, 1040, 1030, 1030, 1010, 1010],
    [1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1050, 1010, 1010, 1010, 1010, 1010, 1010],
    [1040, 1040, 1040, 1040, 1040, 1040, 1040, 1040, 1030, 1030, 1010, 1030, 1040, 1040, 1040, 1040, 1010, 1050, 1050, 1010],
    [1010, 1010, 1010, 1010, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1030, 1020, 1060, 1010, 1010, 1010, 1010, 1060],
];

/// Labels 690..1060 — format check and per-card dispatch.
fn region_d(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    let _ = ibuff;
    match label {
        // 690: check the card's fields against the format acceptance string.
        690 => {
            let k = st.k as usize;
            if tb.t6(1, k) < 0 {
                return 710;
            }
            c.l = tb.t6(1, k);
            c.l1 = 0;
            for k1 in 1..=c.lf {
                c.l1 += 1;
                if st.mf[(k1 - 1) as usize] == 3 {
                    c.l1 += 1;
                }
                c.k2 = c.l + k1 - 1;
                let f = tb.f(c.k2 as usize);
                let mf = st.mf[(k1 - 1) as usize];
                if f == mf || f == 5 {
                    continue;
                }
                if mf == 1 && st.m[(c.l1 - 1) as usize] == 0 {
                    continue;
                }
                if mf != 0 || (f != 1 && f != 2) {
                    return 1350;
                }
            }
            710
        }
        // 710: reset the per-card state and dispatch on the card name.
        710 => {
            st.n = 0;
            st.baddat = false;
            st.badfor = false;
            if c.ipvs != 0 {
                io.ifpmdc(st, tb);
            }
            let kb = (st.k - 1) / 20 + 1;
            if kb > 18 {
                return 1060;
            }
            let idx = (st.k - 20 * (kb - 1) - 1) as usize;
            CARD_DISPATCH[(kb - 1) as usize][idx]
        }
        // 1060: invalid card index.
        1060 => {
            io.page2(2);
            io.emit(&format!(
                "{} 314, INVALID CALL FROM IFP.  K ={}",
                a25(&xm.sfm),
                iw(st.k, 10)
            ));
            st.abort = true;
            1850
        }
        _ => 0,
    }
}

/// Labels 1100..1460 — report format/data errors and write the card out.
fn region_e(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    let _ = ibuff;
    match label {
        // 1100: report a format error.
        1100 => {
            let k = st.k as usize;
            if !st.badfor {
                return 1160;
            }
            if st.it1k != tb.t1(1, k) || st.it2k != tb.t1(2, k) {
                return 1110;
            }
            st.icount += 1;
            let t = st.icount - 7;
            if t < 0 {
                1120
            } else if t == 0 {
                1140
            } else {
                1170
            }
        }
        // 1110: a new format-error card name.
        1110 => {
            let k = st.k as usize;
            st.it1k = tb.t1(1, k);
            st.it2k = tb.t1(2, k);
            1120
        }
        // 1120: report the format error.
        1120 => {
            let k = st.k as usize;
            io.page2(2);
            if st.id == 0 {
                st.id = st.m[0];
            }
            io.emit(&format!(
                "{} 315, FORMAT ERROR ON BULK DATA CARD {}{}{}                 SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.id, 8),
                iw(st.knt, 7)
            ));
            1170
        }
        // 1140: too many repeats, print "MORE".
        1140 => {
            io.page2(3);
            io.emit(&format!(
                "{}.\n{}MORE\n{}.",
                " ".repeat(31),
                " ".repeat(29),
                " ".repeat(31)
            ));
            1170
        }
        // 1160: no format error, reset the repeat counter.
        1160 => {
            if !st.baddat {
                st.icount = 0;
            }
            1170
        }
        // 1170: report an illegal-data error.
        1170 => {
            let k = st.k as usize;
            if !st.baddat {
                return 1220;
            }
            if st.jt1k != tb.t1(1, k) || st.jt2k != tb.t1(2, k) {
                return 1180;
            }
            st.jcount += 1;
            let t = st.jcount - 7;
            if t < 0 {
                1190
            } else if t == 0 {
                1210
            } else {
                1230
            }
        }
        // 1180: a new illegal-data card name.
        1180 => {
            let k = st.k as usize;
            st.jt1k = tb.t1(1, k);
            st.jt2k = tb.t1(2, k);
            1190
        }
        // 1190: report the illegal data.
        1190 => {
            let k = st.k as usize;
            io.page2(2);
            if st.id == 0 {
                st.id = st.m[0];
            }
            io.emit(&format!(
                "{} 316, ILLEGAL DATA ON BULK DATA CARD {}{}{}                 SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.id, 8),
                iw(st.knt, 7)
            ));
            1230
        }
        // 1210: too many repeats, print "MORE".
        1210 => {
            io.page2(3);
            io.emit(&format!(
                "{}.\n{}MORE\n{}.",
                " ".repeat(31),
                " ".repeat(29),
                " ".repeat(31)
            ));
            1230
        }
        // 1220: no illegal data, reset the repeat counter.
        1220 => {
            if !st.badfor {
                st.jcount = 0;
            }
            1230
        }
        // 1230: any error at all suppresses the card.
        1230 => {
            if !st.badfor && !st.baddat {
                return 1300;
            }
            st.n = 0;
            st.abort = true;
            1340
        }
        // 1300: write the card data to the appropriate output file.
        1300 => {
            let k = st.k as usize;
            if st.n == 0 {
                return 1340;
            }
            tb.t4[k - 1][1] += st.n;
            let mut hit = false;
            for l in 0..40 {
                if st.k == KKL[l] {
                    hit = true;
                    break;
                }
            }
            if hit {
                return 1320;
            }
            1330
        }
        // 1320: a card that is always written.
        1320 => {
            io.write(IFLE[(c.curfil - 1) as usize], &st.i, st.n, 0);
            1340
        }
        // 1330: the normal write.
        1330 => {
            if (c.index != 6 && !st.abort) || c.index == 15 {
                io.write(IFLE[(c.curfil - 1) as usize], &st.i, st.n, 0);
            }
            1340
        }
        // 1340: another entry of the same card?
        1340 => {
            if st.kn == 0 {
                return 680;
            }
            st.kn = 0;
            430
        }
        // 1350: format error.
        1350 => {
            st.badfor = true;
            1360
        }
        // 1360: alternate return from a checker.
        1360 => {
            let k = st.k as usize;
            if !st.badfor {
                return 1370;
            }
            io.page2(2);
            io.emit(&format!(
                "{} 315, FORMAT ERROR ON BULK DATA CARD {}{}{}                 SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.m[0], 8),
                iw(st.knt, 7)
            ));
            st.abort = true;
            1370
        }
        // 1370: illegal data.
        1370 => {
            let k = st.k as usize;
            if !st.baddat {
                return 1380;
            }
            io.page2(2);
            io.emit(&format!(
                "{} 316, ILLEGAL DATA ON BULK DATA CARD {}{}{}                 SORTED CARD COUNT ={}",
                a23(&xm.ufm),
                a4s(tb.t1(1, k)),
                a4s(tb.t1(2, k)),
                iw(st.m[0], 8),
                iw(st.knt, 7)
            ));
            st.abort = true;
            680
        }
        // 1380: end of file on NPTP.
        1380 => {
            if st.iapp == 1 {
                return 1850;
            }
            if st.isubs != 0 {
                return 1850;
            }
            1390
        }
        // 1390: report the unexpected end of file.
        1390 => {
            io.emit(&format!("{} 319, IFP READING EOF ON NPTP.", a25(&xm.sfm)));
            io.page2(2);
            st.abort = true;
            1850
        }
        // 1410: end of file while looking for a card.
        1410 => {
            c.kerror = 1410;
            1440
        }
        // 1420: end of file while reading a continuation.
        1420 => {
            c.kerror = 1420;
            1440
        }
        // 1430: blank card.
        1430 => {
            c.kerror = 1430;
            1440
        }
        // 1440: report the error with the last card.
        1440 => {
            io.page2(6);
            let mut cards = String::new();
            for l in 0..20 {
                cards.push_str(&a4s(c.jr[l]));
            }
            io.emit(&format!(
                "{} 320, IFP ERROR{}\n{}LAST CARD PROCESSED IS -{}- \n{}SORTED CARD COUNT ={}",
                a25(&xm.sfm),
                iw(c.kerror, 5),
                " ".repeat(5),
                cards,
                " ".repeat(5),
                iw(st.knt, 7)
            ));
            st.abort = true;
            1850
        }
        // 1460: end of the bulk data deck.
        1460 => {
            if c.curfil != 0 {
                io.close(IFLE[(c.curfil - 1) as usize], 2);
            }
            1470
        }
        _ => 0,
    }
}

/// Labels 1470..1690 — trailers, and the multi-entry sort pass.
fn region_f(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    _tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    match label {
        // 1470: write an end-of-file marker on every open output file.
        1470 => {
            for l in 1..=NFLS {
                if l == 6 || l == 12 || c.status[l - 1] == 1 {
                    continue;
                }
                c.kfil = IFLE[l - 1];
                if io.open(c.kfil, ibuff, 3) {
                    return 130;
                }
                io.write(IFLE[l - 1], &IEND, 3, 1);
                c.ii[l - 1] += 1;
                io.close(IFLE[l - 1], 1);
            }
            1480
        }
        // 1480: are all the multi-entry cards sorted?
        1480 => {
            for l in 0..40 {
                if st.endara[l] < 0 {
                    return 1490;
                }
            }
            1700
        }
        // 1490: close file 6 and start the sort pass.
        1490 => {
            io.close(IFLE[5], 2);
            c.nnn = 1;
            1500
        }
        // 1500: pick the GEOM2 or the EPT file.
        1500 => {
            if c.nnn == 2 {
                c.ifile = IFLE[1];
                c.inam = [FNM[1][0], FNM[1][1]];
                c.itype = ITYPE2;
                c.jmin = 21;
                c.jmax = 40;
            } else {
                c.ifile = IFLE[7];
                c.inam = [FNM[7][0], FNM[7][1]];
                c.itype = ITYPE1;
                c.jmin = 1;
                c.jmax = 20;
            }
            1510
        }
        // 1510: find an unsorted multi-entry card in this file.
        1510 => {
            for l in c.jmin..=c.jmax {
                if st.endara[(l - 1) as usize] < 0 {
                    c.l = l;
                    return 1530;
                }
            }
            1690
        }
        // 1530: open the scratch file and start copying.
        1530 => {
            c.ileft = c.nopen - st.nparam - 2;
            c.istrt = 2 * st.n1 + st.nparam + 2;
            io.gopen(c.ifile, ibuff, 0);
            c.kfil = IFLE[15];
            if io.open(IFLE[15], &mut ibuff[st.n1 as usize..], 1) {
                return 130;
            }
            io.write(IFLE[15], &c.inam, 2, 1);
            c.index = c.jmin;
            1540
        }
        // 1540: copy one record at a time.
        1540 => {
            let off = (c.istrt - 1) as usize;
            match io.read(c.ifile, &mut ibuff[off..], 3, 0) {
                ReadStatus::Eof => return 1680,
                ReadStatus::Error => return 1670,
                ReadStatus::Normal => {}
            }
            io.write(IFLE[15], &ibuff[off..], 3, 0);
            if c.index > c.jmax {
                return 1560;
            }
            for l in c.jmin..=c.jmax {
                if ibuff[off] == MENTRY[(l - 1) as usize] && st.endara[(l - 1) as usize] < 0 {
                    c.l = l;
                    return 1580;
                }
            }
            1560
        }
        // 1560: skip the rest of the record.
        1560 => {
            let off = (c.istrt - 1) as usize;
            match io.read(c.ifile, &mut ibuff[off..], c.ileft, 0) {
                ReadStatus::Eof => return 1660,
                ReadStatus::Error => return 1570,
                ReadStatus::Normal => {}
            }
            io.write(IFLE[15], &ibuff[off..], c.ileft, 0);
            1560
        }
        // 1570: end of record, back for the next one.
        1570 => {
            let off = (c.istrt - 1) as usize;
            io.write(IFLE[15], &ibuff[off..], c.iflag, 1);
            1540
        }
        // 1580: report the unsorted multi-entry data.
        1580 => {
            c.index += 1;
            io.page2(3);
            let l = c.l as usize;
            io.emit(&format!(
                "{} 334, {}{} MULTI-ENTRY CARD DATA ARE NOT SORTED ON THEIR {}{} IDS.\n{}SUBROUTINE IFP WILL SORT THE DATA.",
                a29(&xm.uim),
                a4s(NENTRY[2 * l - 2]),
                a4s(NENTRY[2 * l - 1]),
                a4s(c.itype[0]),
                a4s(c.itype[1]),
                " ".repeat(5)
            ));
            c.ifail = 0;
            1600
        }
        // 1600: count the records that will not fit in core.
        1600 => {
            let off = (c.istrt - 1) as usize;
            match io.read(c.ifile, &mut ibuff[off..], c.ileft, 0) {
                ReadStatus::Eof => return 1660,
                ReadStatus::Error => return 1610,
                ReadStatus::Normal => {}
            }
            c.ifail += 1;
            1600
        }
        // 1610: not enough core to sort.
        1610 => {
            if c.ifail == 0 {
                return 1630;
            }
            c.nwds = (c.ifail - 1) * c.ileft + c.iflag;
            io.page2(4);
            let l = c.l as usize;
            io.emit(&format!(
                "{} 333, UNABLE TO SORT {}{} MULTI-ENTRY CARD DATA IN SUBROUTINE IFP DUE TO INSUFFICIENT CORE.\n{}ADDITIONAL CORE REQUIRED ={}  WORDS",
                a23(&xm.ufm),
                a4s(NENTRY[2 * l - 2]),
                a4s(NENTRY[2 * l - 1]),
                " ".repeat(5),
                iw(c.nwds, 10)
            ));
            io.mesage(-61, 0, [0, 0]);
            1630
        }
        // 1630: sort the record and check for duplicate ids.
        1630 => {
            c.nwds = 4;
            if c.l == 10 || c.l == 33 {
                c.nwds = 3;
            }
            if c.l == 21 || c.l == 23 {
                c.nwds = 2;
            }
            let off = (c.istrt - 1) as usize;
            io.sort(&mut ibuff[off..], c.iflag, c.nwds);
            io.write(IFLE[15], &ibuff[off..], c.iflag, 1);
            c.irept = -10_000_000;
            c.nidsm1 = c.iflag / c.nwds - 1;
            c.kk = 1;
            1650
        }
        // 1650: scan the sorted record for repeated ids.
        1650 => {
            let off = (c.istrt - 1) as usize;
            while c.kk <= c.nidsm1 {
                let a = off + (c.kk * c.nwds) as usize;
                let b = a - c.nwds as usize;
                c.eid = ibuff[a];
                c.eidm1 = ibuff[b];
                c.kk += 1;
                if c.eid == c.eidm1 {
                    if c.eid == c.irept {
                        continue;
                    }
                    c.irept = c.eid;
                    st.abort = true;
                    io.page2(2);
                    let l = c.l as usize;
                    io.emit(&format!(
                        "{} 335, NON-UNIQUE {}{} ID{} ENCOUNTERED IN {}{} MULTI-ENTRY CARD DATA.",
                        a23(&xm.ufm),
                        a4s(c.itype[0]),
                        a4s(c.itype[1]),
                        iw(c.eid, 9),
                        a4s(NENTRY[2 * l - 2]),
                        a4s(NENTRY[2 * l - 1])
                    ));
                }
            }
            1540
        }
        // 1660: unexpected end of file.
        1660 => {
            io.mesage(-2, c.ifile, NAME);
            st.abort = true;
            0
        }
        // 1670: end of file.
        1670 => {
            io.mesage(-3, c.ifile, NAME);
            st.abort = true;
            0
        }
        // 1680: copy the sorted data back.
        1680 => {
            io.close(c.ifile, 1);
            io.close(IFLE[15], 1);
            c.kfil = IFLE[15];
            if io.open(IFLE[15], ibuff, 0) {
                return 130;
            }
            c.kfil = c.ifile;
            if io.open(c.ifile, &mut ibuff[st.n1 as usize..], 1) {
                return 130;
            }
            let off = (c.istrt - 1) as usize;
            io.cpyfil(IFLE[15], c.ifile, &mut ibuff[off..], c.ileft, c.iflag);
            io.close(IFLE[15], 1);
            io.close(c.ifile, 1);
            1690
        }
        // 1690: next file of the sort pass.
        1690 => {
            c.nnn += 1;
            if c.nnn <= 2 {
                return 1500;
            }
            c.kfil = IFLE[5];
            if io.open(IFLE[5], &mut ibuff[st.n1 as usize..], 3) {
                return 130;
            }
            1700
        }
        _ => 0,
    }
}

/// Labels 1700..2060 — trailers, PARAM cards, cross-file checks, diagnostics.
fn region_g(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    match label {
        // 1700: write the trailer of every output file.
        1700 => {
            for j in 1..=NFLS {
                if j == 6 || j == 12 {
                    continue;
                }
                for l in 2..=7 {
                    c.itrl[l - 1] = 0;
                }
                c.itrl[0] = IFLE[j - 1];
                if c.ii[j - 1] > 2 && !st.abort {
                    for l in 1..=NCDS {
                        if tb.t3(1, l) != j as i32 || tb.t4(2, l) <= 0 {
                            continue;
                        }
                        let kt721 = andf(tb.t7(2, l), 511);
                        let k1 = (kt721 - 1) / 16 + 2;
                        let k2 = kt721 - (k1 - 2) * 16 + 16;
                        c.itrl[(k1 - 1) as usize] =
                            orf(c.itrl[(k1 - 1) as usize], two(k2 as usize));
                    }
                }
                io.wrttrl(&c.itrl);
            }
            1750
        }
        // 1750: write the PARAM cards on NPTP.
        1750 => {
            c.kfil = IFLE[15];
            io.ifppar(st, tb);
            if st.nparam <= 0 || st.abort {
                return 1850;
            }
            if io.open(c.kfil, ibuff, 1) {
                return 130;
            }
            c.itrl[0] = c.kfil;
            c.itrl[1] = st.nparam;
            io.wrttrl(&c.itrl);
            io.write(c.kfil, &FNM[5], 2, 1);
            let off = (2 * st.n1) as usize;
            io.write(c.kfil, &ibuff[off..], st.nparam, 1);
            c.ipm = 1;
            c.ipn = 2 * st.n1 + c.ipm;
            1840
        }
        // 1800: check the PARAM names for duplicates.
        1800 => {
            c.ipn = 2 * st.n1 + c.ipm;
            c.nm[0] = ibuff[(c.ipn - 1) as usize];
            c.nm[1] = ibuff[c.ipn as usize];
            c.jpm = 1;
            1810
        }
        // 1810: compare against every later PARAM.
        1810 => {
            c.jpn = 2 * st.n1 + c.jpm;
            if c.nm[0] != ibuff[(c.jpn - 1) as usize] || c.nm[1] != ibuff[c.jpn as usize] {
                return 1830;
            }
            io.page2(2);
            io.emit(&format!(
                "{} 321, NON-UNIQUE PARAM NAME - {}{}-",
                a23(&xm.ufm),
                a4s(c.nm[0]),
                a4s(c.nm[1])
            ));
            st.abort = true;
            1830
        }
        // 1830: advance the inner PARAM pointer.
        1830 => {
            c.jpm += 4;
            let w = ibuff[(c.jpn + 1) as usize];
            if w > 2 {
                c.jpm += 1;
            }
            if w > 5 {
                c.jpm += 2;
            }
            if c.jpm < c.ipm {
                return 1810;
            }
            1840
        }
        // 1840: advance the outer PARAM pointer.
        1840 => {
            c.ipm += 4;
            let w = ibuff[(c.ipn + 1) as usize];
            if w > 2 {
                c.ipm += 1;
            }
            if w > 5 {
                c.ipm += 2;
            }
            if c.ipm < st.nparam {
                return 1800;
            }
            io.eof(c.kfil);
            io.close(c.kfil, 1);
            1850
        }
        _ => 0,
    }
}

/// Labels 1850..2060 — property/material/coordinate checks and the DIAG 27 dump.
fn region_h(
    io: &mut (impl IfpIo + IfpEmit),
    st: &mut IfpState,
    tb: &mut IfpTables,
    xm: &Xmssg,
    ibuff: &mut [i32],
    c: &mut Ctx,
    label: i32,
) -> i32 {
    match label {
        // 1850: close file 6 and check the EPT/GEOM2 property ids.
        1850 => {
            io.close(IFLE[5], 1);
            c.jj1 = io.sswtch(34);
            if c.jj1 == 1 {
                return 1900;
            }
            c.kfil = IFLE[1];
            c.itrl[0] = c.kfil;
            io.rdtrl(&mut c.itrl);
            c.j = (c.itrl[1] + c.itrl[2] + c.itrl[3] + c.itrl[4] + c.itrl[5] + c.itrl[6]) as usize;
            c.jj1 = 1;
            if c.itrl[0] < 0 || c.j == 0 {
                return 1860;
            }
            c.jj1 = 0;
            if io.open(c.kfil, ibuff, 0) {
                return 130;
            }
            1860
        }
        // 1860: check the property ids against the GEOM2 elements.
        1860 => {
            c.kfil = IFLE[7];
            c.itrl[0] = c.kfil;
            io.rdtrl(&mut c.itrl);
            c.j = (c.itrl[1] + c.itrl[2] + c.itrl[3] + c.itrl[4] + c.itrl[5] + c.itrl[6]) as usize;
            if c.itrl[0] < 0 || c.j == 0 {
                return 1880;
            }
            if io.open(c.kfil, &mut ibuff[st.n1 as usize..], 0) {
                return 130;
            }
            c.jj = st.n1 * 2 + 1;
            let off = (c.jj - 1) as usize;
            io.pidck(IFLE[1], c.kfil, &mut c.jj1, &mut ibuff[off..]);
            io.close(c.kfil, 1);
            if c.jj1 < 0 {
                return 1880;
            }
            if c.jj1 == 0 {
                return 1870;
            }
            1890
        }
        // 1870: check the material ids against the property cards.
        1870 => {
            if ibuff[(c.jj - 1) as usize] == 0 {
                return 1880;
            }
            c.jj1 = c.jj + ibuff[(c.jj - 1) as usize] + 1;
            c.kfil = IFLE[2];
            c.itrl[0] = c.kfil;
            io.rdtrl(&mut c.itrl);
            c.j = (c.itrl[1] + c.itrl[2] + c.itrl[3] + c.itrl[4] + c.itrl[5] + c.itrl[6]) as usize;
            ibuff[(c.jj1 - 1) as usize] = 1;
            if c.itrl[0] < 0 || c.j == 0 {
                ibuff[(c.jj1 - 1) as usize] = 0;
            }
            if ibuff[(c.jj1 - 1) as usize] == 1 && io.open(c.kfil, &mut ibuff[st.n1 as usize..], 0) {
                return 130;
            }
            io.matck(
                c.kfil,
                IFLE[1],
                ibuff,
                (c.jj - 1) as usize,
                (c.jj1 - 1) as usize,
            );
            if ibuff[(c.jj1 - 1) as usize] != 0 {
                io.close(c.kfil, 1);
            }
            1880
        }
        // 1880: close the EPT file.
        1880 => {
            io.close(IFLE[1], 1);
            1890
        }
        // 1890: check the coordinate ids.
        1890 => {
            c.jj = c.nopen + st.n1 - 2;
            io.cidck(ibuff, (st.n1 + 1) as usize, c.jj);
            1900
        }
        // 1900: check the axisymmetric data.
        1900 => {
            if st.iax {
                st.axiccc = 1;
            }
            st.axifcc = st.iaxf;
            if st.axiccc <= 0 || st.axifcc <= 0 {
                return 1920;
            }
            st.axiccc = 0;
            st.axifcc = 0;
            st.abort = true;
            io.page2(2);
            io.emit(&format!(
                "{} 337, BOTH AXIC AND AXIF CARDS USED IN BULK DATA.",
                a23(&xm.ufm)
            ));
            1980
        }
        // 1920: AXIC present but not requested.
        1920 => {
            if st.axiccc <= 0 {
                return 1950;
            }
            if c.iaxic > 0 {
                return 1980;
            }
            st.axiccc = 0;
            1930
        }
        // 1930: report the missing axisymmetric card.
        1930 => {
            if st.iumfed != 0 {
                return 1980;
            }
            st.abort = true;
            io.page2(2);
            io.emit(&format!(
                "{} 338, AXISYMMETRIC CARD REQUIRED IN CASE CONTROL",
                a23(&xm.ufm)
            ));
            1980
        }
        // 1950: AXIF present but not requested.
        1950 => {
            if st.axifcc <= 0 {
                return 1960;
            }
            if c.iaxif > 0 || st.axifcc == 2 {
                return 1980;
            }
            st.axifcc = 0;
            1930
        }
        // 1960: axisymmetric card in the case control deck.
        1960 => {
            if c.iaxic <= 0 && c.iaxif <= 0 {
                return 1980;
            }
            st.axiccc = 0;
            st.axifcc = 0;
            if st.iumfed != 0 {
                return 1980;
            }
            st.abort = true;
            io.page2(2);
            io.emit(&format!(
                "{} 339, ILLEGAL USE OF AXISYMMETRIC CARD IN CASE CONTROL DECK.",
                a23(&xm.ufm)
            ));
            1980
        }
        // 1980: restart flags based on the bulk data.
        1980 => {
            if st.iapp >= 0 {
                return 1990;
            }
            c.mn = st.lbd + 1;
            if tb.t4(2, 91) + tb.t4(2, 102) + tb.t4(2, 189) == 0 {
                return 1990;
            }
            let none = andf(st.ib[0], two(28)) == 0
                && andf(st.ib[4], two(32)) == 0
                && andf(st.ib[3], two(6)) == 0
                && andf(st.ib[2], two(32)) == 0
                && andf(st.ib[3], two(2)) == 0
                && andf(st.ib[3], two(3)) == 0
                && andf(st.ib[3], two(4)) == 0;
            if none {
                return 1990;
            }
            let m = (c.mn - 1) as usize;
            st.ib[m] = orf(st.ib[m], two(19));
            1990
        }
        // 1990: the DIAG 27 table dump.
        1990 => {
            io.conmsg(IFPNA2, 2, 0);
            c.l27 = io.sswtch(27);
            if c.l27 == 0 {
                return 2060;
            }
            io.page1();
            st.line += 8;
            io.emit(DIAG27_HEADER);
            2000
        }
        // 2000: dump one card-name row.
        2000 => {
            for j in 1..=NCDSMX {
                let id = tb.t3(1, j);
                let (lf, lm) = if id <= 0 {
                    (BLANK, BLANK)
                } else {
                    (FNM[(id - 1) as usize][0], FNM[(id - 1) as usize][1])
                };
                // `N`, `K`, `KX`, `KY` and `ID` live in `/IFPDTA/`, so the
                // dump leaves the last row's values behind for the caller.
                st.id = id;
                st.n = j as i32;
                st.k = st.n / 90 + 1.min(st.n % 90);
                st.n -= 90 * (st.k - 1);
                st.kx = st.n / 30 + 1.min(st.n % 30);
                st.n -= 30 * (st.kx - 1);
                st.ky = st.n / 6 + 1.min(st.n % 6);
                let l = st.n - 6 * (st.ky - 1);
                let (k, kx, ky) = (st.k, st.kx, st.ky);
                if io.eject(1) != 0 {
                    io.emit(DIAG27_HEADER);
                    st.line += 8;
                }
                st.line += 1;
                io.emit(&format!(
                    " {} {}{}{} ({}{}){}{}{}{}{}{}{}{}{}                {}{}{}{}    {}",
                    iw(j as i32, 4),
                    a4s(tb.t1(1, j)),
                    a4s(tb.t1(2, j)),
                    iw(tb.t3(1, j), 4),
                    a4s(lf),
                    a4s(lm),
                    iw(tb.t3(2, j), 3),
                    iw(tb.t4(1, j), 5),
                    iw(tb.t4(2, j), 4),
                    iw(tb.t5(1, j), 4),
                    iw(tb.t5(2, j), 4),
                    iw(tb.t6(1, j), 6),
                    iw(tb.t6(2, j), 3),
                    iw(tb.t7(1, j), 7),
                    iw(tb.t7(2, j), 8),
                    iw(k, 1),
                    iw(kx, 1),
                    a1(OOO[(ky - 1) as usize]),
                    iw(l, 1),
                    iw(0, 2)
                ));
            }
            2060
        }
        // 2060: return.
        2060 => 0,
        _ => 0,
    }
}

/// `A1` — the first character of a `4H` word.
#[inline]
fn a1(v: i32) -> String {
    a4s(v).chars().next().map(String::from).unwrap_or_default()
}

/// The `FORMAT (2000)` header of the `DIAG 27` table dump.
const DIAG27_HEADER: &str = concat!(
    "0DIAG 27 DUMP OF IFP TABLES AFTER IFP PROCESSING\n",
    "0      IFX1BD         IFX2BD       IFX3BD  IFX4BD   IFX5BD      IFX6BD\n",
    "      --------  -----------------  ------  ------  --------  ------------\n",
    "  (A)   (B)     (C)   (D)     (E)  (N)     (F)(G)   (H) (I)   (J)     (K)    (L)   (M)    (O)   FLAG\n",
    "0"
);

#[cfg(test)]
mod tests {
    use super::*;

    /// `4Hxxxx` — pack four characters into an `INTEGER` word.
    #[inline]
    fn h4(s: &[u8; 4]) -> i32 {
        i32::from_le_bytes(*s)
    }

    /// The deterministic stand-in for every external `IFP` calls.
    ///
    /// It mirrors `parity/drivers/ifp.f` line for line: each method prints the
    /// same fixed-format record the Fortran stub prints, so the concatenated
    /// output can be compared with `parity/golden/ifp.txt` byte for byte.
    struct TestIo {
        out: String,
        korszv: i32,
        openf: i32,
        readm: i32,
        ss34: i32,
        ss27: i32,
        ss42: i32,
        ejectv: i32,
        nread: i32,
    }

    impl TestIo {
        fn new() -> Self {
            Self {
                out: String::new(),
                korszv: 2000,
                openf: 0,
                readm: 1,
                ss34: 1,
                ss27: 0,
                ss42: 0,
                ejectv: 0,
                nread: 0,
            }
        }
    }

    impl IfpEmit for TestIo {
        fn emit(&mut self, s: &str) {
            self.out.push_str(s);
            self.out.push('\n');
        }
    }

    impl IfpIo for TestIo {
        fn cifsdd(&mut self) {
            self.emit("CIFSDD");
        }

        fn conmsg(&mut self, name: [i32; 2], code: i32, flag: i32) {
            self.emit(&format!(
                "CONMSG {}{} {:>2} {:>2}",
                a4s(name[0]),
                a4s(name[1]),
                code,
                flag
            ));
        }

        fn page1(&mut self) {
            self.emit("PAGE1");
        }

        fn page2(&mut self, n: i32) {
            self.emit(&format!("PAGE2 {:>2}", n));
        }

        fn sswtch(&mut self, n: i32) -> i32 {
            let l = match n {
                42 => self.ss42,
                34 => self.ss34,
                27 => self.ss27,
                _ => 0,
            };
            self.emit(&format!("SSWTCH {:>2} {:>2}", n, l));
            l
        }

        fn eject(&mut self, _n: i32) -> i32 {
            self.ejectv
        }

        fn read(&mut self, file: i32, buf: &mut [i32], n: i32, flag: i32) -> ReadStatus {
            self.nread += 1;
            self.emit(&format!(
                "READ {:>12} {:>3} {:>2} {:>3}",
                file, n, flag, self.nread
            ));
            if self.readm == 0 {
                return ReadStatus::Eof;
            }
            if self.readm == 2 {
                buf[0] = h4(b"JUNK");
                buf[1] = h4(b"JUNK");
                return ReadStatus::Normal;
            }
            if self.nread > 1 {
                return ReadStatus::Eof;
            }
            buf[0] = h4(b"BULK");
            buf[1] = h4(b"DATA");
            ReadStatus::Normal
        }

        fn rcard(&mut self, m1: &mut [i32; 100], m1f: &mut [i32; 100], nw: &mut i32, jr: &[i32; 20]) {
            for v in m1.iter_mut() {
                *v = 0;
            }
            for v in m1f.iter_mut() {
                *v = 0;
            }
            m1[0] = jr[0];
            m1[1] = jr[1];
            m1[2] = jr[2];
            *nw = 3;
            self.emit(&format!(
                "RCARD {}{}{} {:>3}",
                a4s(m1[0]),
                a4s(m1[1]),
                a4s(m1[2]),
                *nw
            ));
        }

        fn rcard2(&mut self, m1: &mut [i32; 100], m1f: &mut [i32; 100], nw: &mut i32, jr: &[i32; 20]) {
            self.rcard(m1, m1f, nw, jr);
        }

        fn write(&mut self, file: i32, _buf: &[i32], n: i32, flag: i32) {
            self.emit(&format!("WRITE {:>12} {:>3} {:>2}", file, n, flag));
        }

        fn open(&mut self, file: i32, _buf: &mut [i32], status: i32) -> bool {
            self.emit(&format!("OPEN {:>12} {:>3}", file, status));
            self.openf == 1
        }

        fn close(&mut self, file: i32, mode: i32) {
            self.emit(&format!("CLOSE {:>12} {:>2}", file, mode));
        }

        fn bckrec(&mut self, file: i32) {
            self.emit(&format!("BCKREC {:>12}", file));
        }

        fn ifpmdc(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) {
            self.emit("IFPMDC");
        }

        fn ifs1p(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) -> IfsReturn {
            self.emit("IFS1P");
            IfsReturn::Normal
        }

        fn ifs2p(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) -> IfsReturn {
            self.emit("IFS2P");
            IfsReturn::Normal
        }

        fn ifs3p(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) -> IfsReturn {
            self.emit("IFS3P");
            IfsReturn::Normal
        }

        fn ifs4p(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) -> IfsReturn {
            self.emit("IFS4P");
            IfsReturn::Normal
        }

        fn ifs5p(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) -> IfsReturn {
            self.emit("IFS5P");
            IfsReturn::Normal
        }

        fn ifppar(&mut self, _st: &mut IfpState, _tb: &mut IfpTables) {
            self.emit("IFPPAR");
        }

        fn wrttrl(&mut self, itrl: &[i32; 7]) {
            let mut s = String::from("WRTTRL");
            for v in itrl.iter() {
                s.push_str(&format!("{:>6}", v));
            }
            self.emit(&s);
        }

        fn rdtrl(&mut self, itrl: &mut [i32; 7]) {
            for v in itrl.iter_mut() {
                *v = 0;
            }
            self.emit("RDTRL");
        }

        fn gopen(&mut self, file: i32, _buf: &mut [i32], mode: i32) {
            self.emit(&format!("GOPEN {:>12} {:>2}", file, mode));
        }

        fn sort(&mut self, _buf: &mut [i32], n: i32, nwds: i32) {
            self.emit(&format!("SORT {:>4} {:>2} {:>4}", nwds, 1, n));
        }

        fn mesage(&mut self, code: i32, file: i32, name: [i32; 2]) {
            self.emit(&format!(
                "MESAGE {:>4} {:>12} {}{}",
                code,
                file,
                a4s(name[0]),
                a4s(name[1])
            ));
        }

        fn eof(&mut self, file: i32) {
            self.emit(&format!("EOF {:>12}", file));
        }

        fn pidck(&mut self, pfile: i32, geom2: i32, nopid: &mut i32, _buf: &mut [i32]) {
            self.emit(&format!("PIDCK {:>12} {:>12} {:>12}", pfile, geom2, *nopid));
        }

        fn matck(&mut self, mfile: i32, pfile: i32, buf: &mut [i32], jj: usize, jj1: usize) {
            self.emit(&format!(
                "MATCK {:>12} {:>12} {:>12}",
                mfile, pfile, buf[jj1 - 1]
            ));
            let _ = jj;
        }

        fn cidck(&mut self, _buf: &mut [i32], _off: usize, nopen: i32) {
            self.emit(&format!("CIDCK {:>12}", nopen));
        }

        fn skpfil(&mut self, file: i32, n: i32) {
            self.emit(&format!("SKPFIL {:>12} {:>2}", file, n));
        }

        fn ifppvc(&mut self, ipvs: &mut i32, _jr: &[i32; 20]) -> bool {
            self.emit(&format!("IFPPVC {:>12}", *ipvs));
            false
        }

        fn cpyfil(&mut self, from: i32, to: i32, _buf: &mut [i32], n: i32, flag: i32) {
            self.emit(&format!(
                "CPYFIL {:>12}{:>12}{:>12}{:>12}",
                from, to, n, flag
            ));
        }
    }

    /// Put every `COMMON` word `IFP` reads back to the fixed base state of
    /// `SUBROUTINE RESET` in the driver.
    fn reset() -> (IfpState, IfpTables, Vec<i32>) {
        let mut st = IfpState::default();
        st.n1 = 10;
        st.nout = 6;
        st.abort = false;
        st.iapp = 0;
        st.axiccc = 0;
        st.axifcc = 0;
        st.isubs = 0;
        st.lbd = 0;
        st.lcc = 0;
        st.ib = [0; 18];
        st.endara = [0; 40];
        let tb = IfpTables::default();
        let ibuff = vec![0i32; 2000];
        (st, tb, ibuff)
    }

    /// `SUBROUTINE FILLTB` — a small fixed slice of the card table.
    fn filltb(tb: &mut IfpTables) {
        for j in 0..NCDS {
            tb.t1[j] = [h4(b"    "), h4(b"    ")];
        }
        tb.ncds = 3;
        tb.t1[0] = [h4(b"GRID"), h4(b"    ")];
        tb.t3[0] = [1, 1];
        tb.t4[0] = [0, 0];
        tb.t5[0] = [3, 9];
        tb.t6[0] = [1, 1];
        tb.t7[0] = [1, 1];
        tb.t1[1] = [h4(b"CONM"), h4(b"2   ")];
        tb.t3[1] = [2, 0];
        tb.t4[1] = [1, 0];
        tb.t5[1] = [2, 4];
        tb.t6[1] = [2, 0];
        tb.t7[1] = [2, 2];
        tb.t1[2] = [h4(b"MAT1"), h4(b"    ")];
        tb.t3[2] = [3, 1];
        tb.t4[2] = [0, 1];
        tb.t5[2] = [1, 8];
        tb.t6[2] = [3, 1];
        tb.t7[2] = [3, 3];
    }

    /// The `STATE` record of the driver: the 31 words it reports.
    fn state_line(st: &IfpState, io: &TestIo) -> String {
        let is: [i32; 31] = [
            st.abort as i32,
            st.iax as i32,
            st.nax,
            st.iaxf,
            st.naxf,
            st.lharm as i32,
            st.kn,
            st.nparam,
            st.nopen,
            st.knt,
            st.baddat as i32,
            st.badfor as i32,
            st.kslot1,
            st.kslot2,
            st.kslot3,
            st.kslot4,
            st.kslot5,
            st.ib[0],
            st.ib[1],
            st.ib[2],
            st.ib[3],
            st.ib[4],
            st.id,
            st.n,
            st.k,
            st.kx,
            st.ky,
            st.m[0],
            st.m[1],
            st.m[2],
            io.nread,
        ];
        let mut s = String::from("STATE ");
        for v in is.iter() {
            s.push_str(&format!("{:>12}", v));
        }
        s
    }

    /// Drive `IFP` through the eleven cases of `parity/drivers/ifp.f` and
    /// compare the captured output with the Fortran golden byte for byte.
    #[test]
    fn ifp_matches_fortran_golden() {
        let xm = Xmssg {
            ufm: "USER FATAL MESSAGE  ".to_string(),
            uwm: "USER WARNING MESSAGE    ".to_string(),
            uim: "USER INFORMATION MESSAGE  ".to_string(),
            sfm: "SYSTEM FATAL MESSAGE     ".to_string(),
        };
        let mut out = String::new();

        for j in 1..=11 {
            let (mut st, mut tb, mut ibuff) = reset();
            let mut io = TestIo::new();
            match j {
                1 => io.korszv = 10,
                2 => io.openf = 1,
                3 => io.readm = 0,
                4 => io.readm = 2,
                5 => {
                    st.iax = true;
                    st.axiccc = 1;
                }
                6 => st.iax = true,
                7 => st.axifcc = 1,
                8 => {
                    st.iax = true;
                    st.axifcc = 1;
                }
                9 => {
                    st.iapp = -1;
                    tb.t4[90] = [0, 1];
                    st.ib[0] = two(28);
                }
                10 => {
                    st.iapp = -1;
                    tb.t4[90] = [0, 1];
                }
                11 => {
                    io.ss27 = 1;
                    filltb(&mut tb);
                }
                _ => {}
            }
            // `KORSZ(IBUFF)` is the driver's `KORSZV`; `IFP` derives `NOPEN`
            // from the length of the buffer it is handed.
            ibuff.truncate(io.korszv as usize);
            out.push_str(&format!("CASE {:>2}\n", j));
            ifp(&mut io, &mut st, &mut tb, &xm, &mut ibuff);
            out.push_str(&io.out);
            out.push_str(&state_line(&st, &io));
            out.push('\n');
        }

        let golden = include_str!("../../../../parity/golden/ifp.txt");
        assert_eq!(out, golden, "IFP output diverges from the Fortran golden");
    }
}
