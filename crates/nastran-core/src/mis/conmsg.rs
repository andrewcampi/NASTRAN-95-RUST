//! Port of `mis/conmsg.f` — write one line of the job log.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE CONMSG (MESAGE, NWORDS, IDUMMY)
//!       INTEGER FCHAR
//!       REAL INCTIM, MODTIM
//!       CHARACTER   CTIME*8,AHEAD*41,MCHNAM*11,MACHOS*7
//!       DIMENSION MESAGE(1)
//!       DIMENSION ICRDAT(3)
//!       DIMENSION IDATE(3), ITIME(3)
//!       COMMON /CHMACH/ MCHNAM, MACHOS
//!       COMMON /LOGOUT/ LOUT
//!       COMMON /SYSTEM/ ISYSTM(175)
//!       EQUIVALENCE (ISYSTM( 15), IDATE(1)),
//!      *            (ISYSTM( 18), CPUSTR),
//!      *            (ISYSTM( 42), ICRDAT),
//!      *            (ISYSTM( 75), CPUTIM),
//!      *            (ISYSTM(151), NLLOG ),
//!      *            (ISYSTM(152), LOGLIN),
//!      *            (ISYSTM(159), LOGPAG),
//!      *            (ISYSTM(160), OLDCPU)
//!       DATA IDSMS,IWRTT,IAUDT,IMPYA /4HDSMS, 4HWRTT, 4HAUDT, 4HMPYA/
//!       DATA MODTIM /0.0/
//!       DATA IDASH /4H----/
//!       AHEAD = ' '
//!       NCMNAM = INDEX(MCHNAM,' ') - 1
//!       IF (NCMNAM .LE. -1) NCMNAM = 11
//!       NCMOS  = INDEX(MACHOS,' ') - 1
//!       IF (NCMOS .LE. -1) NCMOS = 7
//!       FCHAR = (18 - NCMNAM - NCMOS) + 1
//!       AHEAD(FCHAR:FCHAR+6)='LOG OF '
//!       FCHAR = FCHAR + 7
//!       WRITE (AHEAD(FCHAR:FCHAR+1),15) ICRDAT(3)
//!    15 FORMAT (A2)
//!       FCHAR = FCHAR + 3
//!       AHEAD(FCHAR:41) = MCHNAM(1:NCMNAM) // ' ' // MACHOS(1:NCMOS) //
//!      1 ' NASTRAN JOB'
//!       IMODTM = 0
//!       IF (IDUMMY.EQ.111111 .OR. IDUMMY.EQ.222222)
//!      *    IMODTM = IDUMMY/111111
//!       IF (LOGLIN.LT.NLLOG.AND.LOGLIN.GT.0) GO TO 300
//!       IF (LOGLIN.EQ.0) WRITE (LOUT, 2000) IDATE, AHEAD
//!       IF (LOGLIN.EQ.0) WRITE (LOUT, 2055)
//!       IF (MESAGE(1).EQ.IDSMS.AND.NWORDS.EQ.1) RETURN
//!       IF (MESAGE(1).EQ.IWRTT.AND.NWORDS.EQ.1) RETURN
//!       IF (MESAGE(1).EQ.IAUDT.AND.NWORDS.EQ.1) RETURN
//!       IF (MESAGE(1).EQ.IMPYA.AND.NWORDS.EQ.1) RETURN
//!   300 CALL NASTIM (ITIME(1), ITIME(2), ITIME(3), CPUTMM)
//!       WRITE (CTIME,2056) ITIME
//!  2056 FORMAT (2( I2,':'),I2)
//!       IF (CTIME(4:4) .EQ. ' ') CTIME(4:4) = '0'
//!       IF (CTIME(7:7) .EQ. ' ') CTIME(7:7) = '0'
//!       CPUTMM = CPUTMM + OLDCPU - CPUSTR
//!       INCTIM = CPUTMM - CPUTIM
//!       IF (CPUTIM.EQ.0.0) INCTIM = 0.0
//!       IF (IMODTM.EQ.1) MODTIM = 0.0
//!       IF (IMODTM.EQ.2) MODTIM = CPUTMM - MODTIM
//!       MWORDS = MIN0 (NWORDS, 15)
//!       IF (IMODTM.NE.2) WRITE (LOUT, 2100) CTIME, CPUTMM, INCTIM,
//!      *                         (MESAGE(I), I = 1, MWORDS)
//!       IF (IMODTM.EQ.2) WRITE (LOUT, 2110) CTIME, CPUTMM, INCTIM,
//!      *                 MODTIM, (MESAGE(I), I = 1, MWORDS)
//!       LOGLIN = LOGLIN + 1
//!       CPUTIM = CPUTMM
//!       IF (IMODTM.EQ.1) MODTIM = CPUTMM
//!       RETURN
//!  2000 FORMAT (1H1,  77(1H*)/
//!      *        1X , 1H*,  75X, 1H*/
//!      *        1X , 1H*, 7X, 'DATE ', 2(I2, '/'), I2,
//!      *                   7X, A41, 7X, 1H*/
//!      *        1X , 1H*,  75X, 1H*/
//!      *        1X ,  77(1H*)/)
//!  2055 FORMAT (1X, 2X, 'WALL', 10X, 'TOTAL', 7X, 'INCREMENTAL', 6X,
//!      *                'MODULE', 14X, 'MODULE/'/
//!      *        1X, 2X, 'CLOCK', 10X, 'CPU', 12X, 'CPU', 12X, 'CPU', 13X,
//!      *                'SUBROUTINE'/
//!      *        1X, 2X, 'TIME', 9X, 'SECONDS', 8X, 'SECONDS', 8X,
//!      *                'SECONDS', 13X, 'STATUS'//
//!      *        1X,  78(1H-)/)
//!  2100 FORMAT (1X, A8, 4X, F10.3, 5X, F10.3, 15X, 5X, A4, 2X, 2A4, 2X,
//!      *                12A4)
//!  2110 FORMAT (1X, A8, 4X, F10.3, 5X, F10.3, 5X, F10.3, 5X, A4, 2X, 2A4,
//!      *                2X, 12A4)
//!       END
//! ```
//!
//! # State
//!
//! `MODTIM` carries a `DATA` initialiser, so it is implicitly `SAVE`d and
//! persists between calls. That is load-bearing: with `IDUMMY = 222222` the
//! routine reports `CPUTMM - MODTIM`, i.e. the CPU time since the previous
//! `IDUMMY = 111111` call. [`Conmsg::modtim`] is that saved word.
//!
//! The `COMMON` blocks are not ported as globals: the words `CONMSG` reads
//! and writes are fields of [`Conmsg`], and the text it writes to `LOUT`
//! accumulates in [`Conmsg::out`].
//!
//! # Implicit typing of the `/SYSTEM/` overlays
//!
//! `CPUSTR`, `CPUTIM` and `OLDCPU` are not declared, so they are implicitly
//! typed. On the pinned baseline gfortran types an implicit `C` name as
//! `REAL(4)`, so each aliases exactly one `INTEGER` word of `/SYSTEM/`; they
//! are `f32` here. `INCTIM` and `MODTIM` are explicitly `REAL`.
//!
//! # `A2` of an `INTEGER` word
//!
//! `WRITE (AHEAD(FCHAR:FCHAR+1),15) ICRDAT(3)` with `FORMAT (A2)` transfers
//! the first two stored characters of the `ICRDAT(3)` word. In real use that
//! word holds an `A2` date such as `4H95`.
//!
//! The Fortran remains the oracle; `parity/golden/conmsg.txt` is captured
//! from `parity/drivers/conmsg.f` built against the pinned baseline.

