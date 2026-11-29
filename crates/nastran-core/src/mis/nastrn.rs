//! Port of `mds/nastrn.f` — the NASTRAN main program.
//!
//! The Fortran source is:
//!
//! ```text
//!       PROGRAM NASTRN
//!       CHARACTER*80    VALUE
//!       CHARACTER*5     TMP
//!       INTEGER         SPERLK
//!       REAL            SYSTM(94)
//!       COMMON / LSTADD / LASTAD
//!       COMMON / SYSTEM / ISYSTM(94),SPERLK
//!       COMMON / SOFDSN / SDSN(10)
//!       COMMON / LOGOUT / LOUT
//!       COMMON / RESDIC / IRDICT, IROPEN
//!       COMMON / ZZZZZZ / IZ(14000000)
//!       COMMON / DBM    / IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP
//!      &,                 NBLOCK, LENALC, IOCODE, IFILEX, NAME,   MAXALC
//!      &,                 MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR
//!      &,                 NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC
//!       INCLUDE 'NASNAMES.COM'
//!       CHARACTER*80    SDSN
//!       EQUIVALENCE    ( ISYSTM, SYSTM )
//!       LENOPC = 14000000
//!       ISYSTM(18) = 0
//!       CALL SECOND (SYSTM(18))
//!       CALL WALTIM (ISYSTM(32))
//!       LEN = 80
//!       VALUE = ' '
//!       CALL BTSTRP
//!       CALL GETENV ( 'DBMEM', VALUE )
//!       READ ( VALUE, * ) IDBLEN
//!       CALL GETENV ( 'OCMEM', VALUE )
//!       READ ( VALUE, * ) IOCMEM
//!       IF ( IOCMEM .LE. LENOPC ) GO TO 10
//!       PRINT *,' LARGEST VALUE FOR OPEN CORE ALLOWED IS:',LENOPC
//!       CALL MESAGE ( -61, 0, 0 )
//! 10    IF ( IDBLEN .NE. 0 ) IDBLEN = LENOPC - IOCMEM
//!       LASTAD = LOCFX( IZ( IOCMEM ) )
//!       IF ( IDBLEN .NE. 0 ) IDBADR = LOCFX( IZ( IOCMEM+1 ) )
//!       LENOPC = IOCMEM
//!       CALL DBMINT
//!       LOUT   = 3
//!       IRDICT = 4
//!       SPERLK = 1
//!       ISYSTM(11) = 1
//!       VALUE = ' '
//!       CALL GETENV ( 'RFDIR',  RFDIR  )
//!       VALUE = ' '
//!       CALL GETENV ( 'DIRCTY', DIRTRY )
//!       LEN = INDEX( DIRTRY, ' ' ) - 1
//!       DO 20 I = 1, 90
//!       IF ( I .LE. 9 ) WRITE ( TMP, 901 ) I
//!       IF ( I .GT. 9 ) WRITE ( TMP, 902 ) I
//! 901   FORMAT('scr',I1)
//! 902   FORMAT('scr',I2)
//!       DSNAMES( I ) = DIRTRY(1:LEN)//'/'//TMP
//! 20    CONTINUE
//!       CALL GETENV ( 'LOGNM', LOG )
//!       DSNAMES(3) = LOG
//!       ... (OPTPNM, NPTPNM, FTN11..FTN21, PLTNM, DICTNM, PUNCHNM)
//!       CALL GETENV ( 'SOF1', VALUE )
//!       SDSN(1) = VALUE
//!       ... (SOF2..SOF10)
//!       OPEN (  3, FILE=DSNAMES(3) ,STATUS='UNKNOWN')
//!       IF ( DSNAMES(11) .NE. 'none' )
//!      & OPEN ( 11, FILE=DSNAMES(11),STATUS='UNKNOWN')
//!       IF ( DSNAMES(12) .NE. 'none' )
//!      & OPEN ( 12, FILE=DSNAMES(12),STATUS='UNKNOWN')
//!       IF ( DSNAMES(10) .NE. 'none' )
//!      & OPEN ( 10, FILE=DSNAMES(10),STATUS='UNKNOWN')
//!       IF ( DSNAMES(4) .NE. 'none' )
//!      & OPEN ( 4, FILE=DSNAMES(4),STATUS='UNKNOWN')
//!       IF ( DSNAMES(1) .NE. 'none' )
//!      & OPEN ( 1, FILE=DSNAMES(1),STATUS='UNKNOWN')
//!       CALL XSEM00
//!       STOP
//!       END
//! ```
//!
//! # Shape of the port
//!
//! `NASTRN` is a main program, not a subroutine, so the port is a state
//! object plus one `run` method rather than a free function. [`Nastrn`] holds
//! every common block the routine touches, with the Fortran names kept as the
//! field names so the transcription can be checked line by line.
//!
//! The routines `NASTRN` calls out to are separate modules and are not part of
//! this ticket. They are modelled as the [`Host`] trait and supplied by the
//! caller: `SECOND`, `WALTIM`, `GETENV`, `BTSTRP`, `DBMINT`, `XSEM00`,
//! `MESAGE`, `LOCFX` and the `OPEN` statements.
//!
//! # `EQUIVALENCE ( ISYSTM, SYSTM )`
//!
//! `ISYSTM(18)` is zeroed and then handed to `SECOND` through the `REAL` view
//! `SYSTM(18)`. The port keeps the single `i32` word and moves the `f32`
//! through [`f32::to_bits`] / [`f32::from_bits`], which is exactly what the
//! equivalence does on the pinned baseline.
//!
//! # `DSNAMES(90)`
//!
//! `COMMON /DSNAME/ DSNAMES(89)` is declared with 89 words but the `DO 20`
//! loop runs to 90, so the last write lands one word past the end of the
//! block. The port keeps a 90th slot ([`DSNAMES_SLOTS`]) so that overflow is
//! deterministic and visible instead of corrupting whatever the linker put
//! next; `parity/drivers/nastrn.f` does the same with a guard word.
//!
//! # `PRINT *`
//!
//! The one list-directed write is reproduced with the pinned baseline's
//! list-directed integer layout: a blank separator, then the value
//! right-justified in 11 columns.
//!
//! The Fortran remains the oracle; `parity/golden/nastrn.txt` is captured from
//! `parity/drivers/nastrn.f` built against the pinned baseline.

