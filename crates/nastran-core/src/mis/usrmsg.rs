//! Port of `mis/usrmsg.f` — print the indicated user level error message.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE USRMSG (I)
//! C
//! C     USRMSG WILL PRINT THE INDICATED USER LEVEL ERROR MESSAGE
//! C
//!       INTEGER         A,B,C,D,E,F,UO,UM,US,UR,UL,L,P1,P2,OUTTAP,BLANK,
//!      1                BCD(5)
//!       DIMENSION       ITYPE(6),LIST(10),ICRIGD(4),NAME(2)
//!       CHARACTER       QUAD4*6,TRIA3*6,INTER*8,EXTER*8,EXIN*8
//!       CHARACTER       UFM*23,UWM*25,UIM*29,SFM*25,SWM*27
//!       COMMON /XMSSG / UFM,UWM,UIM,SFM,SWM
//!       COMMON /SYSTEM/ SYSBUF,OUTTAP
//!       COMMON /MACHIN/ MACH
//!       COMMON /MSGX  / N,M,MSG(4,1)
//!       DATA    BLANK / 3H   /, LIMIT / 234  /, I2015 / 0       /
//!       ...
//! ```
//!
//! `USRMSG` is a pure dispatcher over the message number `L = MSG(2,I)`: it
//! selects a paging hint, then writes one of 234 fixed message texts to
//! `OUTTAP` with the operands `P1 = MSG(3,I)` and `P2 = MSG(4,I)`.
//!
//! # What is ported and what is injected
//!
//! The four routines `USRMSG` calls out to are not part of this ticket, so they
//! are injected through [`UsrmsgHost`]:
//!
//! * `PAGE2` — paging/heading, a separate module. The port only computes the
//!   line count `J` it would pass and hands it to the host.
//! * `MESAGE` — the fatal-message queue. Called with `(-7, 0, NAME)` on the
//!   illegal-message-number path.
//! * `SSWTCH` / `ERRTRC` — the DIAG-1 traceback hook on the fatal path.
//!
//! Everything else — the message table, the operand arithmetic, the `I2015`
//! counter, the `A4`-on-integer type punning and the one format-reversion
//! quirk — is reproduced verbatim.
//!
//! # Faithfulness notes
//!
//! * `I2015` is a `DATA`-initialised local in the Fortran, so it is `SAVE`d
//!   across calls. It lives in [`UsrmsgState::i2015`] here.
//! * Several formats edit `P1`/`P2` with an `A4` descriptor even though they
//!   are `INTEGER`. gfortran transfers the four bytes of the integer, so
//!   [`a4i`] reinterprets the `i32` as four little-endian bytes, matching the
//!   pinned little-endian baseline.
//! * Statement `102` passes three operands to format `2020`, which has only two
//!   data descriptors. The original therefore reverts the format and emits a
//!   second record; that record is reproduced here.
//! * Records are written with their Fortran carriage-control character intact
//!   (`'0'` for the message prefixes, `'1'`/`' '` elsewhere), exactly as
//!   gfortran writes them to a redirected unit.

/// `LIMIT` — the highest message number the table covers.
pub const LIMIT: i32 = 234;

/// `LIST` — message numbers that get the three-line paging hint.
const LIST: [i32; 10] = [15, 41, 79, 103, 117, 137, 199, 211, 212, 215];

/// `ITYPE` — `DARE`/`A`, `DELA`/`Y`, `DPHA`/`SE`, used by message 2071.
const ITYPE: [&str; 6] = ["DARE", "A   ", "DELA", "Y   ", "DPHA", "SE  "];

/// `ICRIGD` — the rigid element type letter, used by message 2192.
const ICRIGD: [&str; 4] = ["1", "2", "3", "R"];

/// `BCD` — the set-name fragments used by message 2101.
const BCD: [&str; 5] = ["  UM", "  US", "  UO", "UAUR", "UAUL"];

/// `BLANK` — `3H   ` edited with `A4` prints as four blanks.
const BLANK: &str = "    ";

/// `INTER` / `EXTER` — the `EXIN` values used by message 2015.
const INTER: &str = "INTERNAL";
const EXTER: &str = "EXTERNAL";

/// `QUAD4` / `TRIA3` — the element names used by messages 3223-3228.
const QUAD4: &str = "CQUAD4";
const TRIA3: &str = "CTRIA3";

/// `AX` / `RG` — the element kinds used by message 2218.
const AX: &str = "AX";
const RG: &str = "RG";

/// `NAME` — `4HUSRM,4HSG`, passed to `MESAGE` on the illegal-input path.
pub const NAME: &str = "USRMSG  ";

/// The five message prefixes from `COMMON /XMSSG/`.
///
/// The defaults are the ones `semdbd.f` installs, including the leading `'0'`
/// carriage-control character.
#[derive(Clone, Debug)]
pub struct Xmssg {
    /// `UFM*23` — `'0*** USER FATAL MESSAGE'`.
    pub ufm: String,
    /// `UWM*25` — `'0*** USER WARNING MESSAGE'`.
    pub uwm: String,
    /// `UIM*29` — `'0*** USER INFORMATION MESSAGE'`.
    pub uim: String,
    /// `SFM*25` — `'0*** SYSTEM FATAL MESSAGE'`.
    pub sfm: String,
    /// `SWM*27` — `'0*** SYSTEM WARNING MESSAGE'`.
    pub swm: String,
}

impl Default for Xmssg {
    fn default() -> Self {
        Xmssg {
            ufm: "0*** USER FATAL MESSAGE".to_string(),
            uwm: "0*** USER WARNING MESSAGE".to_string(),
            uim: "0*** USER INFORMATION MESSAGE".to_string(),
            sfm: "0*** SYSTEM FATAL MESSAGE".to_string(),
            swm: "0*** SYSTEM WARNING MESSAGE".to_string(),
        }
    }
}

/// The `SAVE`d state `USRMSG` carries between calls.
///
/// `i2015` is the `DATA I2015 /0/` counter that throttles message 2015; `out`
/// stands in for the `OUTTAP` unit.
#[derive(Clone, Debug)]
pub struct UsrmsgState {
    /// `COMMON /XMSSG/`.
    pub xmssg: Xmssg,
    /// `COMMON /MACHIN/ MACH` — machine type; `> 4` enables the traceback hook.
    pub mach: i32,
    /// `DATA I2015 /0/` — number of message 2015s seen so far.
    pub i2015: i32,
    /// Everything written to `OUTTAP`, one record per line.
    pub out: String,
}

impl Default for UsrmsgState {
    fn default() -> Self {
        UsrmsgState {
            xmssg: Xmssg::default(),
            mach: 5,
            i2015: 0,
            out: String::new(),
        }
    }
}

impl UsrmsgState {
    /// Append one record to the `OUTTAP` stream.
    fn rec(&mut self, s: &str) {
        self.out.push_str(s);
        self.out.push('\n');
    }
}