/// `DATA IDSMS,IWRTT,IAUDT,IMPYA /4HDSMS, 4HWRTT, 4HAUDT, 4HMPYA/`.
pub const IDSMS: i32 = i32::from_le_bytes([b'D', b'S', b'M', b'S']);
/// See [`IDSMS`].
pub const IWRTT: i32 = i32::from_le_bytes([b'W', b'R', b'T', b'T']);
/// See [`IDSMS`].
pub const IAUDT: i32 = i32::from_le_bytes([b'A', b'U', b'D', b'T']);
/// See [`IDSMS`].
pub const IMPYA: i32 = i32::from_le_bytes([b'M', b'P', b'Y', b'A']);

/// `DATA IDASH /4H----/`.
pub const IDASH: i32 = i32::from_le_bytes([b'-', b'-', b'-', b'-']);

/// `MWORDS = MIN0 (NWORDS, 15)` — the most message words a log line carries.
pub const MAX_MESSAGE_WORDS: i32 = 15;

/// Decode one `INTEGER` word as the four characters `A4` transfers.
#[inline]
pub fn a4(word: i32) -> String {
    word.to_le_bytes().iter().map(|&b| b as char).collect()
}

/// Decode one `INTEGER` word as the two characters `A2` transfers.
#[inline]
pub fn a2(word: i32) -> String {
    word.to_le_bytes()[..2]
        .iter()
        .map(|&b| b as char)
        .collect()
}