/// `LENOPC = 14000000` — the open core size the routine starts from.
pub const LENOPC_INITIAL: i32 = 14_000_000;

/// `COMMON /ZZZZZZ/ IZ(14000000)` as declared.
pub const IZ_LEN: usize = 14_000_000;

/// Words the shared `/ZZZZZZ/` block carries past `NASTRN`'s declaration.
///
/// `NASTRN` addresses `IZ( IOCMEM+1 )`, which is `IZ(14000001)` when the open
/// core is the full 14,000,000 words, so the block really is longer than the
/// declaration says. `parity/drivers/nastrn.f` declares `IZ(14000010)` for the
/// same reason; the port keeps the same ten guard words.
pub const IZ_GUARD: usize = 10;

/// `COMMON /SYSTEM/ ISYSTM(94)`.
pub const ISYSTM_LEN: usize = 94;

/// `COMMON /SOFDSN/ SDSN(10)`.
pub const SDSN_LEN: usize = 10;

/// `COMMON /DSNAME/ DSNAMES(89)` as declared.
pub const DSNAMES_DECLARED: usize = 89;

/// Slots kept for `DSNAMES`: the 89 declared words plus the one the `DO 20`
/// loop writes past the end.
pub const DSNAMES_SLOTS: usize = 90;

/// `CHARACTER*80` — the width of `VALUE`, `SDSN` and `DSNAMES`.
pub const CHAR80: usize = 80;

/// `CHARACTER*72` — the width of the `/DOSNAM/` names.
pub const CHAR72: usize = 72;

/// `CHARACTER*5` — the width of `TMP`.
pub const CHAR5: usize = 5;

/// The machine dependent routines and the file system that `NASTRN` calls.
///
/// Every method is one Fortran call site, in the order the routine reaches
/// them. The real implementations are other modules and are not part of this
/// ticket.
pub trait Host {
    /// `CALL SECOND (SYSTM(18))` — starting CPU time in seconds.
    fn second(&mut self) -> f32;

    /// `CALL WALTIM (ISYSTM(32))` — starting wall clock time.
    fn waltim(&mut self) -> i32;

    /// `CALL GETENV ( NAME, VALUE )`.
    ///
    /// `None` means the variable is not set, in which case the Fortran
    /// intrinsic leaves `VALUE` untouched and so does the port.
    fn getenv(&mut self, name: &str) -> Option<String>;

    /// `CALL BTSTRP`.
    fn btstrp(&mut self);

    /// `CALL DBMINT`.
    fn dbmint(&mut self);

