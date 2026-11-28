//! Port of `mis/page2.f` — the second master paging routine.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE PAGE2 (LINES)
//!       IMPLICIT INTEGER (A-Z)
//!       INTEGER         TITLEX(18),NAME(2),FCHAR
//!       CHARACTER       MONTH(12)*3,AHEAD*30,MCHNAM*11,MACHOS*7
//!       COMMON /CHMACH/ MCHNAM, MACHOS
//!       COMMON /MACHIN/ MACH(4)
//!       COMMON /SYSTEM/ IBUF,NOUT,DUM6(6),SYM,ST,PAGE,LINE,TLINE,MAXLIN,
//!      1                DATE(3),DUM15(15),OFP,DUM8(8),CRDATE(3)
//!       COMMON /OUTPUT/ TITLE(32),SUBTIT(32),LABEL(32),HEAD1(32),
//!      1                HEAD2(32),HEAD3(32)
//!       EQUIVALENCE     (TITLEX(1),TITLE(1))
//!       DATA    MONTH /'JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN',
//!      1               'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC'/
//!       DATA    NAME  / 4H PAG, 4HE2  /
//!       FLAG  = 2
//!    10 IF (LINES .EQ. 0) GO TO 100
//!       LL    = IABS(LINES)
//!       IF (SYM-LINE.LT.LL .OR. OFP.NE.0) GO TO 30
//!    20 LINE  = LINE + LL
//!       GO TO 100
//!    30 PAGE  = PAGE  + 1
//!       TLINE = TLINE + LINE
//!       LINE  = 0
//!       IF (TLINE .GT. MAXLIN) GO TO 90
//!       IN    = DATE(1)
//!       AHEAD = ' '
//!       NCMNAM = INDEX(MCHNAM,' ') - 1
//!       IF (NCMNAM .LE. -1) NCMNAM = 11
//!       NCMOS  = INDEX(MACHOS,' ') - 1
//!       IF (NCMOS .LE. -1) NCMOS = 7
//!       FCHAR = (18 - NCMNAM - NCMOS)/2 + 1
//!       WRITE (AHEAD(FCHAR:FCHAR+1),35) CRDATE(3)
//!    35 FORMAT (A2)
//!       FCHAR = FCHAR + 3
//!       AHEAD(FCHAR:30) = MCHNAM(1:NCMNAM) // ' ' // MACHOS(1:NCMOS) //
//!      1 ' NASTRAN'
//!       WRITE  (NOUT,40) TITLEX, AHEAD, MONTH(IN),DATE(2),DATE(3),PAGE
//!    40 FORMAT (1H1,4X,17A4,A2,' /',A30,'/ ',A3,1X,I2,', ',I2,
//!      1        ' / PAGE',I6)
//!       WRITE  (NOUT,50) SUBTIT
//!    50 FORMAT ( 5X,31A4,A3)
//!       WRITE  (NOUT,60) LABEL
//!    60 FORMAT (/5X,31A4,A3)
//!       LINE  = LINE + 4
//!       IF (FLAG  .LT. 0) GO TO 20
//!       IF (LINES .GT. 0) GO TO 70
//!       WRITE (NOUT,60) (HEAD1(I),I=1,32)
//!       WRITE (NOUT,50) (HEAD2(I),I=1,32)
//!       WRITE (NOUT,50) (HEAD3(I),I=1,32)
//!       LINE  = LINE + 4
//!       GO TO 20
//!    70 WRITE  (NOUT,80)
//!    80 FORMAT (///)
//!       LINE  = LINE + 4
//!       GO TO 20
//!    90 MAXLIN = MAXLIN + 3000
//!       CALL MESAGE (-19,TLINE,NAME)
//!   100 OFP  = 0
//!       RETURN
//!       ENTRY PAGE3 (LINES)
//!       FLAG = -3
//!       GO TO 10
//!       END
//! ```
//!
//! # State
//!
//! `PAGE2` and `PAGE3` are two entry points into one routine, so they share
//! one set of local variables. `FLAG` is the only one that differs: `PAGE2`
//! sets it to 2, `PAGE3` to -3, and a negative `FLAG` skips the six-line
//! header in favour of the three-line one. [`Page2`] is that shared state and
//! the two methods are the two entry points.
//!
//! The `COMMON` blocks are not ported as globals: the words `PAGE2` reads and
//! writes are fields of [`Page2`], and the text it writes to `NOUT`
//! accumulates in [`Page2::out`].
//!
//! # `A4` / `A3` of an `INTEGER` array
//!
//! `TITLE`, `SUBTIT`, `LABEL` and `HEAD1..3` are `INTEGER(32)` but are
//! written with `A4`/`A3`, so each word is transferred as its stored
//! characters. On the pinned little-endian baseline that is the word's bytes
//! in increasing address order, which is what [`a4`] and [`a3`] decode.
//!
//! `WRITE (AHEAD(FCHAR:FCHAR+1),35) CRDATE(3)` with `FORMAT (A2)` is the same
//! transfer into a character substring: the first two stored characters of
//! the `CRDATE(3)` word. In real use `CRDATE(3)` holds an `A2` date such as
//! `4H95`, so the two characters are `9` and `5`.
//!
//! The Fortran remains the oracle; `parity/golden/page2.txt` is captured
//! from `parity/drivers/page2.f` built against the pinned baseline.