/// What the machine routine `NASTIM` returns.
///
/// `CALL NASTIM (ITIME(1), ITIME(2), ITIME(3), CPUTMM)` fills the wall clock
/// and the CPU time. `NASTIM` is not ported; the caller supplies its result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nastim {
    /// `ITIME(1)` — hours.
    pub ih: i32,
    /// `ITIME(2)` — minutes.
    pub im: i32,
    /// `ITIME(3)` — seconds.
    pub is: i32,
    /// `CPUTMM` — the CPU time in seconds.
    pub cputmm: f32,
}

/// The state of `CONMSG`.
#[derive(Clone, Debug)]
pub struct Conmsg {
    /// `COMMON /CHMACH/ MCHNAM` — the machine name, 11 characters.
    pub mchnam: String,
    /// `COMMON /CHMACH/ MACHOS` — the operating system, 7 characters.
    pub machos: String,
    /// `COMMON /LOGOUT/ LOUT` — the log unit.
    pub lout: i32,
    /// `ISYSTM(15..17)` — `IDATE(3)`, month/day/year.
    pub idate: [i32; 3],
    /// `ISYSTM(18)` — `CPUSTR`, the CPU time at job start.
    pub cpustr: f32,
    /// `ISYSTM(42..44)` — `ICRDAT(3)`; `ICRDAT(3)` is the `A2` year word.
    pub icrdat: [i32; 3],
    /// `ISYSTM(75)` — `CPUTIM`, the CPU time of the previous log line.
    pub cputim: f32,
    /// `ISYSTM(151)` — `NLLOG`, the log page length.
    pub nllog: i32,
    /// `ISYSTM(152)` — `LOGLIN`, the log line counter.
    pub loglin: i32,
    /// `ISYSTM(159)` — `LOGPAG`, the log page counter.
    pub logpag: i32,
    /// `ISYSTM(160)` — `OLDCPU`, CPU time carried over from a restart.
    pub oldcpu: f32,
    /// The `DATA`-initialised, implicitly `SAVE`d `MODTIM`.
    pub modtim: f32,
    /// Text written to the `LOUT` unit, in write order.
    pub out: String,
}

impl Conmsg {
    /// Build the state from the `COMMON` words. `MODTIM` starts at the
    /// `DATA MODTIM /0.0/` value.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        mchnam: &str,
        machos: &str,
        lout: i32,
        idate: [i32; 3],
        cpustr: f32,
        icrdat: [i32; 3],
        cputim: f32,
        nllog: i32,
        loglin: i32,
        logpag: i32,
        oldcpu: f32,
    ) -> Self {
        Self {
            mchnam: mchnam.to_string(),
            machos: machos.to_string(),
            lout,
            idate,
            cpustr,
            icrdat,
            cputim,
            nllog,
            loglin,
            logpag,
            oldcpu,
            modtim: 0.0,
            out: String::new(),
        }
    }
}