    /// `CALL XSEM00`.
    fn xsem00(&mut self);

    /// `CALL MESAGE ( NO, PARM, NAME )`.
    ///
    /// `NASTRN` calls `MESAGE ( -61, 0, 0 )`, so the dummy array `NAME(2)`
    /// receives one word and only `NAME(1)` is defined. The port passes that
    /// one word.
    fn mesage(&mut self, no: i32, parm: i32, name: i32);

    /// `LOCFX( I )` — the address of a word of `IZ`.
    fn locfx(&mut self, i: i32) -> i32;

    /// `OPEN ( UNIT, FILE=NAME, STATUS='UNKNOWN' )`.
    fn open(&mut self, unit: i32, file: &str);

    /// `PRINT *` — a list-directed write to unit 6.
    ///
    /// `NASTRN` has exactly one, the open core size message, and it must land
    /// in the output stream in call order, so it goes through the host rather
    /// than straight to stdout.
    fn print(&mut self, text: &str);
}
/// `COMMON /DBM/` — the data base manager block.
///
/// `NASTRN` writes `IDBLEN`, `IDBADR` and `LENOPC`; the rest is carried so the
/// block keeps its Fortran layout for the modules that share it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dbm {
    pub idbbas: i32,
    pub idbfre: i32,
    pub idbdir: i32,
    pub indbas: i32,
    pub indclr: i32,
    pub indcbp: i32,
    pub nblock: i32,
    pub lenalc: i32,
    pub iocode: i32,
    pub ifilex: i32,
    pub name: i32,
    pub maxalc: i32,
    pub maxblk: i32,
    pub maxdsk: i32,
    pub idblen: i32,
    pub idbadr: i32,
    pub ibasbf: i32,
    pub inddir: i32,
    pub numopn: i32,
    pub numcls: i32,
    pub numwri: i32,
    pub numrea: i32,
    pub lenopc: i32,
}

/// `COMMON /DOSNAM/` — the fourteen `CHARACTER*72` data set names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dosnam {
    pub dirtry: String,
    pub rfdir: String,
    pub input: String,
    pub output: String,
    pub log: String,
    pub punch: String,
    pub plot: String,
    pub nptp: String,
    pub dic: String,
    pub optp: String,
    pub rdic: String,
    pub in12: String,
    pub out11: String,
    pub inp1: String,
    pub inp2: String,
}

impl Default for Dosnam {
    fn default() -> Self {
        let blank = " ".repeat(CHAR72);
        Dosnam {
            dirtry: blank.clone(),
            rfdir: blank.clone(),
            input: blank.clone(),
            output: blank.clone(),
            log: blank.clone(),
            punch: blank.clone(),
            plot: blank.clone(),
            nptp: blank.clone(),
            dic: blank.clone(),
            optp: blank.clone(),
            rdic: blank.clone(),
            in12: blank.clone(),
            out11: blank.clone(),
            inp1: blank.clone(),
            inp2: blank,
        }
    }
}

/// The state `NASTRN` owns: one field per common block word it touches.
#[derive(Clone, Debug)]
pub struct Nastrn {
    /// `COMMON /LSTADD/ LASTAD`.
    pub lastad: i32,
    /// `COMMON /SYSTEM/ ISYSTM(94)`.
    pub isystm: [i32; ISYSTM_LEN],
    /// `COMMON /SYSTEM/ SPERLK`.
    pub sperlk: i32,
    /// `COMMON /SOFDSN/ SDSN(10)`.
    pub sdsn: [String; SDSN_LEN],
    /// `COMMON /LOGOUT/ LOUT`.
    pub lout: i32,
    /// `COMMON /RESDIC/ IRDICT`.
    pub irdict: i32,
    /// `COMMON /RESDIC/ IROPEN`.
    pub iropen: i32,
    /// `COMMON /ZZZZZZ/ IZ(14000000)`.
    pub iz: Vec<i32>,
    /// `COMMON /DBM/`.
    pub dbm: Dbm,
    /// `COMMON /DOSNAM/`.
    pub dosnam: Dosnam,
    /// `COMMON /DSNAME/ DSNAMES(89)` plus the overflow word.
    pub dsnames: Vec<String>,
}

impl Default for Nastrn {
    fn default() -> Self {
        Nastrn::new()
    }
}