/// `DATA MONTH /'JAN', 'FEB', ... /` — the twelve three-character months.
pub const MONTH: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];

/// `DATA NAME / 4H PAG, 4HE2 /` — the two words handed to `MESAGE`.
pub const NAME: [i32; 2] = [
    i32::from_le_bytes([b' ', b'P', b'A', b'G']),
    i32::from_le_bytes([b'E', b'2', b' ', b' ']),
];

/// Number of `INTEGER` words in each of the `/OUTPUT/` heading arrays.
pub const HEADING_LEN: usize = 32;

/// Number of `INTEGER` words in `TITLEX(18)`, the `TITLE` overlay.
pub const TITLEX_LEN: usize = 18;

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

/// Decode one `INTEGER` word as the three characters `A3` transfers.
#[inline]
pub fn a3(word: i32) -> String {
    word.to_le_bytes()[..3]
        .iter()
        .map(|&b| b as char)
        .collect()
}

/// A `CALL MESAGE (-19, TLINE, NAME)` issued by the `MAXLIN`-exceeded path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MesageCall {
    /// The first argument, always -19 here.
    pub code: i32,
    /// The second argument, `TLINE`.
    pub value: i32,
    /// The third argument, `NAME(1..2)`.
    pub name: [i32; 2],
}

/// The shared state of `PAGE2` / `PAGE3`.
#[derive(Clone, Debug)]
pub struct Page2 {
    /// `COMMON /SYSTEM/ NOUT` — the output unit.
    pub nout: i32,
    /// `COMMON /SYSTEM/ SYM` — lines available on a page.
    pub sym: i32,
    /// `COMMON /SYSTEM/ ST`.
    pub st: i32,
    /// `COMMON /SYSTEM/ PAGE` — the current page number.
    pub page: i32,
    /// `COMMON /SYSTEM/ LINE` — lines used on the current page.
    pub line: i32,
    /// `COMMON /SYSTEM/ TLINE` — total lines written.
    pub tline: i32,
    /// `COMMON /SYSTEM/ MAXLIN` — the total-lines ceiling.
    pub maxlin: i32,
    /// `COMMON /SYSTEM/ DATE(3)` — month, day, year.
    pub date: [i32; 3],
    /// `COMMON /SYSTEM/ OFP` — force-a-new-page flag.
    pub ofp: i32,
    /// `COMMON /SYSTEM/ CRDATE(3)` — creation date; `CRDATE(3)` is the `A2`
    /// year word written into `AHEAD`.
    pub crdate: [i32; 3],
    /// `COMMON /OUTPUT/ TITLE(32)`, overlain by `TITLEX(18)`.
    pub title: [i32; HEADING_LEN],
    /// `COMMON /OUTPUT/ SUBTIT(32)`.
    pub subtit: [i32; HEADING_LEN],
    /// `COMMON /OUTPUT/ LABEL(32)`.
    pub label: [i32; HEADING_LEN],
    /// `COMMON /OUTPUT/ HEAD1(32)`.
    pub head1: [i32; HEADING_LEN],
    /// `COMMON /OUTPUT/ HEAD2(32)`.
    pub head2: [i32; HEADING_LEN],
    /// `COMMON /OUTPUT/ HEAD3(32)`.
    pub head3: [i32; HEADING_LEN],
    /// `COMMON /CHMACH/ MCHNAM` — the machine name, 11 characters.
    pub mchnam: String,
    /// `COMMON /CHMACH/ MACHOS` — the operating system, 7 characters.
    pub machos: String,
    /// The local `FLAG`: 2 from `PAGE2`, -3 from `PAGE3`.
    pub flag: i32,
    /// Text written to the `NOUT` unit, in write order.
    pub out: String,
}