impl Conmsg {
    /// Assemble the 41-character `AHEAD` log heading.
    ///
    /// ```text
    ///       AHEAD = ' '
    ///       NCMNAM = INDEX(MCHNAM,' ') - 1
    ///       IF (NCMNAM .LE. -1) NCMNAM = 11
    ///       NCMOS  = INDEX(MACHOS,' ') - 1
    ///       IF (NCMOS .LE. -1) NCMOS = 7
    ///       FCHAR = (18 - NCMNAM - NCMOS) + 1
    ///       AHEAD(FCHAR:FCHAR+6)='LOG OF '
    ///       FCHAR = FCHAR + 7
    ///       WRITE (AHEAD(FCHAR:FCHAR+1),15) ICRDAT(3)
    ///       FCHAR = FCHAR + 3
    ///       AHEAD(FCHAR:41) = MCHNAM(1:NCMNAM) // ' ' // MACHOS(1:NCMOS) //
    ///      1 ' NASTRAN JOB'
    /// ```
    fn assemble_ahead(&self) -> String {
        let mut ahead = [' '; 41];

        let ncmnam = match self.mchnam.find(' ') {
            Some(p) => p as i32,
            None => -1,
        };
        let ncmnam = if ncmnam <= -1 { 11 } else { ncmnam };

        let ncmos = match self.machos.find(' ') {
            Some(p) => p as i32,
            None => -1,
        };
        let ncmos = if ncmos <= -1 { 7 } else { ncmos };

        // FCHAR = (18 - NCMNAM - NCMOS) + 1
        let mut fchar = (18 - ncmnam - ncmos) + 1;

        // AHEAD(FCHAR:FCHAR+6) = 'LOG OF '
        let start = (fchar - 1) as usize;
        for (k, ch) in "LOG OF ".chars().enumerate() {
            ahead[start + k] = ch;
        }

        // FCHAR = FCHAR + 7
        fchar += 7;

        // WRITE (AHEAD(FCHAR:FCHAR+1),15) ICRDAT(3)   FORMAT (A2)
        let year = self.icrdat[2].to_le_bytes();
        let lo = (fchar - 1) as usize;
        ahead[lo] = year[0] as char;
        ahead[lo + 1] = year[1] as char;

        // FCHAR = FCHAR + 3
        fchar += 3;

        // AHEAD(FCHAR:41) = MCHNAM(1:NCMNAM) // ' ' // MACHOS(1:NCMOS) //
        //                   ' NASTRAN JOB'
        let rhs = format!(
            "{} {} NASTRAN JOB",
            &self.mchnam[..ncmnam as usize],
            &self.machos[..ncmos as usize]
        );
        let start = (fchar - 1) as usize;
        for (k, ch) in rhs.chars().enumerate() {
            let at = start + k;
            if at < ahead.len() {
                ahead[at] = ch;
            }
        }

        ahead.iter().collect()
    }
}

impl Conmsg {
    /// `WRITE (LOUT, 2000) IDATE, AHEAD` — the log page banner.
    ///
    /// ```text
    ///  2000 FORMAT (1H1,  77(1H*)/
    ///      *        1X , 1H*,  75X, 1H*/
    ///      *        1X , 1H*, 7X, 'DATE ', 2(I2, '/'), I2,
    ///      *                   7X, A41, 7X, 1H*/
    ///      *        1X , 1H*,  75X, 1H*/
    ///      *        1X ,  77(1H*)/)
    /// ```
    fn write_2000(&mut self, ahead: &str) {
        let stars = "*".repeat(77);
        // 1H1, 77(1H*)
        self.out.push('1');
        self.out.push_str(&stars);
        self.out.push('\n');
        // 1X, 1H*, 75X, 1H*
        self.out.push_str(&format!(" *{:75}*\n", ""));
        // 1X, 1H*, 7X, 'DATE ', 2(I2,'/'), I2, 7X, A41, 7X, 1H*
        self.out.push_str(&format!(
            " *       DATE {:2}/{:2}/{:2}       {}       *\n",
            self.idate[0], self.idate[1], self.idate[2], ahead
        ));
        // 1X, 1H*, 75X, 1H*
        self.out.push_str(&format!(" *{:75}*\n", ""));
        // 1X, 77(1H*)
        self.out.push(' ');
        self.out.push_str(&stars);
        self.out.push('\n');
        // the trailing `/` ends an empty record
        self.out.push('\n');
    }