impl Nastrn {
    /// A zeroed data base, blank names, and the open core the routine starts
    /// from.
    pub fn new() -> Self {
        Nastrn {
            lastad: 0,
            isystm: [0; ISYSTM_LEN],
            sperlk: 0,
            sdsn: std::array::from_fn(|_| " ".repeat(CHAR80)),
            lout: 0,
            irdict: 0,
            iropen: 0,
            iz: vec![0; IZ_LEN + IZ_GUARD],
            dbm: Dbm::default(),
            dosnam: Dosnam::default(),
            dsnames: vec![" ".repeat(CHAR80); DSNAMES_SLOTS],
        }
    }

    /// `SYSTM(18)` — the `REAL` view of `ISYSTM(18)`.
    pub fn systm18(&self) -> f32 {
        f32::from_bits(self.isystm[17] as u32)
    }
}
impl Nastrn {
    /// `PROGRAM NASTRN` — one pass of the executive start-up.
    ///
    /// The caller seeds `IZ` and the common blocks; `run` performs the same
    /// writes the Fortran does, in the same order, and leaves the results in
    /// `self`.
    pub fn run<H: Host>(&mut self, host: &mut H) {
        // LENOPC = 14000000
        self.dbm.lenopc = LENOPC_INITIAL;

        // SAVE STARTING CPU TIME AND WALL CLOCK TIME IN /SYSTEM/
        self.isystm[17] = 0;
        let cpu = host.second();
        self.isystm[17] = cpu.to_bits() as i32;
        self.isystm[31] = host.waltim();

        // EXECUTE NASTRAN SUPER LINK
        let mut value = " ".repeat(CHAR80);
        host.btstrp();

        // CALL GETENV ( 'DBMEM', VALUE ) / READ ( VALUE, * ) IDBLEN
        if let Some(v) = host.getenv("DBMEM") {
            value = blank80(&v);
        }
        self.dbm.idblen = parse_int(&value, "DBMEM");

        // CALL GETENV ( 'OCMEM', VALUE ) / READ ( VALUE, * ) IOCMEM
        if let Some(v) = host.getenv("OCMEM") {
            value = blank80(&v);
        }
        let iocmem = parse_int(&value, "OCMEM");

        // IF ( IOCMEM .LE. LENOPC ) GO TO 10
        if iocmem > self.dbm.lenopc {
            // PRINT *,' LARGEST VALUE FOR OPEN CORE ALLOWED IS:',LENOPC
            host.print(&largest_open_core_line(self.dbm.lenopc));
            // CALL MESAGE ( -61, 0, 0 )
            host.mesage(-61, 0, 0);
        }

        // 10    IF ( IDBLEN .NE. 0 ) IDBLEN = LENOPC - IOCMEM
        if self.dbm.idblen != 0 {
            self.dbm.idblen = self.dbm.lenopc - iocmem;
        }

        // LASTAD = LOCFX( IZ( IOCMEM ) )
        self.lastad = host.locfx(self.iz_at(iocmem));

        // IF ( IDBLEN .NE. 0 ) IDBADR = LOCFX( IZ( IOCMEM+1 ) )
        if self.dbm.idblen != 0 {
            self.dbm.idbadr = host.locfx(self.iz_at(iocmem + 1));
        }

        // LENOPC = IOCMEM
        self.dbm.lenopc = iocmem;

        host.dbmint();

        self.lout = 3;
        self.irdict = 4;
        self.sperlk = 1;
        self.isystm[10] = 1;

        // CALL GETENV ( 'RFDIR', RFDIR )
        //
        // The Fortran blanks VALUE just before this call, but VALUE is not an
        // argument of it, so that assignment is dead and is not carried.
        if let Some(v) = host.getenv("RFDIR") {
            self.dosnam.rfdir = blank72(&v);
        }

        // VALUE = ' ' / CALL GETENV ( 'DIRCTY', DIRTRY )
        value = " ".repeat(CHAR80);
        if let Some(v) = host.getenv("DIRCTY") {
            self.dosnam.dirtry = blank72(&v);
        }

        // LEN = INDEX( DIRTRY, ' ' ) - 1
        let len = index_blank(&self.dosnam.dirtry) - 1;
        let head = if len < 0 {
            String::new()
        } else {
            self.dosnam.dirtry[..len as usize].to_string()
        };

        // DO 20 I = 1, 90
        for i in 1..=DSNAMES_SLOTS {
            // IF ( I .LE. 9 ) WRITE ( TMP, 901 ) I
            // IF ( I .GT. 9 ) WRITE ( TMP, 902 ) I
            let tmp = blank5(&format!("scr{}", i));
            // DSNAMES( I ) = DIRTRY(1:LEN)//'/'//TMP
            self.dsnames[i - 1] = blank80(&format!("{}/{}", head, tmp));
        }

        // CALL GETENV ( 'LOGNM', LOG ) / DSNAMES(3) = LOG
        if let Some(v) = host.getenv("LOGNM") {
            self.dosnam.log = blank72(&v);
        }
        self.dsnames[2] = blank80(&self.dosnam.log);

        // CALL GETENV ( 'OPTPNM', OPTP ) / DSNAMES(7) = OPTP
        if let Some(v) = host.getenv("OPTPNM") {
            self.dosnam.optp = blank72(&v);
        }
        self.dsnames[6] = blank80(&self.dosnam.optp);

        // CALL GETENV ( 'NPTPNM', NPTP ) / DSNAMES(8) = NPTP
        if let Some(v) = host.getenv("NPTPNM") {
            self.dosnam.nptp = blank72(&v);
        }
        self.dsnames[7] = blank80(&self.dosnam.nptp);

        // CALL GETENV ( 'FTN11', OUT11 ) / DSNAMES(11) = OUT11
        if let Some(v) = host.getenv("FTN11") {
            self.dosnam.out11 = blank72(&v);
        }
        self.dsnames[10] = blank80(&self.dosnam.out11);

        // CALL GETENV ( 'FTN12', IN12 ) / DSNAMES(12) = IN12
        if let Some(v) = host.getenv("FTN12") {
            self.dosnam.in12 = blank72(&v);
        }
        self.dsnames[11] = blank80(&self.dosnam.in12);

        // CALL GETENV ( 'FTN13'..'FTN21', VALUE ) / DSNAMES(13..21) = VALUE
        for (unit, slot) in (13..=21).zip(12..=20) {
            if let Some(v) = host.getenv(&format!("FTN{}", unit)) {
                value = blank80(&v);
            }
            self.dsnames[slot] = value.clone();
        }

        // CALL GETENV ( 'PLTNM', PLOT ) / DSNAMES(10) = PLOT
        if let Some(v) = host.getenv("PLTNM") {
            self.dosnam.plot = blank72(&v);
        }
        self.dsnames[9] = blank80(&self.dosnam.plot);

        // CALL GETENV ( 'DICTNM', DIC ) / DSNAMES(4) = DIC
        if let Some(v) = host.getenv("DICTNM") {
            self.dosnam.dic = blank72(&v);
        }
        self.dsnames[3] = blank80(&self.dosnam.dic);

        // CALL GETENV ( 'PUNCHNM', PUNCH ) / DSNAMES(1) = PUNCH
        if let Some(v) = host.getenv("PUNCHNM") {
            self.dosnam.punch = blank72(&v);
        }
        self.dsnames[0] = blank80(&self.dosnam.punch);

        // CALL GETENV ( 'SOF1'..'SOF10', VALUE ) / SDSN(1..10) = VALUE
        for n in 1..=SDSN_LEN {
            if let Some(v) = host.getenv(&format!("SOF{}", n)) {
                value = blank80(&v);
            }
            self.sdsn[n - 1] = value.clone();
        }

        // OPEN (  3, FILE=DSNAMES(3) ,STATUS='UNKNOWN')
        host.open(3, self.dsnames[2].trim_end());

        // IF ( DSNAMES(11) .NE. 'none' ) OPEN ( 11, ... )
        if self.dsnames[10].trim_end() != "none" {
            host.open(11, self.dsnames[10].trim_end());
        }
        // IF ( DSNAMES(12) .NE. 'none' ) OPEN ( 12, ... )
        if self.dsnames[11].trim_end() != "none" {
            host.open(12, self.dsnames[11].trim_end());
        }
        // IF ( DSNAMES(10) .NE. 'none' ) OPEN ( 10, ... )
        if self.dsnames[9].trim_end() != "none" {
            host.open(10, self.dsnames[9].trim_end());
        }
        // IF ( DSNAMES(4) .NE. 'none' ) OPEN ( 4, ... )
        if self.dsnames[3].trim_end() != "none" {
            host.open(4, self.dsnames[3].trim_end());
        }
        // IF ( DSNAMES(1) .NE. 'none' ) OPEN ( 1, ... )
        if self.dsnames[0].trim_end() != "none" {
            host.open(1, self.dsnames[0].trim_end());
        }

        // CALL XSEM00
        host.xsem00();
    }