impl Page2 {
    /// Build the state from the `COMMON` words. `FLAG` starts at 2, the value
    /// `PAGE2` assigns before its first statement.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        nout: i32,
        sym: i32,
        st: i32,
        page: i32,
        line: i32,
        tline: i32,
        maxlin: i32,
        date: [i32; 3],
        ofp: i32,
        crdate: [i32; 3],
        mchnam: &str,
        machos: &str,
    ) -> Self {
        Self {
            nout,
            sym,
            st,
            page,
            line,
            tline,
            maxlin,
            date,
            ofp,
            crdate,
            title: [0; HEADING_LEN],
            subtit: [0; HEADING_LEN],
            label: [0; HEADING_LEN],
            head1: [0; HEADING_LEN],
            head2: [0; HEADING_LEN],
            head3: [0; HEADING_LEN],
            mchnam: mchnam.to_string(),
            machos: machos.to_string(),
            flag: 2,
            out: String::new(),
        }
    }
}

impl Page2 {
    /// Assemble the 30-character `AHEAD` page-heading string.
    ///
    /// ```text
    ///       AHEAD = ' '
    ///       NCMNAM = INDEX(MCHNAM,' ') - 1
    ///       IF (NCMNAM .LE. -1) NCMNAM = 11
    ///       NCMOS  = INDEX(MACHOS,' ') - 1
    ///       IF (NCMOS .LE. -1) NCMOS = 7
    ///       FCHAR = (18 - NCMNAM - NCMOS)/2 + 1
    ///       WRITE (AHEAD(FCHAR:FCHAR+1),35) CRDATE(3)
    ///    35 FORMAT (A2)
    ///       FCHAR = FCHAR + 3
    ///       AHEAD(FCHAR:30) = MCHNAM(1:NCMNAM) // ' ' // MACHOS(1:NCMOS) //
    ///      1 ' NASTRAN'
    /// ```
    ///
    /// `INDEX` returns a 1-based position or 0, so `INDEX - 1` is the 0-based
    /// index of the first blank, or -1 when the name is all blanks.
    fn assemble_ahead(&self) -> String {
        let mut ahead = [' '; 30];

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

        // FCHAR = (18 - NCMNAM - NCMOS)/2 + 1   (INTEGER division)
        let mut fchar = (18 - ncmnam - ncmos) / 2 + 1;

        // WRITE (AHEAD(FCHAR:FCHAR+1),35) CRDATE(3)   FORMAT (A2)
        // The first two stored characters of the CRDATE(3) word.
        let year = self.crdate[2].to_le_bytes();
        let lo = (fchar - 1) as usize;
        ahead[lo] = year[0] as char;
        ahead[lo + 1] = year[1] as char;

        // FCHAR = FCHAR + 3
        fchar += 3;

        // AHEAD(FCHAR:30) = MCHNAM(1:NCMNAM) // ' ' // MACHOS(1:NCMOS) //
        //                   ' NASTRAN'
        let rhs = format!(
            "{} {} NASTRAN",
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

impl Page2 {
    /// `WRITE (NOUT,50) <words>` — `FORMAT ( 5X,31A4,A3)`.
    ///
    /// The 31 `A4` fields consume words 1..31 and the `A3` field consumes
    /// word 32, so the record is `5 + 31*4 + 3 = 132` characters.
    fn write_50(&mut self, words: &[i32; HEADING_LEN]) {
        self.out.push_str("     ");
        for word in &words[..31] {
            self.out.push_str(&a4(*word));
        }
        self.out.push_str(&a3(words[31]));
        self.out.push('\n');
    }

    /// `WRITE (NOUT,60) <words>` — `FORMAT (/5X,31A4,A3)`.
    ///
    /// Identical to [`Page2::write_50`] but the record starts on a new line.
    fn write_60(&mut self, words: &[i32; HEADING_LEN]) {
        self.out.push('\n');
        self.write_50(words);
    }

    /// The three heading records: `FORMAT (40)`, then `SUBTIT` and `LABEL`.
    fn write_heading(&mut self) {
        // WRITE (NOUT,40) TITLEX, AHEAD, MONTH(IN),DATE(2),DATE(3),PAGE
        //  40 FORMAT (1H1,4X,17A4,A2,' /',A30,'/ ',A3,1X,I2,', ',I2,
        //  1        ' / PAGE',I6)
        let ahead = self.assemble_ahead();
        let month = MONTH[(self.date[0] - 1) as usize];
        let mut record = String::new();
        record.push('1');
        record.push_str("    ");
        for word in &self.title[..17] {
            record.push_str(&a4(*word));
        }
        // The A2 field continues through the TITLEX array, so it consumes
        // TITLEX(18) rather than AHEAD: Fortran array I/O keeps taking
        // elements from the same array until it is exhausted.
        record.push_str(&a2(self.title[17]));
        record.push_str(" /");
        record.push_str(&ahead);
        record.push_str("/ ");
        record.push_str(month);
        record.push(' ');
        record.push_str(&format!("{:2}", self.date[1]));
        record.push_str(", ");
        record.push_str(&format!("{:2}", self.date[2]));
        record.push_str(" / PAGE");
        record.push_str(&format!("{:6}", self.page));
        record.push('\n');
        self.out.push_str(&record);

        // WRITE (NOUT,50) SUBTIT
        let subtit = self.subtit;
        self.write_50(&subtit);
        // WRITE (NOUT,60) LABEL
        let label = self.label;
        self.write_60(&label);
    }
}

impl Page2 {
    /// The body shared by both entry points, with `FLAG` already set.
    fn page(&mut self, lines: i32) -> Option<MesageCall> {
        // 10 IF (LINES .EQ. 0) GO TO 100
        if lines == 0 {
            // 100 OFP = 0 / RETURN
            self.ofp = 0;
            return None;
        }

        // LL = IABS(LINES)
        let ll = lines.abs();

        // IF (SYM-LINE.LT.LL .OR. OFP.NE.0) GO TO 30
        if self.sym - self.line < ll || self.ofp != 0 {
            // 30 PAGE = PAGE + 1
            self.page += 1;
            // TLINE = TLINE + LINE
            self.tline += self.line;
            // LINE = 0
            self.line = 0;

            // IF (TLINE .GT. MAXLIN) GO TO 90
            if self.tline > self.maxlin {
                // 90 MAXLIN = MAXLIN + 3000
                self.maxlin += 3000;
                // CALL MESAGE (-19,TLINE,NAME)
                let call = MesageCall {
                    code: -19,
                    value: self.tline,
                    name: NAME,
                };
                // 100 OFP = 0 / RETURN
                self.ofp = 0;
                return Some(call);
            }

            // IN = DATE(1) is read inside write_heading.
            self.write_heading();

            // LINE = LINE + 4
            self.line += 4;

            // IF (FLAG .LT. 0) GO TO 20
            if self.flag >= 0 {
                // IF (LINES .GT. 0) GO TO 70
                if lines > 0 {
                    // 70 WRITE (NOUT,80)   FORMAT (///)
                    // Three `/` descriptors end three records and the WRITE
                    // itself terminates a fourth.
                    self.out.push_str("\n\n\n\n");
                    // LINE = LINE + 4
                    self.line += 4;
                } else {
                    // WRITE (NOUT,60) (HEAD1(I),I=1,32)
                    let head1 = self.head1;
                    self.write_60(&head1);
                    // WRITE (NOUT,50) (HEAD2(I),I=1,32)
                    let head2 = self.head2;
                    self.write_50(&head2);
                    // WRITE (NOUT,50) (HEAD3(I),I=1,32)
                    let head3 = self.head3;
                    self.write_50(&head3);
                    // LINE = LINE + 4
                    self.line += 4;
                }
            }
        }

        // 20 LINE = LINE + LL
        self.line += ll;

        // 100 OFP = 0 / RETURN
        self.ofp = 0;
        None
    }

    /// Port of `SUBROUTINE PAGE2 ( LINES )`.
    ///
    /// `FLAG = 2`, so a negative `LINES` prints the six-line header and a
    /// positive one prints the three-line header followed by three blanks.
    pub fn page2(&mut self, lines: i32) -> Option<MesageCall> {
        // FLAG = 2
        self.flag = 2;
        self.page(lines)
    }

    /// Port of `ENTRY PAGE3 ( LINES )`.
    ///
    /// `FLAG = -3`, so only the three-line header is printed and no blank
    /// lines follow it, whatever the sign of `LINES`.
    pub fn page3(&mut self, lines: i32) -> Option<MesageCall> {
        // FLAG = -3
        self.flag = -3;
        self.page(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::{a2, a3, a4, Page2, HEADING_LEN};

    /// Build one 128-character heading the way the driver does: eight
    /// 16-character words, each `<label> WORD <nn>` blank-padded.
    fn heading(label: &str) -> [i32; HEADING_LEN] {
        let mut text = String::new();
        for i in 1..=8 {
            let word = format!("{} WORD {:02}", label, i);
            text.push_str(&format!("{:<16}", word));
        }
        assert_eq!(text.len(), 4 * HEADING_LEN);
        let bytes = text.as_bytes();
        let mut words = [0i32; HEADING_LEN];
        for (k, word) in words.iter_mut().enumerate() {
            let c = &bytes[4 * k..4 * k + 4];
            *word = i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        }
        words
    }

    /// The driver's fixed base state, with `LINE`/`OFP`/`TLINE` per case.
    fn base(line: i32, ofp: i32, tline: i32) -> Page2 {
        let mut p = Page2::new(
            6,
            60,
            0,
            0,
            line,
            tline,
            1000,
            [7, 4, 95],
            ofp,
            [0, 0, i32::from_le_bytes([b'9', b'5', b' ', b' '])],
            "IBM 3090   ",
            "NOS 2.1",
        );
        p.title = heading("TITLE");
        p.subtit = heading("SUBTITLE");
        p.label = heading("LABEL");
        p.head1 = heading("HEAD1");
        p.head2 = heading("HEAD2");
        p.head3 = heading("HEAD3");
        p
    }

    /// Emit exactly the text produced by `parity/drivers/page2.f`.
    fn driver_output() -> String {
        // (LINE, OFP, TLINE, is_page3, LINES) per case, in driver order.
        let cases: [(i32, i32, i32, bool, i32); 8] = [
            (0, 0, 0, false, 0),
            (0, 0, 0, false, 5),
            (58, 0, 0, false, 5),
            (58, 0, 0, false, -5),
            (0, 1, 0, false, 5),
            (58, 0, 999, false, 5),
            (58, 0, 0, true, 5),
            (58, 0, 0, true, -5),
        ];

        let mut out = String::new();
        for (k, &(line, ofp, tline, is_page3, lines)) in cases.iter().enumerate() {
            let k = k + 1;
            let mut p = base(line, ofp, tline);

            out.push_str(&format!("--- CASE {} BEGIN ---\n", k));
            let call = if is_page3 {
                p.page3(lines)
            } else {
                p.page2(lines)
            };
            out.push_str(&p.out);
            if let Some(c) = call {
                out.push_str(&format!(
                    "MESAGE CALLED {:4}{:8}{:12}{:12}\n",
                    c.code, c.value, c.name[0], c.name[1]
                ));
            }
            out.push_str(&format!(
                "--- CASE {} END PAGE={:4} LINE={:4} TLINE={:6} MAXLIN={:6} OFP={:2}\n",
                k, p.page, p.line, p.tline, p.maxlin, p.ofp
            ));
        }
        out
    }

    #[test]
    fn page2_parity() {
        let golden = include_str!("../../../../parity/golden/page2.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "PAGE2 output diverges from Fortran golden");
    }

    #[test]
    fn a4_and_a3_decode_little_endian_words() {
        let word = i32::from_le_bytes([b'A', b'B', b'C', b'D']);
        assert_eq!(a4(word), "ABCD");
        assert_eq!(a3(word), "ABC");
        assert_eq!(a2(word), "AB");
    }

    #[test]
    fn page2_zero_lines_only_clears_ofp() {
        let mut p = base(0, 1, 0);
        assert_eq!(p.page2(0), None);
        assert_eq!(p.out, "");
        assert_eq!(p.ofp, 0);
        assert_eq!(p.line, 0);
        assert_eq!(p.page, 0);
    }

    #[test]
    fn page2_advances_line_when_the_page_has_room() {
        let mut p = base(0, 0, 0);
        assert_eq!(p.page2(5), None);
        assert_eq!(p.out, "");
        assert_eq!(p.line, 5);
        assert_eq!(p.page, 0);
        assert_eq!(p.tline, 0);
    }

    #[test]
    fn page2_positive_lines_print_three_line_header_plus_blanks() {
        let mut p = base(58, 0, 0);
        assert_eq!(p.page2(5), None);
        // 4 header lines + 4 for the blank block + 5 requested.
        assert_eq!(p.line, 13);
        assert_eq!(p.page, 1);
        assert_eq!(p.tline, 58);
        // The three-line header is followed by three blank records.
        assert!(p.out.ends_with("\n\n\n\n"));
        assert!(!p.out.contains("HEAD1 WORD"));
    }

    #[test]
    fn page2_negative_lines_print_the_six_line_header() {
        let mut p = base(58, 0, 0);
        assert_eq!(p.page2(-5), None);
        assert_eq!(p.line, 13);
        assert!(p.out.contains("HEAD1 WORD 01"));
        assert!(p.out.contains("HEAD2 WORD 01"));
        assert!(p.out.contains("HEAD3 WORD 01"));
    }

    #[test]
    fn page3_prints_only_the_three_line_header() {
        for lines in [5, -5] {
            let mut p = base(58, 0, 0);
            assert_eq!(p.page3(lines), None);
            // 4 header lines + 5 requested, no blank block.
            assert_eq!(p.line, 9);
            assert!(!p.out.contains("HEAD1 WORD"));
            assert!(!p.out.ends_with("\n\n\n\n"));
        }
    }

    #[test]
    fn page2_bumps_maxlin_and_calls_mesage_when_tline_exceeds_it() {
        let mut p = base(58, 0, 999);
        let call = p.page2(5).expect("MESAGE must be called");
        assert_eq!(call.code, -19);
        assert_eq!(call.value, 1057);
        assert_eq!(call.name, super::NAME);
        assert_eq!(p.maxlin, 4000);
        assert_eq!(p.line, 0);
        assert_eq!(p.out, "");
    }

    #[test]
    fn page2_heading_carries_the_assembled_ahead_string() {
        let mut p = base(58, 0, 0);
        p.page2(5);
        // FCHAR = (18-3-3)/2+1 = 7, so the A2 year lands at columns 7..8 and
        // the machine string starts at column 10.
        assert!(p.out.contains(" /      95 IBM NOS NASTRAN      / JUL  4, 95 / PAGE     1\n"));
    }
}