    /// `WRITE (LOUT, 2055)` — the log column headings.
    ///
    /// ```text
    ///  2055 FORMAT (1X, 2X, 'WALL', 10X, 'TOTAL', 7X, 'INCREMENTAL', 6X,
    ///      *                'MODULE', 14X, 'MODULE/'/
    ///      *        1X, 2X, 'CLOCK', 10X, 'CPU', 12X, 'CPU', 12X, 'CPU', 13X,
    ///      *                'SUBROUTINE'/
    ///      *        1X, 2X, 'TIME', 9X, 'SECONDS', 8X, 'SECONDS', 8X,
    ///      *                'SECONDS', 13X, 'STATUS'//
    ///      *        1X,  78(1H-)/)
    /// ```
    fn write_2055(&mut self) {
        self.out.push_str(&format!(
            "   WALL{:10}TOTAL{:7}INCREMENTAL{:6}MODULE{:14}MODULE/\n",
            "", "", "", ""
        ));
        self.out.push_str(&format!(
            "   CLOCK{:10}CPU{:12}CPU{:12}CPU{:13}SUBROUTINE\n",
            "", "", "", ""
        ));
        self.out.push_str(&format!(
            "   TIME{:9}SECONDS{:8}SECONDS{:8}SECONDS{:13}STATUS\n",
            "", "", "", ""
        ));
        // the `//` ends an empty record
        self.out.push('\n');
        // 1X, 78(1H-)
        self.out.push(' ');
        self.out.push_str(&"-".repeat(78));
        self.out.push('\n');
        // the trailing `/` ends an empty record
        self.out.push('\n');
    }
}

impl Conmsg {
    /// Append the `(MESAGE(I), I = 1, MWORDS)` tail of a log line.
    ///
    /// The tail is `A4, 2X, 2A4, 2X, 12A4`, so it carries at most 15 words.
    /// When fewer words are supplied the record simply ends early, exactly as
    /// the Fortran does when the item list runs out mid-format.
    fn write_message_words(&mut self, mesage: &[i32], mwords: i32) {
        if mwords < 1 {
            self.out.push('\n');
            return;
        }
        // A4
        self.out.push_str(&a4(mesage[0]));

        if mwords < 2 {
            self.out.push('\n');
            return;
        }
        // 2X, 2A4
        self.out.push_str("  ");
        for k in 1..3.min(mwords) {
            self.out.push_str(&a4(mesage[k as usize]));
        }

        if mwords < 4 {
            self.out.push('\n');
            return;
        }
        // 2X, 12A4
        self.out.push_str("  ");
        for k in 3..MAX_MESSAGE_WORDS.min(mwords) {
            self.out.push_str(&a4(mesage[k as usize]));
        }
        self.out.push('\n');
    }
}