    /// `IZ( I )` with the Fortran 1-based index.
    ///
    /// The Fortran indexes the block unchecked; a word outside the block is a
    /// caller error, so the port panics rather than reading zero.
    fn iz_at(&self, i: i32) -> i32 {
        assert!(i >= 1, "IZ index {} is below 1", i);
        self.iz[(i - 1) as usize]
    }
}

/// `CHARACTER*80` assignment: truncate or blank pad to 80 columns.
fn blank80(s: &str) -> String {
    pad_to(s, CHAR80)
}

/// `CHARACTER*72` assignment: truncate or blank pad to 72 columns.
fn blank72(s: &str) -> String {
    pad_to(s, CHAR72)
}

/// `CHARACTER*5` assignment: truncate or blank pad to 5 columns.
fn blank5(s: &str) -> String {
    pad_to(s, CHAR5)
}

/// Fortran fixed width character assignment.
fn pad_to(s: &str, width: usize) -> String {
    let mut out: String = s.chars().take(width).collect();
    while out.len() < width {
        out.push(' ');
    }
    out
}

/// `INDEX( S, ' ' )` — the 1-based position of the first blank, or 0.
fn index_blank(s: &str) -> i32 {
    match s.find(' ') {
        Some(i) => i as i32 + 1,
        None => 0,
    }
}