/// The external routines `USRMSG` calls, injected so the port stays testable.
pub trait UsrmsgHost {
    /// `CALL PAGE2 (J)` — `J` is the number of lines the message will occupy.
    fn page2(&mut self, lines: i32);
    /// `CALL MESAGE (NO, PARM, NAME)` — the fatal-message queue.
    fn mesage(&mut self, no: i32, parm: i32, name: &str);
    /// `CALL SSWTCH (1, J)` — returns the DIAG 1 switch.
    fn sswtch(&mut self, i: i32) -> i32;
    /// `CALL ERRTRC (NAME, L)` — the DIAG 1 error traceback.
    fn errtrc(&mut self, name: &str, l: i32);
}

/// A host that does nothing, for callers that do not care about the hooks.
#[derive(Clone, Copy, Debug, Default)]
pub struct NullHost;

impl UsrmsgHost for NullHost {
    fn page2(&mut self, _lines: i32) {}
    fn mesage(&mut self, _no: i32, _parm: i32, _name: &str) {}
    fn sswtch(&mut self, _i: i32) -> i32 {
        0
    }
    fn errtrc(&mut self, _name: &str, _l: i32) {}
}

/// Fortran `Iw` edit descriptor: right-justified, `*`-filled on overflow.
fn iw(v: i32, w: usize) -> String {
    let s = v.to_string();
    if s.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// Fortran `Aw` edit descriptor: left-justified, blank-padded, truncated.
fn aw(s: &str, w: usize) -> String {
    let mut out: String = s.chars().take(w).collect();
    while out.len() < w {
        out.push(' ');
    }
    out
}

/// `A4` applied to an `INTEGER` — gfortran transfers the four bytes of the
/// value. The pinned baseline is little-endian, so the bytes come out in
/// increasing address order.
fn a4i(v: i32) -> String {
    v.to_le_bytes().iter().map(|&b| b as char).collect()
}

/// `Aw` applied to an `INTEGER` — the four transferred bytes are right-justified
/// in the field, which is what gfortran does for the `A25` reversion record of
/// statement 102.
fn a4i_w(v: i32, w: usize) -> String {
    let s = a4i(v);
    if s.len() >= w {
        s.chars().take(w).collect()
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// `SUBROUTINE USRMSG (I)`.
///
/// `msg` is the four-word record `MSG(1..4,I)` from `COMMON /MSGX/`:
/// `msg[0]` is the message number `NO`, `msg[1]` is `L`, `msg[2]` is `P1` and
/// `msg[3]` is `P2`. The Fortran only reads the last three.
pub fn usrmsg(state: &mut UsrmsgState, host: &mut dyn UsrmsgHost, msg: &[i32; 4]) {
    let l = msg[1];
    let mut p1 = msg[2];
    let p2 = msg[3];

    // IF (L.LE.0 .OR. L.GT.LIMIT) GO TO 9000
    if l <= 0 || l > LIMIT {
        // 9000 WRITE (OUTTAP,9001) L
        state.rec(&format!("0IMPROPER USRMSG NO.{}", iw(l, 20)));
        // CALL MESAGE (-7,0,NAME)
        host.mesage(-7, 0, NAME);
        return;
    }

    // DO 800 J = 1,10 / IF (L .EQ. LIST(J)) GO TO 810
    let mut j = 2;
    let mut listed = false;
    for &v in LIST.iter() {
        if l == v {
            listed = true;
            break;
        }
    }
    if listed {
        // 810 J = 3
        j = 3;
    } else {
        // J = 2 / IF (L .EQ. 92) J = 4 / IF (L .NE. 15) GO TO 820
        if l == 92 {
            j = 4;
        }
        if l == 15 {
            // J = 3 / IF (I2015 .GT. 4) J = 1 / IF (I2015 .GE. 31) J = 0
            j = 3;
            if state.i2015 > 4 {
                j = 1;
            }
            if state.i2015 >= 31 {
                j = 0;
            }
        }
    }
    // 820 CALL PAGE2 (J)
    host.page2(j);

    // LOCAL = L - 120 / IF (LOCAL .GT. 0) GO TO 830
    let fatal = emit(state, l, &mut p1, p2);

    // 5500 IF (MACH .LE. 4) GO TO 5600
    if fatal && state.mach > 4 {
        // CALL SSWTCH (1,J) / IF (J .EQ. 1) CALL ERRTRC ('USRWRT  ',L)
        if host.sswtch(1) == 1 {
            host.errtrc("USRWRT  ", l);
        }
    }
    // 5600 RETURN
}

/// Emit the message selected by `l`.
///
/// Returns `true` when the Fortran branches to `5500` (the fatal path, which
/// may call the DIAG-1 traceback) and `false` when it branches to `5600`.
///
/// `p1` is `&mut` because message 15 overwrites it with `P2` when `P2` is
/// non-zero, exactly as the oracle does.
fn emit(state: &mut UsrmsgState, l: i32, p1: &mut i32, p2: i32) -> bool {
    let ufm = state.xmssg.ufm.clone();
    let uwm = state.xmssg.uwm.clone();
    let uim = state.xmssg.uim.clone();
    let sfm = state.xmssg.sfm.clone();
    let swm = state.xmssg.swm.clone();
    let p1v = *p1;

    // The `5000` catch-all: `'0*** UNASSIGNED MESSAGE (L=',I3,'), P1=',I20,
    // ', P2=',I9`.
    let unassigned = |state: &mut UsrmsgState| {
        state.rec(&format!(
            "0*** UNASSIGNED MESSAGE (L={}), P1={}, P2={}",
            iw(l, 3),
            iw(p1v, 20),
            iw(p2, 9)
        ));
    };

    if l == 1 {
        state.rec(&format!(
            "{}{}{}",
            aw(&ufm, 23),
            " 2001, SEQGP CARD REFERENCES UNDEFINED GRID POINT",
            iw(p1v, 9)
        ));
        return true;
    }
    if l == 2 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&sfm, 25),
            " 2002, GRID POINT",
            iw(p1v, 9),
            " NOT IN EQEXIN"
        ));
        return true;
    }
    if l == 3 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2003, COORDINATE SYSTEM",
            iw(p2, 9),
            " REFERENCES UNDEFINED GRID POINT",
            iw(p1v, 9)
        ));
        return true;
    }
    if l == 4 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2004, COORDINATE SYSTEM",
            iw(p2, 9),
            " REFERENCES UNDEFINED COORDINATE SYSTEM",
            iw(p1v, 9)
        ));
        return true;
    }
    if l == 5 {
        state.rec(&format!(
            "{}{}",
            aw(&sfm, 25),
            " 2005, INCONSISTENT COORDINATE SYSTEM DEFINITION"
        ));
        return true;
    }
    if l == 6 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2006, INTERNAL GRID POINT",
            iw(p1v, 9),
            " REFERENCES UNDEFINED COORDINATE SYSTEM",
            iw(p2, 9)
        ));
        return true;
    }
    if l == 7 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2007, ELEMENT",
            iw(p1v, 12),
            " REFERENCES UNDEFINED GRID POINT",
            iw(p2, 12)
        ));
        return true;
    }
    if l == 8 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2008, LOAD SET",
            iw(p1v, 9),
            " REFERENCES UNDEFINED GRID POINT",
            iw(p2, 9)
        ));
        return true;
    }
    if l == 9 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2009, TEMP SET",
            iw(p1v, 9),
            " REFERENCES UNDEFINED GRID POINT",
            iw(p2, 9)
        ));
        return true;
    }
    if l == 10 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2010, ELEMENT",
            iw(p1v, 9),
            " REFERENCES UNDEFINED PROPERTY",
            iw(p2, 9)
        ));
        return true;
    }
    if l == 11 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2011, NO PROPERTY CARD FOR ELEMENT TYPE - C",
            a4i(p1v),
            a4i(p2)
        ));
        return true;
    }
    if l == 12 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2012, GRID POINT",
            iw(p1v, 9),
            " SAME AS SCALAR POINT"
        ));
        return true;
    }
    if l == 13 {
        state.rec(&format!(
            "{}{}",
            aw(&uwm, 25),
            " 2013, NO STRUCTURAL ELEMENTS EXIST"
        ));
        return false;
    }
    if l == 14 {
        state.rec(&format!(
            "{}{}",
            aw(&ufm, 23),
            " 2014, LOGIC ERROR IN ECPT CONSTRUCTION"
        ));
        return true;
    }
    if l == 15 {
        // 15 I2015 = I2015 + 1
        state.i2015 += 1;
        // IF (I2015 .EQ. 30) WRITE (OUTTAP,1152)
        if state.i2015 == 30 {
            state.rec("           :");
            state.rec("           :");
            state.rec("       AND MORE");
        }
        // IF (I2015 .GE. 30) GO TO 5600
        if state.i2015 >= 30 {
            return false;
        }
        // IF (I2015 .EQ. 4) WRITE (OUTTAP,1153)
        if state.i2015 == 4 {
            state.rec("");
        }
        // EXIN = INTER / IF (P2 .NE. 0) EXIN = EXTER
        let exin = if p2 != 0 { EXTER } else { INTER };
        // IF (P2 .NE. 0) P1 = P2
        if p2 != 0 {
            *p1 = p2;
        }
        let p1n = *p1;
        if state.i2015 <= 3 {
            // 1150 FORMAT (A25,' 2015, EITHER NO ELEMENTS CONNECTED TO ',
            //      A8,' GRID POINT',I9, /5X,'OR IT IS CONNECTED TO A RIGID
            //      ELEMENT OR A GENERAL ELEMENT.')
            state.rec(&format!(
                "{}{}{}{}{}",
                aw(&uwm, 25),
                " 2015, EITHER NO ELEMENTS CONNECTED TO ",
                aw(exin, 8),
                " GRID POINT",
                iw(p1n, 9)
            ));
            state.rec("     OR IT IS CONNECTED TO A RIGID ELEMENT OR A GENERAL ELEMENT.");
        } else {
            // 1151 FORMAT (A25,' 2015, ',A8,' GRID PT.',I9,' NOT CONNECTED')
            state.rec(&format!(
                "{}{}{}{}{}{}",
                aw(&uwm, 25),
                " 2015, ",
                aw(exin, 8),
                " GRID PT.",
                iw(p1n, 9),
                " NOT CONNECTED"
            ));
        }
        return false;
    }
    if l == 16 {
        state.rec(&format!(
            "{}{}",
            aw(&ufm, 23),
            " 2016, NO MATERIAL PROPERTIES EXIST"
        ));
        return true;
    }
    if l == 17 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2017, MATS1 CARD REFERENCES UNDEFINED MAT1",
            iw(p1v, 9),
            " CARD"
        ));
        return true;
    }
    if l == 18 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2018, MATS2 CARD REFERENCES UNDEFINED MAT2",
            iw(p1v, 9),
            " CARD"
        ));
        return true;
    }
    if l == 19 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2019, MATT1 CARD REFERENCES UNDEFINED MAT1",
            iw(p1v, 9),
            " CARD"
        ));
        return true;
    }
    if l == 20 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2020, MATT2 CARD REFERENCES UNDEFINED MAT2",
            iw(p1v, 9),
            " CARD"
        ));
        return true;
    }
    if l == 21 {
        state.rec(&format!(
            "{}{}",
            aw(&ufm, 23),
            " 2021, BAD GMMAT- CALLING SEQUENCE"
        ));
        return true;
    }
    if l == 22 {
        state.rec(&format!(
            "{}{}",
            aw(&ufm, 23),
            " 2022, SMA-B SCALAR POINT INSERTION LOGIC ERROR"
        ));
        return true;
    }
    if l == 23 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2023, DETCK UNABLE TO FIND PIVOT POINT",
            iw(p1v, 9),
            " IN GPCT"
        ));
        return true;
    }
    if l == 24 {
        state.rec("0*** UNDEFINED MESSAGE 2024");
        return false;
    }
    if l == 25 {
        state.rec(&format!(
            "{}{}{}",
            aw(&ufm, 23),
            " 2025, UNDEFINED COORDINATE SYSTEM",
            iw(p1v, 9)
        ));
        return true;
    }
    if l == 26 {
        state.rec(&format!(
            "{}{}{}{}",
            aw(&ufm, 23),
            " 2026,ELEMENT",
            iw(p1v, 9),
            " GEOMETRY YIELDS UNREASONABLE MATRIX"
        ));
        return true;
    }
    if l == 27 {
        state.rec(&format!(
            "{}{}{}{}{}",
            aw(&ufm, 23),
            " 2027,ELEMENT",
            iw(p1v, 9),
            " HAS INTERIOR ANGLE GREATER THAN 180 DEG. AT GRID POINT",
            iw(p2, 9)
        ));
        return true;
    }
    if l == 28 {
        state.rec(&format!(
            "{}{}{}",
            aw(&ufm, 23),
            " 2028, SMA3A ERROR NO.",
            iw(p1v, 9)
        ));
        return true;
    }
    if l == 29 {
        state.rec(&format!(
            "{}{}{}",
            aw(&ufm, 23),
            " 2029, UNDEFINED TEMPERATURE SET",
            iw(p1v, 9)
        ));
        return true;
    }
    if l == 30 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2030, BAD GPTT"));
        return true;
    }
    if l == 31 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2031, ELEMENT", iw(p1v, 9), " UNACCEPTABLE GEOMETRY"));
        return true;
    }
    if l == 32 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2032, ELEMENT", iw(p1v, 9), " UNACCEPTABLE GEOMETRY"));
        return true;
    }
    if l == 33 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2033, SINGULAR H-MATRIX FOR ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 34 {
        state.rec(&format!("{}{}{}{}", aw(&sfm, 25), " 2034, ELEMENT", iw(p1v, 9), " SIL-S DO NOT MATCH PIVOT"));
        return true;
    }
    if l == 35 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2035, QUADRILATERAL", iw(p1v, 9), " INTERIOR ANGLE GREATER THAN 180 DEG."));
        return true;
    }
    if l == 36 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2036, SINGULAR MATRIX FOR ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 37 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2037, BAD ELEMENT", iw(p1v, 9), " GEOMETRY"));
        return true;
    }
    if l == 38 {
        state.rec(&format!("{}{}{}", aw(&sfm, 25), " 2038, SINGULAR MATRIX FOR ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 39 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2039, ZERO SLANT LENGTH FOR HARMONIC", iw(p2, 9), " OF CCONEAX", iw(p1v, 9)));
        return true;
    }
    if l == 40 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2040, SINGULAR MATRIX FOR ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 41 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2041, A MATT1, MATT2, MATT3, OR MATS1 CARD REFERENCES TABLE NUMBER", iw(p1v, 9), " WHICH IS NOT DEFINED ON"));
        state.rec("     A TABLEM1, TABLEM2, TABLEM3, TABLEM4, OR TABLES1 CARD.");
        return true;
    }
    if l == 42 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2042, MISSING MATERIAL TABLE", iw(p2, 9), " FOR ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 43 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2043, MISSING MATERIAL TABLE", iw(p1v, 9)));
        return true;
    }
    if l == 44 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2044, UNDEFINED TEMPERATURE SET", iw(p1v, 9)));
        return true;
    }
    if l == 45 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2045, TEMPERATURE UNDEFINED AT GRID POINT WITH INTERNAL INDEX", iw(p1v, 9)));
        return true;
    }
    if l == 46 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2046, UNDEFINED ELEMENT DEFORMATION SET", iw(p1v, 9)));
        return true;
    }
    if l == 47 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2047, UNDEFINED MULTI-POINT CONSTRAINT SET", iw(p1v, 9)));
        return true;
    }
    if l == 48 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2048, UNDEFINED GRID POINT", iw(p1v, 9), " IN MULTI-POINT CONSTRAINT SET", iw(p2, 9)));
        return true;
    }
    if l == 49 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2049, UNDEFINED GRID POINT", iw(p1v, 9), " REFERENCED ON AN ASET, ASET1, OMIT OR OMIT1 CARD."));
        return true;
    }
    if l == 50 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2050, UNDEFINED GRID POINT", iw(p1v, 9), " HAS A SUPPORT COORDINATE"));
        return true;
    }
    if l == 51 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2051, UNDEFINED GRID POINT", iw(p1v, 9), " IN SINGLE-POINT CONSTRAINT SET", iw(p2, 9)));
        return true;
    }
    if l == 52 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2052, UNDEFINED GRID POINT", iw(p1v, 9), " IN SINGLE-POINT CONSTRAINT SET", iw(p2, 9)));
        return true;
    }
    if l == 53 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2053, UNDEFINED SINGLE-POINT CONSTRAINT SET", iw(p1v, 9)));
        return true;
    }
    if l == 54 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2054, SUPER ELEMENT", iw(p1v, 9), " REFERENCES UNDEFINED SIMPLE ELEMENT", iw(p2, 9)));
        return true;
    }
    if l == 55 {
        state.rec(&format!("{}{}", aw(&sfm, 25), " 2055"));
        return true;
    }
    if l == 56 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2056, UNDEFINED SUPER ELEMENT", iw(p1v, 9), " PROPERTIES"));
        return true;
    }
    if l == 57 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2057, IRRATIONAL SUPER ELEMENT", iw(p1v, 9), " TOPOLOGY"));
        return true;
    }
    if l == 58 {
        state.rec(&format!("{}{}{}{}", aw(&uwm, 25), " 2058, ELEMENT", iw(p1v, 9), " CONTRIBUTES TO THE DAMPING MATRIX WHICH IS PURGED.  IT WILL BE IGNORED."));
        return false;
    }
    if l == 59 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2059, UNDEFINED GRID POINT", iw(p2, 9), " ON SE--BFE CARD FOR SUPER ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 60 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2060, UNDEFINED GRID POINT", iw(p2, 9), " ON QDSEP CARD FOR SUPER ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 61 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2061, UNDEFINED GRID POINT", iw(p2, 9), " ON GENERAL ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 62 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2062, UNDEFINED SUPER ELEMENT PROPERTY", iw(p2, 9), " FOR SUPER ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 63 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2063, TA1C LOGIC ERROR"));
        return true;
    }
    if l == 64 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2064, UNDEFINED EXTRA POINT", iw(p1v, 9), " REFERENCED ON SEQEP CARD"));
        return true;
    }
    if l == 65 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2065, UNDEFINED GRID POINT", iw(p1v, 9), " ON DMIG CARD"));
        return true;
    }
    if l == 66 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2066, UNDEFINED GRID POINT", iw(p1v, 9), " ON RLOAD- OR TLOAD- CARD"));
        return true;
    }
    if l == 68 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2068, UNDEFINED GRID POINT", iw(p1v, 9), " IN TRANSFER FUNCTION SET", iw(p2, 9)));
        return true;
    }
    if l == 69 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2069, UNDEFINED GRID POINT", iw(p1v, 9), " IN TRANSIENT INITIAL CONDITION SET", iw(p2, 9)));
        return true;
    }
    if l == 70 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2070, REQUESTED DMIG MATRIX ", a4i(p1v), a4i(p2), " IS UNDEFINED."));
        return true;
    }
    if l == 72 {
        state.rec(&format!("{}{}{}{}{}", aw(&swm, 27), " 2072, CARD TYPE", iw(p1v, 9), " NOT FOUND ON DATA BLOCK.  BIT POSITION =", iw(p2, 4)));
        return false;
    }
    if l == 73 {
        state.rec(&format!("{}{}{}{}{}", aw(&uim, 29), " 2073, MPYAD METHOD", iw(p1v, 9), " NO. PASSES =", iw(p2, 8)));
        return true;
    }
    if l == 74 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2074, UNDEFINED TRANSFER FUNCTION SET", iw(p1v, 9)));
        return true;
    }
    if l == 75 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2075, IMPROPER KEYWORD ", a4i(p1v), a4i(p2), " FOR APPROACH PARAMETER IN DMAP INSTRUCTION."));
        return true;
    }
    if l == 76 {
        state.rec(&format!("{}{}", aw(&uwm, 25), " 2076, SDR2 OUTPUT DATA BLOCK NO. 1 IS PURGED"));
        return false;
    }
    if l == 77 {
        state.rec(&format!("{}{}", aw(&uwm, 25), " 2077, SDR2 OUTPUT DATA BLOCK NO. 2 IS PURGED"));
        return false;
    }
    if l == 78 {
        state.rec(&format!("{}{}", aw(&uwm, 25), " 2078, SDR2 OUTPUT DATA BLOCK NO. 3 IS PURGED"));
        return false;
    }
    if l == 79 {
        state.rec(&format!("{}{}", aw(&uwm, 25), " 2079, SDR2 FINDS THE -EDT-, -EST-, OR -GPTT- PURGED OR INADEQUATE AND IS THUS NOT PROCESSING"));
        state.rec("     ANY REQUESTS FOR STRESSES OR FORCES.");
        return false;
    }
    if l == 80 {
        state.rec(&format!("{}{}", aw(&uwm, 25), " 2080, SDR2 OUTPUT DATA BLOCK NO. 6 IS PURGED"));
        return false;
    }
    if l == 81 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2081, DIFFERENTIAL STIFFNESS CAPABILITY NOT DEFINED FOR ANY OF THE ELEMENT TYPES IN THE PROBLEM."));
        return true;
    }
    if l == 82 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 83 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2083, NULL DISPLACEMENT VECTOR"));
        return true;
    }
    if l == 84 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2084, DSMG2 LOGIC ERROR", iw(p1v, 9)));
        return true;
    }
    if l == 85 {
        state.rec(&format!("{}{}{}{}{}", aw(&uim, 29), " 2085, ", a4i(p1v), " SPILL, NPVT", iw(p2, 9)));
        return false;
    }
    if l == 86 {
        state.rec(&format!("{}{}{}", aw(&uim, 29), " 2086, SMA2 SPILL, NPVT", iw(p1v, 9)));
        return false;
    }
    if l == 87 {
        state.rec(&format!("{}{}", aw(&sfm, 25), " 2087, ECPT CONTAINS BAD DATA"));
        return true;
    }
    if l == 88 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2088, DUPLICATE TABLE ID", iw(p1v, 9)));
        return true;
    }
    if l == 89 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2089, TABLE", iw(p1v, 9), " UNDEFINED"));
        return true;
    }
    if l == 90 {
        state.rec(&format!("{}{}{}{}", aw(&sfm, 25), " 2090, TABLE DICTIONARY ENTRY", iw(p1v, 9), " MISSING"));
        return true;
    }
    if l == 91 {
        state.rec(&format!("{}{}{}", aw(&sfm, 25), " 2091, PLA3, BAD ESTNL ELEMENT ID", iw(p1v, 9)));
        return true;
    }
    if l == 92 {
        state.rec(&format!("{}{}{}", aw(&swm, 27), " 2092, SDR2 FINDS A SYMMETRY SEQUENCE LENGTH =", iw(p1v, 20)));
        state.rec(&format!("{}{}{}", "     AND AN INSUFFICIENT NUMBER OF VECTORS AVAILABLE=", iw(p2, 21), " WHILE ATTEMPTING TO COMPUTE STRESSES AND FORCES."));
        state.rec("     ALL FURTHER STRESS AND FORCE COMPUTATION TERMINATED.");
        return false;
    }
    if l == 93 {
        state.rec(&format!("{}{}{}{}{}{}", aw(&ufm, 23), " 2093, NOLIN CARD FROM NOLIN SET", iw(p1v, 9), " REFERENCES GRID POINT", iw(p2, 9), " UD SET."));
        return true;
    }
    if l == 94 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 95 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 96 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 97 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 98 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 99 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 100 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 103 {
        state.rec(&format!("{}{}", aw(&sfm, 25), " 2103, SUBROUTINE MAT WAS CALLED WITH INFLAG=2, THE SINE OF THE ANGLE X"));
        state.rec("      MATERIAL ORIENTATION ANGLE, NON-ZERO, BUT SIN(X)**2+COS(X)**2 DIFFERED FROM 1 IN ABSOLUTE VALUE BY MORE THAN .0001");
        return true;
    }
    if l == 104 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2104, UNDEFINED COORDINATE SYSTEM", iw(p1v, 9)));
        return true;
    }
    if l == 105 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2105, PLOAD2 CARD FROM LOAD SET", iw(p1v, 9), " REFERENCES MISSING OR NON-2-D ELEMENT", iw(p2, 9)));
        return true;
    }
    if l == 106 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2106, LOAD CARD DEFINES NON-UNIQUE LOAD SET", iw(p1v, 9)));
        return true;
    }
    if l == 107 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2107, EIG- CARD FROM SET", iw(p1v, 9), " REFERENCES DEPENDENT COORDINATE OF GRID POINT", iw(p2, 9)));
        return true;
    }
    if l == 108 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2108, SPCD ON A POINT NOT IN S SET. GRID", iw(p1v, 9), " COMP.", iw(p2, 9)));
        return true;
    }
    if l == 109 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2109, NO GRID, SCALAR OR EXTRA POINTS DEFINED"));
        return true;
    }
    if l == 110 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 111 {
        state.rec(&format!("{}{}{}{}", aw(&uwm, 25), " 2111, BAR", iw(p1v, 9), " COUPLED BENDING INERTIA SET TO 0.0 IN DIFFERENTIAL STIFFNESS"));
        return false;
    }
    if l == 112 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2112, UNDEFINED TABLE", iw(p1v, 9)));
        return true;
    }
    if l == 113 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2113, MATERIAL", iw(p1v, 9), ", A NON-MAT1 TYPE, IS NOT ALLOWED TO BE STRESS-DEPENDENT"));
        return true;
    }
    if l == 114 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2114, MATT3 CARD REFERENCES UNDEFINED MAT3", iw(p1v, 9), " CARD"));
        return true;
    }
    if l == 115 {
        state.rec(&format!("{}{}{}{}{}{}", aw(&ufm, 23), " 2115, TABLE", iw(p1v, 9), " (TYPE", iw(p2, 9), ") ILLEGAL WITH STRESS-DEPENDENT MATERIAL"));
        return true;
    }
    if l == 116 {
        state.rec(&format!("{}{}{}{}{}", aw(&sfm, 25), " 2116, MATID", iw(p2, 9), " TABLEID", iw(p1v, 9)));
        return true;
    }
    if l == 117 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2117, TEMPERATURE DEPENDENT MATERIAL PROPERTIES ARE NOT PERMISSIBLE"));
        state.rec(&format!("{}{}", "     IN A PIECEWISE LINEAR ANALYSIS PROBLEM.  TEMPERATURE SET =", iw(p1v, 9)));
        return true;
    }
    if l == 118 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 119 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 120 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 121 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 122 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 123 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 124 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 125 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 126 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2126, UNDEFINED MATERIAL FOR ELEMENT", iw(p1v, 9)));
        return true;
    }
    if l == 127 {
        state.rec(&format!("{}{}{}{}", aw(&sfm, 25), " 2127, PLA2 INPUT DATA BLOCK NO.", iw(p1v, 9), " IS PURGED."));
        return true;
    }
    if l == 128 {
        state.rec(&format!("{}{}{}{}", aw(&sfm, 25), " 2128, PLA2 OUTPUT DATA BLOCK NO.", iw(p1v, 9), " IS PURGED."));
        return true;
    }
    if l == 129 {
        state.rec(&format!("{}{}{}", aw(&sfm, 25), " 2129, PLA2, ZERO VECTOR ON APPENDED DATA BLOCK NO.", iw(p1v, 9)));
        return true;
    }
    if l == 130 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2130, ZERO INCREMENTAL DISPLACEMENT VECTOR INPUT TO MODULE PLA2."));
        return true;
    }
    if l == 131 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2131, NON-SCALAR ELEMENT", iw(p1v, 9), " REFERENCES A SCALAR POINT."));
        return true;
    }
    if l == 132 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2132, NON-ZERO SINGLE POINT CONSTRAINT VALUE SPECIFIED BUT DATA BLOCK YS IS PURGED."));
        return true;
    }
    if l == 133 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2133, INITIAL CONDITION IN SET", iw(p1v, 9), " SPECIFIED FOR POINT NOT IN ANALYSIS SET."));
        return true;
    }
    if l == 134 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2134, LOAD SET", iw(p1v, 9), " DEFINED FOR BOTH GRAVITY AND NON-GRAVITY LOADS."));
        return true;
    }
    if l == 135 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2135, DLOAD CARD", iw(p1v, 9), " HAS A DUPLICATE SET ID FOR SET ID", iw(p2, 9)));
        return true;
    }
    if l == 136 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2136, SET ID", iw(p1v, 9), " HAS BEEN DUPLICATED ON A DLOAD, RLOAD1,2 OR TLOAD1,2 CARD."));
        return true;
    }
    if l == 137 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2137, PROGRAM RESTRICTION FOR MODULE ", a4i(p1v), ".  ONLY 360 LOAD SET ID-S."));
        state.rec(&format!("{}{}{}", "     ALLOWED.  DATA CONTAINS", iw(p2, 9), " LOAD SET ID-S."));
        return true;
    }
    if l == 138 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2138, ELEMENT ID NO.", iw(p1v, 9), " IS TOO LARGE"));
        return true;
    }
    if l == 139 {
        state.rec(&format!("{}{}{}{}{}{}", aw(&ufm, 23), " 2139, ELEMENT", iw(p1v, 9), " IN DEFORM SET", iw(p2, 9), " IS UNDEFINED."));
        return true;
    }
    if l == 140 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2140, GRID OR SCALAR POINT ID", iw(p1v, 9), ", EXCEEDING MAX OF 2140000, COULD BE FATAL"));
        return true;
    }
    if l == 141 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 142 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 143 {
        state.rec(&format!("{}{}{}", aw(&ufm, 23), " 2143, SINGULAR JACOBIAN MATRIX FOR ISOPARAMETRIC ELEMENT NO.", iw(p1v, 9)));
        return false;
    }
    if l == 144 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 145 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 146 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 147 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 148 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 149 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 150 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 152 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2193, A REDUNDANT SET OF RIGID BODY MODES WAS SPECIFIED FOR THE GENERAL ELEMENT"));
        return true;
    }
    if l == 153 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2194, A MATRIX D IS SINGULAR IN SUBROUTINE TA1CA"));
        return true;
    }
    if l == 154 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 155 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 156 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 157 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 158 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 159 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 160 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 161 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 162 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 163 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 164 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 165 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 166 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 167 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 168 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 169 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 170 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 171 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 172 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 173 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 174 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 175 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 176 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 177 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 178 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 179 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 180 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 181 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 182 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 183 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 184 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 185 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 186 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 187 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 188 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 189 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 190 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 191 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 192 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 193 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 194 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 195 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 196 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 197 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 198 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2198, INPUT DATA BLOCK", iw(p1v, 9), " HAS BEEN PURGED."));
        return true;
    }
    if l == 199 {
        state.rec(&format!("{}{}", aw(&sfm, 25), " 2199, SUMMARY"));
        state.rec(&format!("{}{}{}", "     ONE OR MORE OF THE ABOVE FATAL ERRORS WAS ENCOUNTERED IN SUBROUTINE ", a4i(p1v), a4i(p2)));
        return true;
    }
    if l == 200 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 201 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 202 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 203 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 204 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 205 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 206 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 207 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 208 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 209 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 210 {
        state.rec(&format!("{}{}{}{}{}{}", "0*** UNASSIGNED MESSAGE (L=", iw(l, 3), "), P1=", iw(p1v, 20), ", P2=", iw(p2, 9)));
        return false;
    }
    if l == 211 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2355, GRID POINT COORDINATES OF ELEMENT", iw(p1v, 9), " ARE IN ERROR."));
        state.rec("     ONE OR MORE OF THE R-COORDINATES ARE ZERO OR NEGATIVE.");
        return true;
    }
    if l == 212 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2364, GRID POINT COORDINATES OF ELEMENT", iw(p1v, 9), " ARE IN ERROR."));
        state.rec("     ONE OR MORE OF THE THETA-COORDINATES ARE NONZERO.");
        return true;
    }
    if l == 213 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2213, MATERIAL ID", iw(p1v, 9), " NOT UNIQUELY DEFINED."));
        return true;
    }
    if l == 214 {
        state.rec(&format!("{}{}{}{}{}{}{}", aw(&ufm, 23), " 2214, MATT", iw(p2, 1), " CARD REFERENCES UNDEFINED MAT", iw(p2, 1), iw(p1v, 9), " CARD"));
        return true;
    }
    if l == 215 {
        state.rec(&format!("{}{}{}{}{}", aw(&ufm, 23), " 2215, UNDEFINED MATERIAL ID", iw(p1v, 9), " WAS REFERENCED BY PROPERTY CARD ID", iw(p2, 9)));
        return true;
    }
    if l == 216 {
        state.rec(&format!("{}{}{}{}{}{}{}", aw(&ufm, 23), " 2216, MATPZT", iw(p2, 1), " CARD REFERENCES UNDEFINED MATPZ", iw(p2, 1), iw(p1v, 9), " CARD"));
        return true;
    }
    if l == 217 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2217, MATPZ1 ID", iw(p1v, 9), " HAS SINGULAR SE MATRIX."));
        return true;
    }
    if l == 218 {
        state.rec(&format!("{}{}{}{}{}{}{}", aw(&ufm, 23), " 2218, ", a4i(p2), aw(AX, 2), " ELEMENT", iw(p1v, 9), " HAS A MAXIMUM TO MINIMUM RADIUS RATIO EXCEEDING 10."));
        state.rec("     ACCURACY OF NUMERICAL INTEGRATION WOULD BE IN DOUBT.");
        return true;
    }
    if l == 219 {
        state.rec(&format!("{}{}", aw(&ufm, 23), " 2219, MAT6 CARDS REQUIRE REPROCESSING. RE-SUBMIT JOB WITH THE FOLLOWING DMAP ALTER (AFTER GP1)"));
        state.rec("");
        state.rec("          ANISOP  GEOM1,EPT,BGPDT,EQEXIN,MPT/MPTA/S,N,ISOP $");
        state.rec("          EQUIV   MPTA,MPT/ISOP $");
        state.rec("");
        return true;
    }
    if l == 220 {
        state.rec(&format!("{}{}", aw(&uim, 29), " 2220, NO APPLICABLE ELEMENT OR SUBCASE DURING OUTPUT SCAN"));
        state.rec(&format!("{}{}{}", "     EITHER NO VALUES OUTSIDE MAX-MIN RANGE OR NOT IN SET SPECIFIED FOR ", a4i(p1v), a4i(p2)));
        return false;
    }
    if l == 221 {
        state.rec(&format!("{}{}{}{}{}{}{}", aw(&ufm, 23), " 2218, ", a4i(p2), aw(RG, 2), " ELEMENT", iw(p1v, 9), " HAS A MAXIMUM TO MINIMUM RADIUS RATIO EXCEEDING 10."));
        state.rec("     ACCURACY OF NUMERICAL INTEGRATION WOULD BE IN DOUBT.");
        return true;
    }
    if l == 222 {
        state.rec(&format!("{}{}{}{}{}{}", aw(&uwm, 25), " 2222, METHOD OF NORMALIZATION ON ", a4i(p1v), " CARD NOT SPECIFIED. DEFAULT OF '", a4i(p2), "' WILL BE USED"));
        return false;
    }
    if l == 223 {
        state.rec(&format!("{}{}{}{}{}", aw(&sfm, 25), " 3223 NO PCOMP, PCOMP1 OR PCOMP2 PROPERTY DATA FOUND FOR ", aw(TRIA3, 6), " ELEMENT ID =", iw(p1v, 9)));
        return true;
    }
    if l == 224 {
        state.rec(&format!("{}{}{}{}{}{}", aw(&ufm, 23), " 2224, ", aw(TRIA3, 6), " ELEMENT ID =", iw(p1v, 9), " HAS ILLEGAL GEOMETRY OR CONNECTIONS"));
        return true;
    }
    if l == 225 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2225, THE X-AXIS OF THE MATERIAL COORDINATE SYSTEM ID =", iw(p2, 9), " HAS NO PROJECTION ON TO THE PLANE OF THE"));
        state.rec(&format!("{}{}{}{}", "     ", aw(TRIA3, 6), " ELEMENT ID =", iw(p1v, 9)));
        return true;
    }
    if l == 226 {
        state.rec(&format!("{}{}{}{}{}{}{}", aw(&ufm, 23), " 2226, ILLEGAL DATA DETECTED ON MATERIAL ID =", iw(p2, 9), " REFERENCED BY ", aw(TRIA3, 6), " ELEMENT ID =", iw(p1v, 9)));
        state.rec("     FOR MID3 APPLICATION");
        return true;
    }
    if l == 227 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2228, THE X-AXIS OF THE STRESS COORDINATE SYSTEM ID =", iw(p2, 9), " HAS NO PROJECTION ON TO THE PLANE OF THE"));
        state.rec(&format!("{}{}{}{}", "     ", aw(TRIA3, 6), " ELEMENT ID =", iw(p1v, 9)));
        return true;
    }
    if l == 228 {
        state.rec(&format!("{}{}{}{}", aw(&sfm, 25), " 3008, INSUFFICIENT MEMORY IS AVAIL ABLE FOR ", aw(TRIA3, 6), " ELEMENTS GENERATION.  RE-RUN JOB WITH AN ADDITIONAL"));
        state.rec("     2000 WORDS OF MEMORY");
        return true;
    }
    if l == 229 {
        state.rec(&format!("{}{}{}{}{}", aw(&sfm, 25), " 3223 NO PCOMP, PCOMP1 OR PCOMP2 PROPERTY DATA FOUND FOR ", aw(QUAD4, 6), " ELEMENT ID =", iw(p1v, 9)));
        return true;
    }
    if l == 230 {
        state.rec(&format!("{}{}{}{}{}{}", aw(&ufm, 23), " 2224, ", aw(QUAD4, 6), " ELEMENT ID =", iw(p1v, 9), " HAS ILLEGAL GEOMETRY OR CONNECTIONS"));
        return true;
    }
    if l == 231 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2225, THE X-AXIS OF THE MATERIAL COORDINATE SYSTEM ID =", iw(p2, 9), " HAS NO PROJECTION ON TO THE PLANE OF THE"));
        state.rec(&format!("{}{}{}{}", "     ", aw(QUAD4, 6), " ELEMENT ID =", iw(p1v, 9)));
        return true;
    }
    if l == 232 {
        state.rec(&format!("{}{}{}{}{}{}{}", aw(&ufm, 23), " 2226, ILLEGAL DATA DETECTED ON MATERIAL ID =", iw(p2, 9), " REFERENCED BY ", aw(QUAD4, 6), " ELEMENT ID =", iw(p1v, 9)));
        state.rec("     FOR MID3 APPLICATION");
        return true;
    }
    if l == 233 {
        state.rec(&format!("{}{}{}{}", aw(&ufm, 23), " 2228, THE X-AXIS OF THE STRESS COORDINATE SYSTEM ID =", iw(p2, 9), " HAS NO PROJECTION ON TO THE PLANE OF THE"));
        state.rec(&format!("{}{}{}{}", "     ", aw(QUAD4, 6), " ELEMENT ID =", iw(p1v, 9)));
        return true;
    }
    if l == 234 {
        state.rec(&format!("{}{}{}{}", aw(&sfm, 25), " 3008, INSUFFICIENT MEMORY IS AVAIL ABLE FOR ", aw(QUAD4, 6), " ELEMENTS GENERATION.  RE-RUN JOB WITH AN ADDITIONAL"));
        state.rec("     2000 WORDS OF MEMORY");
        return true;
    }
    if l == 67 {
        // LDTYPE = P2 / 100000000 / LDSET = P2 - 100000000*LDTYPE
        let ldtype = p2 / 100000000;
        let ldset = p2 - 100000000 * ldtype;
        state.rec(&format!(
            "{}{}{}{}{}{}{}",
            aw(&ufm, 23),
            " 2067, UNDEFINED GRID POINT",
            iw(p1v, 9),
            " IN NONLINEAR (NOLIN",
            iw(ldtype, 1),
            ") LOAD SET",
            iw(ldset, 9)
        ));
        return true;
    }
    if l == 71 {
        // INDEX = P2 / 100000000 / P2 = P2 - 100000000*INDEX / INDEX = 2*INDEX - 1
        let index = p2 / 100000000;
        let p2l = p2 - 100000000 * index;
        let index = 2 * index - 1;
        state.rec(&format!(
            "{}{}{}{}{}{}{}{}",
            aw(&ufm, 23),
            " 2071, DYNAMIC LOAD SET",
            iw(p1v, 9),
            " REFERENCES UNDEFINED ",
            aw(ITYPE[(index - 1) as usize], 4),
            aw(ITYPE[index as usize], 4),
            " SET",
            iw(p2l, 9)
        ));
        return true;
    }
    if l == 101 {
        // J = P2/10 / A = P2 - 10*J / ... / JF = JD/10 / F = JD - 10*JF
        let j = p2 / 10;
        let a = p2 - 10 * j;
        let ja = j / 10;
        let b = j - 10 * ja;
        let jb = ja / 10;
        let c = ja - 10 * jb;
        let jc = jb / 10;
        let d = jb - 10 * jc;
        let jd = jc / 10;
        let e = jc - 10 * jd;
        let jf = jd / 10;
        let f = jd - 10 * jf;
        // K = BLANK / IF (A .NE. 0) K = A
        let um = if b != 0 { BCD[0] } else { BLANK };
        let us = if c != 0 { BCD[1] } else { BLANK };
        let uo = if d != 0 { BCD[2] } else { BLANK };
        let ur = if e != 0 { BCD[3] } else { BLANK };
        let ul = if f != 0 { BCD[4] } else { BLANK };
        if a == 0 {
            // 2011 FORMAT (A23,' 2101B, SCALAR POINT',I9,' ILLEGALLY DEFINED IN ',
            //              'SETS',5(2X,A4))
            state.rec(&format!(
                "{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
                aw(&ufm, 23),
                " 2101B, SCALAR POINT",
                iw(p1v, 9),
                " ILLEGALLY DEFINED IN SETS",
                "  ",
                aw(um, 4),
                "  ",
                aw(us, 4),
                "  ",
                aw(uo, 4),
                "  ",
                aw(ur, 4),
                "  ",
                aw(ul, 4)
            ));
        } else {
            // 2010 FORMAT (A23,' 2101A, GRID POINT',I9,' COMPONENT',I2,
            //              ' ILLEGALLY DEFINED IN SETS',5(2X,A4))
            state.rec(&format!(
                "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}",
                aw(&ufm, 23),
                " 2101A, GRID POINT",
                iw(p1v, 9),
                " COMPONENT",
                iw(a, 2),
                " ILLEGALLY DEFINED IN SETS",
                "  ",
                aw(um, 4),
                "  ",
                aw(us, 4),
                "  ",
                aw(uo, 4),
                "  ",
                aw(ur, 4),
                "  ",
                aw(ul, 4)
            ));
        }
        return true;
    }
    if l == 102 {
        // 2020 FORMAT (A25,' 2102, LEFT HAND MATRIX ROW POSITION',I9,
        //              ' OUT OF RANGE - IGNORED')
        state.rec(&format!(
            "{}{}{}{}",
            aw(&uwm, 25),
            " 2102, LEFT HAND MATRIX ROW POSITION",
            iw(p2, 9),
            " OUT OF RANGE - IGNORED"
        ));
        // Three operands, two data descriptors: the format reverts and the
        // third operand (P1) is edited with A25 on the second record.
        state.rec(&format!(
            "{}{}",
            a4i_w(p1v, 25),
            " 2102, LEFT HAND MATRIX ROW POSITION"
        ));
        return false;
    }
    if l == 151 {
        // INDEX = P2 / 100000000 / P2 = P2 - INDEX*100000000
        let index = p2 / 100000000;
        let p2l = p2 - index * 100000000;
        state.rec(&format!(
            "{}{}{}{}{}{}{}",
            aw(&ufm, 23),
            " 2192, UNDEFINED GRID POINT",
            iw(p1v, 9),
            " IN RIGD",
            aw(ICRIGD[(index - 1) as usize], 1),
            " ELEMENT",
            iw(p2l, 9)
        ));
        return true;
    }

    // 5000 FORMAT ('0*** UNASSIGNED MESSAGE (L=',I3,'), P1=',I20,', P2=',I9)
    unassigned(state);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Host that reproduces the driver's deterministic stubs: `PAGE2` is a
    /// no-op, `SSWTCH` reports DIAG 1 off, and `MESAGE` prints the fixed line
    /// the driver's stub prints.
    #[derive(Default)]
    struct DriverHost {
        out: String,
    }

    impl UsrmsgHost for DriverHost {
        fn page2(&mut self, _lines: i32) {}
        fn mesage(&mut self, no: i32, parm: i32, name: &str) {
            self.out.push_str(&format!(
                "MESAGE NO={:>5} PARM={:>20} NAME={}\n",
                no, parm, name
            ));
        }
        fn sswtch(&mut self, _i: i32) -> i32 {
            0
        }
        fn errtrc(&mut self, _name: &str, _l: i32) {}
    }

    /// `4HABCD` / `4HEFGH` as the little-endian integers the driver stores.
    const ABCD: i32 = 0x4443_4241;
    const EFGH: i32 = 0x4847_4645;

    /// One `CALL USRMSG (N)` with `MSG(1..4) = (-L, L, P1, P2)`, followed by
    /// the host's stub output (only the illegal path produces any).
    fn call(state: &mut UsrmsgState, host: &mut DriverHost, l: i32, p1: i32, p2: i32) {
        usrmsg(state, host, &[-l, l, p1, p2]);
        state.out.push_str(&host.out);
        host.out.clear();
    }

    /// Emits the same fixed-format text as `parity/drivers/usrmsg.f`.
    fn driver_output() -> String {
        let mut state = UsrmsgState::default();
        let mut host = DriverHost::default();

        // CASE 1: every message 1..234 with fixed operands, except the ones
        // whose format edits P1/P2 as A4.
        for l in 1..=234 {
            if matches!(
                l,
                11 | 70 | 75 | 85 | 102 | 137 | 199 | 218 | 220 | 221 | 222
            ) {
                continue;
            }
            call(&mut state, &mut host, l, 12345, 123456789);
        }

        // CASE 2: the A4-on-integer messages, driven with Hollerith operands.
        call(&mut state, &mut host, 11, ABCD, EFGH);
        call(&mut state, &mut host, 70, ABCD, EFGH);
        call(&mut state, &mut host, 75, ABCD, EFGH);
        call(&mut state, &mut host, 85, ABCD, 123456789);
        call(&mut state, &mut host, 102, ABCD, 123456789);
        call(&mut state, &mut host, 137, ABCD, 123456789);
        call(&mut state, &mut host, 199, EFGH, ABCD);
        call(&mut state, &mut host, 220, EFGH, ABCD);
        call(&mut state, &mut host, 222, ABCD, EFGH);

        // CASE 3: message 15 repeated to walk the I2015 counter through the
        // 1150/1151/1153/1152 branches.
        for i in 1..=32 {
            call(&mut state, &mut host, 15, 1000 + i, 0);
        }

        // CASE 4: message 15 with a non-zero P2 (external grid point).
        call(&mut state, &mut host, 15, 2000, 777);

        // CASE 5: message 67, nonlinear load type and set id.
        call(&mut state, &mut host, 67, 42, 200000000 + 42);

        // CASE 6: message 71, all three undefined set types.
        for i in 1..=3 {
            call(&mut state, &mut host, 71, 500 + i, i * 100000000 + 11);
        }

        // CASE 7: message 101, both the 2010 and the 2011 branch.
        call(&mut state, &mut host, 101, 7, 123456789);
        call(&mut state, &mut host, 101, 8, 123456780);

        // CASE 8: message 151, all four rigid element types.
        for i in 1..=4 {
            call(&mut state, &mut host, 151, 600 + i, i * 100000000 + 5);
        }

        // CASE 9: messages 214, 216, 218 and 221 with small P2.
        call(&mut state, &mut host, 214, 900, 3);
        call(&mut state, &mut host, 216, 901, 4);
        call(&mut state, &mut host, 218, 902, ABCD);
        call(&mut state, &mut host, 221, 903, ABCD);

        // CASE 10: messages 223 through 234 (TRIA3 and QUAD4 variants).
        for l in 223..=234 {
            call(&mut state, &mut host, l, 99, 123456789);
        }

        // CASE 11: illegal message numbers take the 9000 path.
        call(&mut state, &mut host, 0, 1, 2);
        call(&mut state, &mut host, 235, 1, 2);
        call(&mut state, &mut host, -3, 1, 2);

        state.out
    }

    #[test]
    fn matches_fortran_golden() {
        let got = driver_output();
        let want = include_str!("../../../../parity/golden/usrmsg.txt");
        assert_eq!(got, want, "USRMSG output differs from Fortran golden");
    }
}