impl Conmsg {
    /// Port of `SUBROUTINE CONMSG ( MESAGE, NWORDS, IDUMMY )`.
    ///
    /// Writes one log line, preceded by the page banner and column headings
    /// when `LOGLIN` is zero. `nastim` supplies what the machine routine
    /// `NASTIM` would have returned.
    pub fn conmsg(&mut self, mesage: &[i32], nwords: i32, idummy: i32, nastim: Nastim) {
        let ahead = self.assemble_ahead();

        // IMODTM = 0
        let mut imodtm = 0;
        // IF (IDUMMY.EQ.111111 .OR. IDUMMY.EQ.222222) IMODTM = IDUMMY/111111
        if idummy == 111111 || idummy == 222222 {
            imodtm = idummy / 111111;
        }

        // IF (LOGLIN.LT.NLLOG.AND.LOGLIN.GT.0) GO TO 300
        let skip_headers = self.loglin < self.nllog && self.loglin > 0;
        if !skip_headers {
            // IF (LOGLIN.EQ.0) WRITE (LOUT, 2000) IDATE, AHEAD
            if self.loglin == 0 {
                self.write_2000(&ahead);
            }
            // IF (LOGLIN.EQ.0) WRITE (LOUT, 2055)
            if self.loglin == 0 {
                self.write_2055();
            }
            // The four one-word messages are swallowed after the headings.
            if nwords == 1 {
                let m = mesage[0];
                if m == IDSMS || m == IWRTT || m == IAUDT || m == IMPYA {
                    return;
                }
            }
        }

        // 300 CALL NASTIM (ITIME(1), ITIME(2), ITIME(3), CPUTMM)
        // WRITE (CTIME,2056) ITIME   FORMAT (2( I2,':'),I2)
        let mut ctime: Vec<char> = format!(
            "{:2}:{:2}:{:2}",
            nastim.ih, nastim.im, nastim.is
        )
        .chars()
        .collect();
        // IF (CTIME(4:4) .EQ. ' ') CTIME(4:4) = '0'
        if ctime[3] == ' ' {
            ctime[3] = '0';
        }
        // IF (CTIME(7:7) .EQ. ' ') CTIME(7:7) = '0'
        if ctime[6] == ' ' {
            ctime[6] = '0';
        }
        let ctime: String = ctime.into_iter().collect();

        // CPUTMM = CPUTMM + OLDCPU - CPUSTR
        let cputmm = nastim.cputmm + self.oldcpu - self.cpustr;
        // INCTIM = CPUTMM - CPUTIM
        let mut inctim = cputmm - self.cputim;
        // IF (CPUTIM.EQ.0.0) INCTIM = 0.0
        if self.cputim == 0.0 {
            inctim = 0.0;
        }
        // IF (IMODTM.EQ.1) MODTIM = 0.0
        if imodtm == 1 {
            self.modtim = 0.0;
        }
        // IF (IMODTM.EQ.2) MODTIM = CPUTMM - MODTIM
        if imodtm == 2 {
            self.modtim = cputmm - self.modtim;
        }
        // MWORDS = MIN0 (NWORDS, 15)
        let mwords = nwords.min(MAX_MESSAGE_WORDS);

        // IF (IMODTM.NE.2) WRITE (LOUT, 2100) CTIME, CPUTMM, INCTIM, ...
        //  2100 FORMAT (1X, A8, 4X, F10.3, 5X, F10.3, 15X, 5X, A4, 2X, 2A4,
        //  1                2X, 12A4)
        if imodtm != 2 {
            self.out.push(' ');
            self.out.push_str(&ctime);
            self.out.push_str("    ");
            self.out.push_str(&format!("{:10.3}", cputmm));
            self.out.push_str("     ");
            self.out.push_str(&format!("{:10.3}", inctim));
            self.out.push_str(&format!("{:15}", ""));
            self.out.push_str("     ");
            self.write_message_words(mesage, mwords);
        }

        // IF (IMODTM.EQ.2) WRITE (LOUT, 2110) CTIME, CPUTMM, INCTIM, MODTIM, ...
        //  2110 FORMAT (1X, A8, 4X, F10.3, 5X, F10.3, 5X, F10.3, 5X, A4, 2X,
        //  1                2A4, 2X, 12A4)
        if imodtm == 2 {
            self.out.push(' ');
            self.out.push_str(&ctime);
            self.out.push_str("    ");
            self.out.push_str(&format!("{:10.3}", cputmm));
            self.out.push_str("     ");
            self.out.push_str(&format!("{:10.3}", inctim));
            self.out.push_str("     ");
            self.out.push_str(&format!("{:10.3}", self.modtim));
            self.out.push_str("     ");
            self.write_message_words(mesage, mwords);
        }

        // LOGLIN = LOGLIN + 1
        self.loglin += 1;
        // CPUTIM = CPUTMM
        self.cputim = cputmm;
        // IF (IMODTM.EQ.1) MODTIM = CPUTMM
        if imodtm == 1 {
            self.modtim = cputmm;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{a2, a4, Conmsg, Nastim, IDSMS, IWRTT};

    /// The driver's 16-word message, as `4H` Hollerith words.
    fn seed_mesage() -> Vec<i32> {
        let words: [&[u8; 4]; 16] = [
            b"STEP", b" 1 0", b"0 LO", b"AD 1", b" 2 0", b"0 LO", b"AD 2", b" 3 0", b"0 LO",
            b"AD 3", b" 4 0", b"0 LO", b"AD 4", b" 5 0", b"0 LO", b"AD 5",
        ];
        words
            .iter()
            .map(|w| i32::from_le_bytes([w[0], w[1], w[2], w[3]]))
            .collect()
    }

    /// The driver's `NASTIM` stand-in: fixed 1:02:05 and 20.0 + 5.5 per call.
    /// `NCPUTM` is reset at the start of every case, so the first call of a
    /// case always returns 25.5.
    fn nastim() -> Nastim {
        Nastim {
            ih: 1,
            im: 2,
            is: 5,
            cputmm: 20.0 + 5.5 * 1.0,
        }
    }

    /// Reset the `/SYSTEM/` words the driver resets each case. `MODTIM` is a
    /// `SAVE`d local, not a `/SYSTEM/` word, so it deliberately survives.
    fn reset(c: &mut Conmsg, loglin: i32) {
        c.mchnam = "IBM 3090   ".to_string();
        c.machos = "NOS 2.1".to_string();
        c.lout = 6;
        c.idate = [95, 7, 4];
        c.cpustr = 0.0;
        c.icrdat = [0, 0, i32::from_le_bytes([b'9', b'5', b' ', b' '])];
        c.cputim = 10.0;
        c.nllog = 50;
        c.loglin = loglin;
        c.logpag = 0;
        c.oldcpu = 0.0;
        c.out.clear();
    }

    /// Emit exactly the text produced by `parity/drivers/conmsg.f`.
    fn driver_output() -> String {
        // (LOGLIN, IDUMMY, NWORDS, first message word) per case.
        let cases: [(i32, i32, i32, Option<i32>); 8] = [
            (0, 0, 4, None),
            (5, 0, 4, None),
            (0, 0, 1, Some(IDSMS)),
            (5, 111111, 4, None),
            (5, 222222, 4, None),
            (5, 0, 20, None),
            (50, 0, 4, None),
            (0, 0, 1, Some(IWRTT)),
        ];

        // One instance for the whole run: MODTIM is SAVEd across calls.
        let mut c = Conmsg::new(
            "IBM 3090   ",
            "NOS 2.1",
            6,
            [95, 7, 4],
            0.0,
            [0, 0, 0],
            10.0,
            50,
            0,
            0,
            0.0,
        );

        let mut out = String::new();
        for (k, &(loglin, idummy, nwords, first)) in cases.iter().enumerate() {
            let k = k + 1;
            reset(&mut c, loglin);

            let mut mesage = seed_mesage();
            if let Some(w) = first {
                mesage[0] = w;
            }

            out.push_str(&format!("--- CASE {} BEGIN ---\n", k));
            c.conmsg(&mesage, nwords, idummy, nastim());
            out.push_str(&c.out);
            out.push_str(&format!(
                "--- CASE {} END LOGLIN={:4} CPUTIM={:10.3}\n",
                k, c.loglin, c.cputim
            ));
        }
        out
    }

    #[test]
    fn conmsg_parity() {
        let golden = include_str!("../../../../parity/golden/conmsg.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "CONMSG output diverges from Fortran golden");
    }

    #[test]
    fn a4_and_a2_decode_little_endian_words() {
        let word = i32::from_le_bytes([b'A', b'B', b'C', b'D']);
        assert_eq!(a4(word), "ABCD");
        assert_eq!(a2(word), "AB");
    }

    #[test]
    fn conmsg_first_line_prints_banner_and_column_headings() {
        let mut c = Conmsg::new(
            "IBM 3090   ",
            "NOS 2.1",
            6,
            [95, 7, 4],
            0.0,
            [0, 0, i32::from_le_bytes([b'9', b'5', b' ', b' '])],
            10.0,
            50,
            0,
            0,
            0.0,
        );
        c.conmsg(&seed_mesage(), 4, 0, nastim());
        assert!(c.out.contains("LOG OF 95 IBM NOS NASTRAN JOB"));
        assert!(c.out.contains("   WALL          TOTAL       INCREMENTAL"));
        assert!(c.out.contains("  1:02:05        25.500         15.500"));
        assert_eq!(c.loglin, 1);
        assert_eq!(c.cputim, 25.5);
    }

    #[test]
    fn conmsg_later_lines_skip_the_headings() {
        let mut c = Conmsg::new(
            "IBM 3090   ",
            "NOS 2.1",
            6,
            [95, 7, 4],
            0.0,
            [0, 0, 0],
            10.0,
            50,
            5,
            0,
            0.0,
        );
        c.conmsg(&seed_mesage(), 4, 0, nastim());
        assert!(!c.out.contains("LOG OF"));
        assert!(!c.out.contains("WALL"));
        assert!(c.out.starts_with("  1:02:05"));
        assert_eq!(c.loglin, 6);
    }

    #[test]
    fn conmsg_swallows_one_word_status_messages() {
        for word in [IDSMS, IWRTT] {
            let mut c = Conmsg::new(
                "IBM 3090   ",
                "NOS 2.1",
                6,
                [95, 7, 4],
                0.0,
                [0, 0, 0],
                10.0,
                50,
                0,
                0,
                0.0,
            );
            let mut mesage = seed_mesage();
            mesage[0] = word;
            c.conmsg(&mesage, 1, 0, nastim());
            // The headings printed, but no log line and no state advance.
            assert!(c.out.contains("WALL"));
            assert!(!c.out.contains("1:02:05"));
            assert_eq!(c.loglin, 0);
            assert_eq!(c.cputim, 10.0);
        }
    }

    #[test]
    fn conmsg_modtim_is_saved_between_calls() {
        let mut c = Conmsg::new(
            "IBM 3090   ",
            "NOS 2.1",
            6,
            [95, 7, 4],
            0.0,
            [0, 0, 0],
            10.0,
            50,
            5,
            0,
            0.0,
        );
        // IDUMMY = 111111 latches MODTIM to the CPU time.
        c.conmsg(&seed_mesage(), 4, 111111, nastim());
        assert_eq!(c.modtim, 25.5);
        // IDUMMY = 222222 then reports CPUTMM - MODTIM, which is zero here.
        c.conmsg(&seed_mesage(), 4, 222222, nastim());
        assert_eq!(c.modtim, 0.0);
        assert!(c.out.contains("          0.000"));
    }

    #[test]
    fn conmsg_clamps_the_message_to_fifteen_words() {
        let mut c = Conmsg::new(
            "IBM 3090   ",
            "NOS 2.1",
            6,
            [95, 7, 4],
            0.0,
            [0, 0, 0],
            10.0,
            50,
            5,
            0,
            0.0,
        );
        c.conmsg(&seed_mesage(), 20, 0, nastim());
        // 15 words: A4 + 2A4 + 12A4, so the line is 122 characters.
        let line = c.out.lines().next().unwrap();
        assert_eq!(line.len(), 122);
        // Word 15 is the last one carried; word 16 is dropped.
        assert!(line.ends_with("0 LO"));
        assert!(!line.contains("AD 5"));
    }
}