/// `READ ( VALUE, * ) IVAR` — list-directed integer read from a character
/// variable. Leading and trailing blanks are skipped; anything else that is
/// not an integer is a caller error.
fn parse_int(value: &str, name: &str) -> i32 {
    let t = value.trim();
    t.parse::<i32>()
        .unwrap_or_else(|_| panic!("GETENV {} returned {:?}, not an integer", name, t))
}

/// `PRINT *,' LARGEST VALUE FOR OPEN CORE ALLOWED IS:',LENOPC`
///
/// The pinned baseline writes list-directed output as a blank separator
/// before each item, with integers right-justified in 11 columns.
fn largest_open_core_line(lenopc: i32) -> String {
    format!(
        "  LARGEST VALUE FOR OPEN CORE ALLOWED IS: {:>11}\n",
        lenopc
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The environment `parity/drivers/nastrn.f` installs, in the order the
    /// driver sets it. `OCMEM` is per case and is not in this table.
    const ENV: [(&str, &str); 30] = [
        ("DBMEM", "1000"),
        ("RFDIR", "/tmp/rf"),
        ("DIRCTY", "/tmp/scratch"),
        ("LOGNM", "/dev/null"),
        ("OPTPNM", "none"),
        ("NPTPNM", "none"),
        ("FTN11", "none"),
        ("FTN12", "none"),
        ("FTN13", "none"),
        ("FTN14", "none"),
        ("FTN15", "none"),
        ("FTN16", "none"),
        ("FTN17", "none"),
        ("FTN18", "none"),
        ("FTN19", "none"),
        ("FTN20", "none"),
        ("FTN21", "none"),
        ("PLTNM", "none"),
        ("DICTNM", "none"),
        ("PUNCHNM", "none"),
        ("SOF1", "sof1"),
        ("SOF2", "sof2"),
        ("SOF3", "sof3"),
        ("SOF4", "sof4"),
        ("SOF5", "sof5"),
        ("SOF6", "sof6"),
        ("SOF7", "sof7"),
        ("SOF8", "sof8"),
        ("SOF9", "sof9"),
        ("SOF10", "sof10"),
    ];

    /// The host the driver stands in for: fixed clock, fixed environment,
    /// and a call trace.
    struct DriverHost {
        case: i32,
        trace: Vec<i32>,
        locarg: Vec<i32>,
        out: String,
        opened: Vec<(i32, String)>,
        overrides: Vec<(&'static str, &'static str)>,
        unset: Vec<&'static str>,
    }

    impl DriverHost {
        fn new(case: i32) -> Self {
            DriverHost {
                case,
                trace: Vec::new(),
                locarg: Vec::new(),
                out: String::new(),
                opened: Vec::new(),
                overrides: Vec::new(),
                unset: Vec::new(),
            }
        }

        /// Replace one entry of the fixed table.
        fn override_env(&mut self, name: &'static str, value: &'static str) {
            self.overrides.push((name, value));
        }

        /// Make one name behave as an unset variable.
        fn unset_env(&mut self, name: &'static str) {
            self.unset.push(name);
        }

        fn env(&self, name: &str) -> Option<String> {
            if self.unset.contains(&name) {
                return None;
            }
            if let Some((_, v)) = self.overrides.iter().find(|(k, _)| *k == name) {
                return Some((*v).to_string());
            }
            if name == "OCMEM" {
                return Some(if self.case == 1 {
                    "500".to_string()
                } else {
                    "14000001".to_string()
                });
            }
            ENV.iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_string())
        }
    }

    impl Host for DriverHost {
        fn second(&mut self) -> f32 {
            self.trace.push(4);
            12.5
        }

        fn waltim(&mut self) -> i32 {
            self.trace.push(5);
            3600
        }

        fn getenv(&mut self, name: &str) -> Option<String> {
            self.env(name)
        }

        fn btstrp(&mut self) {
            self.trace.push(1);
        }

        fn dbmint(&mut self) {
            self.trace.push(2);
        }

        fn xsem00(&mut self) {
            self.trace.push(3);
        }

        fn mesage(&mut self, no: i32, parm: i32, name: i32) {
            self.trace.push(6);
            self.out
                .push_str(&format!("MESAGE {:>4} {:>4} {:>12}\n", no, parm, name));
        }

        fn locfx(&mut self, i: i32) -> i32 {
            self.locarg.push(i);
            i
        }

        fn open(&mut self, unit: i32, file: &str) {
            self.opened.push((unit, file.to_string()));
        }

        fn print(&mut self, text: &str) {
            self.out.push_str(text);
        }
    }

    /// Reproduce Fortran `ES16.8`: 8 fractional digits, a signed two digit
    /// exponent, right-justified in a 16 character field.
    fn es16_8(v: f32) -> String {
        let s = format!("{:.8E}", v);
        let (mantissa, exp) = s.split_once('E').expect("exponent marker");
        let exp: i32 = exp.parse().expect("exponent value");
        format!(
            "{:>16}",
            format!(
                "{}E{}{:02}",
                mantissa,
                if exp < 0 { '-' } else { '+' },
                exp.abs()
            )
        )
    }

    /// Emit exactly the text produced by `parity/drivers/nastrn.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=2 {
            let mut n = Nastrn::new();
            // The open core words NASTRN addresses, seeded with sentinels.
            if case == 1 {
                n.iz[499] = 111;
                n.iz[500] = 222;
            } else {
                n.iz[IZ_LEN] = 333;
                n.iz[IZ_LEN + 1] = 444;
            }
            let mut host = DriverHost::new(case);
            n.run(&mut host);
            out.push_str(&host.out);
            out.push_str(&format!(
                "CASE {} IDBLEN{:>12} LENOPC{:>12} LASTAD{:>12} IDBADR{:>12} \
                 LOUT{:>3} IRDICT{:>3} SPERLK{:>3} ISYSTM11{:>3} SYSTM18{} \
                 ISYSTM32{:>12}\n",
                case,
                n.dbm.idblen,
                n.dbm.lenopc,
                n.lastad,
                n.dbm.idbadr,
                n.lout,
                n.irdict,
                n.sperlk,
                n.isystm[10],
                es16_8(n.systm18()),
                n.isystm[31]
            ));
            for i in 1..=22 {
                out.push_str(&format!("DSNAME {:>2} {}\n", i, n.dsnames[i - 1]));
            }
            out.push_str(&format!("DSNAME {:>2} {}\n", 89, n.dsnames[88]));
            out.push_str(&format!("DSNAME {:>2} {}\n", 90, n.dsnames[89]));
            for i in 1..=SDSN_LEN {
                out.push_str(&format!("SOFDSN {:>2} {}\n", i, n.sdsn[i - 1]));
            }
            out.push_str(&format!("TRACE {:>2}", host.trace.len()));
            for t in &host.trace {
                out.push_str(&format!(" {:>2}", t));
            }
            out.push('\n');
            out.push_str(&format!("LOCFX {:>2}", host.locarg.len()));
            for l in &host.locarg {
                out.push_str(&format!(" {:>12}", l));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn nastrn_matches_fortran_golden() {
        let golden = include_str!("../../../../parity/golden/nastrn.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "NASTRN output diverges from Fortran golden");
    }
    #[test]
    fn nastrn_open_core_overflow_reports_and_keeps_the_requested_size() {
        // Case 2 asks for 14000001 words, one more than LENOPC allows.
        let mut n = Nastrn::new();
        n.iz[IZ_LEN] = 333;
        n.iz[IZ_LEN + 1] = 444;
        let mut host = DriverHost::new(2);
        n.run(&mut host);

        assert_eq!(n.dbm.lenopc, 14_000_001, "LENOPC = IOCMEM");
        assert_eq!(n.dbm.idblen, -1, "IDBLEN = LENOPC - IOCMEM");
        assert_eq!(n.lastad, 333);
        assert_eq!(n.dbm.idbadr, 444);
        assert!(
            host.out
                .starts_with("  LARGEST VALUE FOR OPEN CORE ALLOWED IS:    14000000\n"),
            "missing open core message: {:?}",
            host.out
        );
        assert!(host.out.contains("MESAGE  -61    0            0\n"));
        assert_eq!(host.trace, vec![4, 5, 1, 6, 2, 3], "MESAGE is traced");
    }

    #[test]
    fn nastrn_scratch_names_stop_at_the_first_blank_of_dirtry() {
        // INDEX( DIRTRY, ' ' ) - 1 truncates at the first blank, so the
        // directory is "/tmp/a" and not the whole string.
        let mut n = Nastrn::new();
        let mut host = DriverHost::new(1);
        host.override_env("DIRCTY", "/tmp/a b");
        n.run(&mut host);

        // DSNAMES(1), (3), (4), (7), (8), (10), (11), (12) and (13..21)
        // are then overwritten from the environment, so check the scratch
        // names that survive: 5, 6, 9, 22, 89 and 90.
        assert_eq!(n.dsnames[4], blank80("/tmp/a/scr5 "));
        assert_eq!(n.dsnames[5], blank80("/tmp/a/scr6 "));
        assert_eq!(n.dsnames[8], blank80("/tmp/a/scr9 "));
        assert_eq!(n.dsnames[21], blank80("/tmp/a/scr22"));
        assert_eq!(n.dsnames[89], blank80("/tmp/a/scr90"));
    }

    #[test]
    fn nastrn_writes_one_scratch_name_past_the_declared_block() {
        let mut n = Nastrn::new();
        let mut host = DriverHost::new(1);
        n.run(&mut host);

        assert_eq!(n.dsnames.len(), DSNAMES_SLOTS);
        assert_eq!(n.dsnames[DSNAMES_DECLARED - 1], blank80("/tmp/scratch/scr89"));
        assert_eq!(n.dsnames[DSNAMES_DECLARED], blank80("/tmp/scratch/scr90"));
    }

    #[test]
    fn nastrn_opens_only_the_units_whose_name_is_not_none() {
        let mut n = Nastrn::new();
        let mut host = DriverHost::new(1);
        n.run(&mut host);
        assert_eq!(host.opened, vec![(3, "/dev/null".to_string())]);

        // Give FTN11 and PUNCHNM real names: units 11 and 1 open as well, in
        // the order the Fortran tests them (3, 11, 12, 10, 4, 1).
        let mut n = Nastrn::new();
        let mut host = DriverHost::new(1);
        host.override_env("FTN11", "/tmp/out11");
        host.override_env("PUNCHNM", "/tmp/punch");
        n.run(&mut host);
        assert_eq!(
            host.opened,
            vec![
                (3, "/dev/null".to_string()),
                (11, "/tmp/out11".to_string()),
                (1, "/tmp/punch".to_string()),
            ]
        );
    }

    #[test]
    fn nastrn_leaves_a_name_untouched_when_the_variable_is_unset() {
        // GETENV leaves VALUE alone for an unset name, so SDSN(3) keeps the
        // value the previous SOF2 read left in VALUE.
        let mut n = Nastrn::new();
        let mut host = DriverHost::new(1);
        host.unset_env("SOF3");
        n.run(&mut host);

        assert_eq!(n.sdsn[1], blank80("sof2"));
        assert_eq!(n.sdsn[2], blank80("sof2"), "SOF3 unset: VALUE is unchanged");
        assert_eq!(n.sdsn[3], blank80("sof4"));
    }

    #[test]
    fn nastrn_keeps_the_cpu_time_in_the_real_view_of_isystm18() {
        let mut n = Nastrn::new();
        let mut host = DriverHost::new(1);
        n.run(&mut host);

        assert_eq!(n.systm18(), 12.5_f32);
        assert_eq!(n.isystm[17], 12.5_f32.to_bits() as i32);
        assert_eq!(n.isystm[31], 3600);
        assert_eq!(n.isystm[10], 1);
        assert_eq!((n.lout, n.irdict, n.sperlk), (3, 4, 1));
    }
}
