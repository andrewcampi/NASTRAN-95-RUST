//! Port of `mis/msgwrt.f` — flush the queued messages to the output tape.
//!
//! The Fortran source is:
//!
//! ```text
//!        SUBROUTINE MSGWRT
//!        INTEGER         OUTTAP,NAME(2),POS(2),NEG(2),PNG(2)
//!        DIMENSION       XMSG(4,1),IPAG(2)
//!        CHARACTER       UFM*23,UWM*25,UIM*29,SFM*25,SWM*27
//!        COMMON /XMSSG / UFM,UWM,UIM,SFM,SWM
//!        COMMON /MACHIN/ MACH
//!        COMMON /SYSTEM/ SYSBUF,OUTTAP
//!        COMMON /MSGX  / N,M,MSG(4,1)
//!        EQUIVALENCE     (XMSG(1,1),MSG(1,1))
//!        DATA   POS,NEG/ 4HWARN,4HING ,4HFATA,4HL    /
//!        DATA   NMSGS  / 117/ , IPAG / 4H PAG,4HE2   /
//!        DO 99 I = 1,N
//!        L = IABS(MSG(1,I))
//!        ...
//! ```
//!
//! `MSGWRT` is the second half of the message substrate: `MESAGE`/`USRMSG`
//! queue `(number, parameter, P1, P2)` quadruples in `COMMON /MSGX/`, and
//! `MSGWRT` walks the queue, selects the `FORMAT` for each message number and
//! writes it to `OUTTAP`.  The routine owns no arithmetic; it is a dispatch
//! table over 117 message numbers plus a 47-entry GINO error table.
//!
//! Faithfulness notes:
//!
//! * `MSG(4,1)` is column-major, so the four words of message `i` are
//!   contiguous.  [`MsgwrtState::msg`] stores one `[i32; 4]` per message.
//! * `XMSG` is the `REAL` overlay of the `INTEGER` `MSG` array.  The four
//!   `E`-format messages (`134`, `135`, `142`, `154`, `158`) therefore edit
//!   the *bit pattern* of an integer word as a `REAL*4`; [`f32_from_word`]
//!   performs that reinterpretation.
//! * The computed `GO TO` at label 210 is indexed by `L - 70`; a value
//!   outside `1..47` (only `L = 0` can reach it) falls through to label 226,
//!   which is what the port does.
//! * `PAGE2`, `FNAME`, `MSGUNI`, `USRMSG` and `ERRTRC` are separate modules.
//!   They are reached through [`MsgwrtHost`] so the port stays a pure
//!   function of its inputs and the driver can pin their behaviour.
//!
//! The Fortran remains the oracle; `parity/golden/msgwrt.txt` is captured
//! from `parity/drivers/msgwrt.f` built against the pinned baseline.

use crate::mis::usrmsg::Xmssg;

/// `DATA NMSGS / 117/` — the highest message number with a `FORMAT`.
pub const NMSGS: i32 = 117;

/// `DATA POS / 4HWARN, 4HING /` — the `2A4` "WARNING" tag.
pub const POS: [i32; 2] = [a4("WARN"), a4("ING ")];

/// `DATA NEG / 4HFATA, 4HL    /` — the `2A4` "FATAL" tag.
pub const NEG: [i32; 2] = [a4("FATA"), a4("L   ")];

/// `DATA IPAG / 4H PAG, 4HE2   /` — the page-header sentinel.
pub const IPAG: [i32; 2] = [a4(" PAG"), a4("E2  ")];

/// Pack four ASCII bytes into the `INTEGER` word a `4H` Hollerith constant
/// produces on a little-endian machine.
///
/// Fortran `4HABCD` stores `'A'` in the low-order byte, so the word is
/// `A | B<<8 | C<<16 | D<<24`.
pub const fn a4(s: &str) -> i32 {
    let b = s.as_bytes();
    (b[0] as i32) | ((b[1] as i32) << 8) | ((b[2] as i32) << 16) | ((b[3] as i32) << 24)
}

/// Reinterpret an `INTEGER` word as the `REAL*4` the `XMSG` overlay sees.
pub fn f32_from_word(word: i32) -> f32 {
    f32::from_bits(word as u32)
}

/// The `SAVE`d state `MSGWRT` reads and writes.
///
/// `n`/`m`/`msg` are `COMMON /MSGX/`; `mach` is `COMMON /MACHIN/`; `outtap`
/// is the second word of `COMMON /SYSTEM/`; `xmssg` is `COMMON /XMSSG/`.
/// `out` stands in for the `OUTTAP` unit.
#[derive(Clone, Debug)]
pub struct MsgwrtState {
    /// `COMMON /XMSSG/` — the five message prefixes.
    pub xmssg: Xmssg,
    /// `COMMON /MACHIN/ MACH`.
    pub mach: i32,
    /// `COMMON /SYSTEM/ OUTTAP`.
    pub outtap: i32,
    /// `COMMON /MSGX/ N` — number of queued messages.
    pub n: i32,
    /// `COMMON /MSGX/ M` — queue capacity.
    pub m: i32,
    /// `COMMON /MSGX/ MSG(4,1)` — one `[MSG(1,i), MSG(2,i), MSG(3,i), MSG(4,i)]`
    /// per queued message.
    pub msg: Vec<[i32; 4]>,
    /// Bytes written to `OUTTAP`.
    pub out: String,
}

impl Default for MsgwrtState {
    fn default() -> Self {
        MsgwrtState {
            xmssg: Xmssg::default(),
            mach: 0,
            outtap: 6,
            n: 0,
            m: 0,
            msg: Vec::new(),
            out: String::new(),
        }
    }
}

impl MsgwrtState {
    /// Append one record to the `OUTTAP` unit.
    fn rec(&mut self, s: &str) {
        self.out.push_str(s);
        self.out.push('\n');
    }

    /// Append raw text (a host module's records) to the `OUTTAP` unit.
    fn raw(&mut self, s: &str) {
        self.out.push_str(s);
    }
}

/// The external modules `MSGWRT` calls.
///
/// Each method stands in for a `CALL` in the Fortran.  `page2` and `msguni`
/// write to the same unit as `MSGWRT`; `fname` returns the two-word data-set
/// name; `usrmsg` re-dispatches message 30; `errtrc` records a traceback.
pub trait MsgwrtHost {
    /// `CALL PAGE2 (4)` — returns the records written to `OUTTAP`.
    fn page2(&mut self, lines: i32) -> String;
    /// `CALL FNAME (MSG(2,I),NAME)` — returns `NAME(1:2)`.
    fn fname(&mut self, file: i32) -> [i32; 2];
    /// `CALL MSGUNI (L)` — returns the records written to `OUTTAP`.
    fn msguni(&mut self, l: i32) -> String;
    /// `CALL USRMSG (I)` — returns the records written to `OUTTAP`.
    fn usrmsg(&mut self, i: i32) -> String;
    /// `CALL ERRTRC (NAME,L)` — returns the records written to `OUTTAP`.
    fn errtrc(&mut self, name: &str, l: i32) -> String;
}

/// `Iw` edit descriptor: right-justified integer, `*`-filled on overflow.
///
/// gfortran writes `w` asterisks when the value does not fit, which is what
/// message 119's `I8` does to a Hollerith operand in the driver.
pub fn iw(v: i32, w: usize) -> String {
    let s = v.to_string();
    if s.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// The four characters a `4H` Hollerith word holds, low byte first.
pub fn a4s(word: i32) -> String {
    let b = word as u32;
    let mut s = String::with_capacity(4);
    for k in 0..4 {
        s.push(((b >> (8 * k)) & 0xFF) as u8 as char);
    }
    s
}

/// `2A4` of a two-word name.
pub fn a4x2(name: [i32; 2]) -> String {
    let mut s = a4s(name[0]);
    s.push_str(&a4s(name[1]));
    s
}

/// `1P,Ew.d` edit descriptor for a `REAL*4`.
///
/// The `1P` scale factor puts one digit before the point.  gfortran always
/// writes a two-digit exponent (three only when needed) and right-justifies
/// the whole field in `w` columns, `*`-filling on overflow.
pub fn efmt(v: f32, w: usize, d: usize) -> String {
    if v.is_nan() {
        return format!("{:>width$}", "NaN", width = w);
    }
    if v.is_infinite() {
        let t = if v < 0.0 { "-Infinity" } else { "Infinity" };
        return if t.len() > w {
            "*".repeat(w)
        } else {
            format!("{:>width$}", t, width = w)
        };
    }
    // Rust's LowerExp always yields one digit before the point, which is
    // exactly the 1P mantissa; it also rounds to `d` places the same way.
    let s = format!("{:.*e}", d, v);
    let (mant, exp) = s.split_once('e').expect("LowerExp always has an exponent");
    let e: i32 = exp.parse().expect("LowerExp exponent is an integer");
    let sign = if e < 0 { '-' } else { '+' };
    let core = format!("{}E{}{:02}", mant, sign, e.abs());
    if core.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", core, width = w)
    }
}

/// Label 210 — the GINO/NASTIO error table.
///
/// Writes `FORMAT 2005` (`SFM` + `LPLUS = L + 1055`) and then the text for
/// `LPLUS = L - 70`.  The computed `GO TO` covers `1..47`; anything else
/// (only `L = 0` can get here) falls through to label 226, i.e. message 1126.
fn gino(state: &mut MsgwrtState, l: i32) {
    let sfm = state.xmssg.sfm.clone();
    let lplus = l + 1055;
    state.rec(&format!("{}{}", sfm, iw(lplus, 5)));
    let idx = l - 70;
    let text: &str = match idx {
        1 => "0ADDRESS OF BUFFER LESS THAN ADDRESS OF /XNSTRN/.",
        2 => "0BUFFER ASSIGNED EXTENDS INTO MASTER INDEX AREA.",
        3 => "0ON AN OPEN CALL WITHOUT REWIND, THE BLOCK NUMBER READ DOES NOT MATCH EXPECTED VALUE.",
        4 => "0ON A CALL WRITE THE WORD COUNT IS NEGATIVE.",
        5 => "0ON A CALL READ THE CONTROL WORD AT WHICH THE FILE IS POSITIONED IS NOT ACCEPTABLE.",
        6 => "0LOGICAL RECORD TRAILER NOT RECOGNIZABLE AS SUCH.",
        7 => "0UNRECOGNIZABLE CONTROL WORD DURING PROCESSING OF A BCKREC CALL.",
        8 => "0AFTER A POSITIONING CALL TO IO6600, DURING PROCESSING OF A BCKREC CALL THE BLOCK READ WAS NOT THE EXPECTED ONE.",
        9 => "0CALL SKPFIL IN A FORWARD DIRECTION ON A FILE NOT OPENED FOR OUTPUT IS NOT SUPPORTED.",
        10 => "0FILPOS WAS CALLED ON A FILE OPENED FOR OUTPUT.",
        11 => "0ENDPUT WAS CALLED WITH BLOCK(8) EQUAL TO -1.",
        12 => "0MORE TERMS WRITTEN IN STRING THAN WERE AVAILABLE TO WRITE.",
        13 => "0CURRENT BUFFER POINTER EXCEEDS LAST DATA WORD IN BLOCK",
        14 => "0ON AN INITIAL CALL TO GETSTR, THE RECORD IS NOT POSITIONED AT THE COLUMN HEADER.",
        15 => "0STRING DEFINITION WORD NOT RECOGNIZABLE.",
        16 => "0FIRST WORD OF A DOUBLE PRECISION STRING IS NOT ON A DOUBLE PRECISION BOUNDARY.",
        17 => "0CURRENT BUFFER POINTER IS BEYOND RANGE OF INFORMATION IN BUFFER.",
        18 => "0ON AN INITIAL CALL TO GETSTB, THE FILE IS NOT POSITIONED AT AN ACCEPTABLE POINT.",
        19 => "0END-OF-SEGMENT CONTROL WORD SHOULD HAVE IMMEDIATELY PRECED CURRENT POSITION AND IT DID NOT.",
        20 => "0COLUMN TRAILER NOT FOUND.",
        21 => "0PREVIOUS RECORD TO BE READ BACKWARDS WAS NOT WRITTEN WITH STRING TRAILERS.",
        22 => "0STRING RECOGNITION WORD NOT RECOGNIZED.",
        23 => "0RECORD CONTROL WORD NOT IN EXPECTED POSITION.",
        24 => "0RECTYP WAS CALLED FOR A FILE OPENED FOR OUTPUT.",
        25 => "0RECTYP MUST BE CALLED WHEN THE FILE IS POSITIONED AT THE BEGINNING OF A RECORD.",
        26 => "ON A CALL TO OPEN THE BUFFER ASSIGNED OVERLAPS A PREVIOUSLY ASSIGNED BUFFER.",
        27 => "0A CALL TO OPEN FOR AN ALREADY OPEN FILE.",
        28 => "0FILE NOT OPEN.",
        29 => "0GINO REFERENCE NAME NOT IN FIST OR FILE NOT OPEN.",
        30 => "0A CALL TO GETSTR OCCURRED WHEN THE FILE WAS POSITIONEDAT END-OF-FILE.",
        31 => "0ATTEMPTED TO WRITE ON AN INPUT FILE.",
        32 => "0ATTEMPTED TO READ FROM AN OUTPUT FILE.",
        33 => "0A CALL TO BLDPK OR PACK IN WHICH EITHER TYPIN OR TYPOUT IS OUT OF RANGE.",
        34 => "0ROW POSITIONS OF ELEMENTS FURNISHED TO ZBLPKI OR BLDPKI ARE NOT IN A MONOTONIC INCREASING SEQUENCE.\n (POSSIBLY DUE TO ROW OR COLUMN INDEX ERROR)",
        35 => "0ON A CALL TO BLDPKN, FILE NAME DOES NOT MATCH PREVIOUSCALLS.",
        36 => "0A CALL TO INTPK OR UNPACK IN WHICH TYPOUT IS OUT OF RANGE.",
        37 => " 1162, NO MESSAGE.",
        38 => " 1163, NO MESSAGE.",
        39 => "0 FOLLOWING A READ ATTEMPT ON AN INDEXED FILE, EITHER AN END-OF-FILE WAS ENCOUNTERED OR THE NUMBER OF WORDS READ WAS INCORRECT.",
        40 => "0ON AN ATTEMPT TO READ A SEQUENTIAL FILE, AN END-OF-FILE OR AN END-OF-INFORMATION WAS ENCOUNTERED.",
        41 => " 1166, NO MESSAGE.",
        42 => " 1167, NO MESSAGE.",
        43 => "0A CALL TO IO6600 WITH OPCODE=5 (FORWARD SPACE) IS NOT SUPPORTED.",
        44 => " 1169, NO MESSAGE.",
        45 => "0ILLEGAL CALL TO NASTIO, LOGIC ERROR IN IO6600.",
        46 => "0ON A POSITION CALL, THE BLOCK NUMBER REQUESTED IS NOT FOUND IN CORE WHEN IT IS EXPECTED THERE.",
        47 => " 1172, NO MESSAGE.",
        // Out-of-range index: the Fortran computed GO TO falls through to 226.
        _ => "0ADDRESS OF BUFFER LESS THAN ADDRESS OF /XNSTRN/.",
    };
    // Formats 1162/1163/1166/1167/1169/1172 are `(A25,...)`, i.e. prefixed
    // with SFM; the rest are plain literals.
    if matches!(idx, 37 | 38 | 41 | 42 | 44 | 47) {
        state.rec(&format!("{}{}", sfm, text));
    } else {
        state.rec(text);
    }
}

/// Port of `SUBROUTINE MSGWRT`.
///
/// Walks `COMMON /MSGX/` from `1` to `N`, writes each queued message to
/// `OUTTAP`, then resets `N` to zero.  If the queue was full (`N >= M`) the
/// `3199` overflow warning is emitted, and if the last message was fatal the
/// `WRTMSG` traceback is recorded.
pub fn msgwrt(state: &mut MsgwrtState, host: &mut dyn MsgwrtHost) {
    let n = state.n;
    for i in 1..=n {
        let msg = state.msg[(i - 1) as usize];
        let l = msg[0].abs();

        // IF (MACH.EQ.3 .AND. L.GE.1125 .AND. L.LE.1320) GO TO 80
        if state.mach == 3 && (1125..=1320).contains(&l) {
            let s = host.msguni(l);
            state.raw(&s);
            continue;
        }

        // IF (L .GT. NMSGS) GO TO 98
        if l > NMSGS {
            state.rec(&format!(
                "0NO MESSAGE FOR MESSAGE NO. ={}\n     PARAMETERS = {}{}{}",
                iw(msg[0], 5),
                iw(msg[1], 20),
                iw(msg[2], 20),
                iw(msg[3], 20)
            ));
            continue;
        }

        // IF (L .EQ. 30) GO TO 30
        if l == 30 {
            let s = host.usrmsg(i);
            state.raw(&s);
            continue;
        }

        // IF (MSG(3,I).NE.IPAG(1) .AND. MSG(4,I).NE.IPAG(2)) CALL PAGE2 (4)
        if msg[2] != IPAG[0] && msg[3] != IPAG[1] {
            let s = host.page2(4);
            state.raw(&s);
        }

        // IF (L.GE.71 .AND. L.LE.NMSGS) GO TO 210
        //
        // `L = 0` also reaches label 210: the computed `GO TO (1,...,70), L`
        // below has no matching entry, and the statement that follows it in
        // the source is `210 LPLUS = L + 1055` (the GINO block sits between
        // the `GO TO` and label 1).  The fall-through is therefore the GINO
        // table with `LPLUS = 1055`, whose own computed `GO TO` misses again
        // and lands on label 226 (message 1126).
        if l >= 71 || l == 0 {
            gino(state, l);
            continue;
        }

        // LPLUS = L + 3000
        let lplus = l + 3000;
        // DO 205 J=1,2: PNG(J)=POS(J); IF (MSG(1,I).LT.0) PNG(J)=NEG(J)
        let png = if msg[0] < 0 { NEG } else { POS };
        // CALL FNAME (MSG(2,I),NAME)
        let name = host.fname(msg[1]);

        dispatch(state, host, l, i, msg, png, name, lplus);
    }

    // 99 CONTINUE
    // IF (N .GE. M) WRITE (OUTTAP,199) UWM,M
    if state.n >= state.m {
        let uwm = state.xmssg.uwm.clone();
        let m = state.m;
        state.rec(&format!(
            "{} 3199, NON-FATAL MESSAGES MAY HAVE BEEN LOST BY ATTEMPTING TO QUEUE MORE THAN{} MESSAGES",
            uwm,
            iw(m, 5)
        ));
    }
    // I = N ; N = 0 ; IF (MSG(1,I) .GE. 0) GO TO 1000
    let i = state.n;
    state.n = 0;
    // MSG(1,0) is the word just before MSG(1,1) in COMMON /MSGX/, i.e. M.
    let first = if i >= 1 {
        state.msg[(i - 1) as usize][0]
    } else {
        state.m
    };
    if first < 0 {
        let s = host.errtrc("WRTMSG  ", 100);
        state.raw(&s);
    }
}

/// The computed `GO TO (1,...,70), L` body of `MSGWRT`.
///
/// `l` is `IABS(MSG(1,I))` in `1..70`, `i` is the queue index, `msg` is the
/// four-word message, `png` is the `POS`/`NEG` tag, `name` is the `FNAME`
/// result and `lplus` is `L + 3000`.
#[allow(clippy::too_many_arguments)]
fn dispatch(
    state: &mut MsgwrtState,
    host: &mut dyn MsgwrtHost,
    l: i32,
    i: i32,
    msg: [i32; 4],
    png: [i32; 2],
    name: [i32; 2],
    lplus: i32,
) {
    let sfm = state.xmssg.sfm.clone();
    let ufm = state.xmssg.ufm.clone();
    let uwm = state.xmssg.uwm.clone();
    let uim = state.xmssg.uim.clone();
    let swm = state.xmssg.swm.clone();
    let pngs = a4x2(png);
    let names = a4x2(name);
    let m2 = msg[1];
    let m3 = msg[2];
    let m4 = msg[3];
    // `2A4` of MSG(3,I),MSG(4,I).
    let p1p2 = a4x2([m3, m4]);

    match l {
        // 1  WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,101) MSG(2..4,I)
        1 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO OPEN DATA SET{} IN SUBROUTINE {}{}, WHICH WAS NOT DEFINED IN THE FIST",
                iw(m2, 4),
                a4s(m3),
                &a4s(m4)[..2]
            ));
        }
        // 2  WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,102) NAME,MSG(2..4,I)
        2 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0EOF ENCOUNTERED WHILE READING DATA SET {}(FILE{}) IN SUBROUTINE {}",
                names,
                iw(m2, 4),
                p1p2
            ));
        }
        // 3  WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,103) NAME,MSG(2..4,I)
        3 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO READ PAST THE END OF A LOGICAL RECORD IN DATA SET {}(FILE{}) IN SUBROUTINE {}",
                names,
                iw(m2, 4),
                p1p2
            ));
        }
        // 4  WRITE (OUTTAP,2005) SFM,LPLUS ; WRITE (OUTTAP,104) NAME
        4 => {
            state.rec(&format!("{}{}", sfm, iw(lplus, 5)));
            state.rec(&format!(
                "0INCONSISTENT TYPE FLAGS ENCOUNTERED WHILE PACKING DATASET {}",
                names
            ));
        }
        // 5  WRITE (OUTTAP,2001) PNG,LPLUS ; WRITE (OUTTAP,105) NAME,MSG(3..4,I)
        5 => {
            state.rec(&format!("0*** USER {} MESSAGE {}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO OPERATE ON THE SINGULAR MATRIX {} IN SUBROUTINE {}",
                names, p1p2
            ));
        }
        // 6  WRITE (OUTTAP,106) SFM,MSG(3,I),MSG(4,I),MSG(2,I)
        6 => {
            state.rec(&format!(
                "{} 3006, BUFFER ASSIGNED WHEN OPENING DATA BLOCK {},FILE {},",
                sfm,
                p1p2,
                iw(m2, 5)
            ));
            state.rec("     CONFLICTS WITH BUFFERS CURRENTLY OPEN.");
        }
        // 7  WRITE (OUTTAP,2005) SFM,LPLUS ; WRITE (OUTTAP,107) MSG(3..4,I)
        //    IF (MSG(1,I) .GE. 0) GO TO 99 ; CALL ERRTRC ('MSGWRT  ',0)
        7 => {
            state.rec(&format!("{}{}", sfm, iw(lplus, 5)));
            state.rec(&format!("0ILLEGAL INPUT TO SUBROUTINE {}", p1p2));
            if msg[0] < 0 {
                let s = host.errtrc("MSGWRT  ", 0);
                state.raw(&s);
            }
        }
        // 8  WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,108) MSG(3..4,I)
        8 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0INSUFFICIENT CORE AVAILABLE FOR SUBROUTINE {}",
                p1p2
            ));
            if m2 > 0 {
                state.rec(&format!(" ADDITIONAL CORE REQUIRED ={} WORDS.", iw(m2, 10)));
            }
            let j = -m2;
            if j > 0 {
                state.rec(&format!(" PRESENT OPEN CORE SIZE ={} WORDS.", iw(j, 10)));
            }
            if state.mach == 3 || state.mach == 5 {
                state.rec(" USE NASTRAN HICORE CARD TO INCREASE CORE SIZE");
            }
        }
        // 9  WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,109) NAME,MSG(2,I)
        9 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0DATA TRANSMISSION ERROR ON DATA SET {}(FILE{})",
                names,
                iw(m2, 4)
            ));
        }
        // 10 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,110) NAME,MSG(2,I)
        10 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO MANIPULATE DATA SET {}(FILE{} BEFORE OPENING THE FILE",
                names,
                iw(m2, 4)
            ));
        }
        // 11 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,111) MSG(2,I)
        11 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO WRITE A TRAILER ON FILE{} WHEN IT HAS BEEN PURGED",
                iw(m2, 4)
            ));
        }
        // 12 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,112) NAME,MSG(2,I)
        12 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO OPEN DATA SET {}(FILE{}) WHICH HAS ALREADY BEEN OPENED",
                names,
                iw(m2, 4)
            ));
        }
        // 13 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,113) NAME,MSG(2,I)
        13 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO READ DATA SET {}(FILE{}) WHEN IT WAS OPENED FOR OUTPUT",
                names,
                iw(m2, 4)
            ));
        }
        // 14 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,114) NAME,MSG(2,I)
        14 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO WRITE DATA SET {}(FILE{}) WHEN IT WAS OPENED FOR INPUT",
                names,
                iw(m2, 4)
            ));
        }
        // 15 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,115) NAME,MSG(2,I)
        15 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO FWDREC ON DATA SET {}(FILE{}) WHEN IT WAS OPENED FOR OUTPUT",
                names,
                iw(m2, 4)
            ));
        }
        // 16 WRITE (OUTTAP,2005) SFM,LPLUS ; WRITE (OUTTAP,116) NAME,MSG(3..4,I)
        16 => {
            state.rec(&format!("{}{}", sfm, iw(lplus, 5)));
            state.rec(&format!(
                "0{} MATRIX IS NOT IN PROPER FORM IN SUBROUTINE {}",
                names, p1p2
            ));
        }
        // 17 WRITE (OUTTAP,2010) UWM,LPLUS ; 117 if MSG(2,I)==0 else 1175
        17 => {
            state.rec(&format!("{}{}", uwm, iw(lplus, 5)));
            if m2 == 0 {
                state.rec(
                    "0    ONE OR MORE POTENTIAL SINGULARITIES HAVE NOT BEEN REMOVED BY SINGLE OR MULTI-POINT CONSTRAINTS.\n     (USER COULD REQUEST NASTRAN AUTOMATIC SPC GENERATION VIA A 'PARAM AUTOSPC' BULK DATA CARD)",
                );
            } else {
                state.rec(
                    "0    ONE OR MORE POTENTIAL SINGULARITIES HAVE NOT BEEN REMOVED BY SINGLE OR MULTI-POINT CONSTRAINTS.",
                );
            }
        }
        // 18 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,118) MSG(3..4,I),MSG(2,I)
        18 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0MODULE {}, SEQUENCE NO.{}, REQUIREMENTS EXCEED AVAILABLE FILES",
                p1p2,
                iw(m2, 5)
            ));
        }
        // 19 WRITE (OUTTAP,2015) UFM,LPLUS ; WRITE (OUTTAP,119) MSG(3..4,I),MSG(2,I)
        19 => {
            state.rec(&format!("{}{}", ufm, iw(lplus, 5)));
            state.rec(&format!(
                "0MAXIMUM LINE COUNT EXCEEDED IN SUBROUTINE {} LINE COUNT EQUALS{}",
                p1p2,
                iw(m2, 8)
            ));
        }
        // 20 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,120) MSG(2..4,I)
        20 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0GNFIST OVERFLOWED FIST TABLE AT SEQUENCE NO.{}  DATA SET {}",
                iw(m2, 5),
                p1p2
            ));
        }
        // 21 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,121) MSG(2,I)
        21 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!("0FILE{} NOT DEFINED IN FIST", iw(m2, 4)));
        }
        // 22 WRITE (OUTTAP,2025) SWM,LPLUS ; WRITE (OUTTAP,2026) ; WRITE (OUTTAP,122)
        22 => {
            state.rec(&format!("{}{}", swm, iw(lplus, 5)));
            state.rec(&format!(
                "+{}(SEE PROG. MANUAL SEC. 4.9.7, OR USERS' MANUAL P. 6.5-3)",
                " ".repeat(33)
            ));
            state.rec(&format!(
                "     DATA BLOCK {} MAY BE REQUIRED AS INPUT AND IS NOT OUTPUT BY A PREVIOUS MODULE IN THE CURRENT DMAP ROUTE.",
                p1p2
            ));
        }
        // 23 WRITE (OUTTAP,123) UIM,MSG(2..4,I)
        23 => {
            state.rec(&format!(
                "{} 3028   B ={} C ={} R ={}",
                uim,
                iw(m2, 5),
                iw(m3, 5),
                iw(m4, 5)
            ));
        }
        // 24 WRITE (OUTTAP,2020) UIM,LPLUS ; WRITE (OUTTAP,124) NAME,MSG(3,I)
        24 => {
            state.rec(&format!("{}{}", uim, iw(lplus, 5)));
            state.rec(&format!(
                "0THE BANDWIDTH OF MATRIX {} EXCEEDS THE MAXIMUM BANDWIDTH. A MAXIMUM BANDWIDTH OF{} WILL BE USED",
                names,
                iw(m3, 5)
            ));
        }
        // 25 WRITE (OUTTAP,2005) SFM,LPLUS ; WRITE (OUTTAP,125) MSG(3..4,I)
        25 => {
            state.rec(&format!("{}{}", sfm, iw(lplus, 5)));
            state.rec(&format!(
                "0ILLEGAL INDEX IN ACTIVE ROW OR COLUMN CALCULATION IN {}",
                p1p2
            ));
        }
        // 26 WRITE (OUTTAP,2005) SFM,LPLUS ; WRITE (OUTTAP,126) NAME,MSG(3..4,I)
        26 => {
            state.rec(&format!("{}{}", sfm, iw(lplus, 5)));
            state.rec(&format!(
                "0MATRIX {} EXCEEDS MAXIMUM ALLOWABLE SIZE FOR BANDWIDTH PLUS ACTIVE COLUMNS. BMAX ={} CMAX ={}",
                names,
                iw(m3, 6),
                iw(m4, 6)
            ));
        }
        // 27 WRITE (OUTTAP,2020) UIM,LPLUS ; WRITE (OUTTAP,127) MSG(2,I)
        27 => {
            state.rec(&format!("{}{}", uim, iw(lplus, 5)));
            state.rec(&format!("0DECOMPOSITION TIME ESTIMATE IS{}", iw(m2, 6)));
        }
        // 28 WRITE (OUTTAP,128) UIM,MSG(2..4,I)
        28 => {
            state.rec(&format!(
                "{} 3028, BBAR ={} CBAR ={} R ={}",
                uim,
                iw(m2, 5),
                iw(m3, 5),
                iw(m4, 5)
            ));
        }
        // 29 WRITE (OUTTAP,129) SFM,NAME,MSG(2,I)
        29 => {
            state.rec(&format!(
                "{} 3029, PHYSICAL EOF ENCOUNTERED ON DATA SET {} (FILE{} ).",
                sfm,
                names,
                iw(m2, 4)
            ));
        }
        // 30 CALL USRMSG (I) — taken in `msgwrt` before the dispatch.
        30 => {
            let s = host.usrmsg(i);
            state.raw(&s);
        }
        // 31 CONTINUE ; GO TO 99
        31 => {}
        // 32 WRITE (OUTTAP,2015) UFM,LPLUS ; WRITE (OUTTAP,132) MSG(2..4,I)
        32 => {
            state.rec(&format!("{}{}", ufm, iw(lplus, 5)));
            state.rec(&format!(
                "0UNABLE TO FIND SELECTED SET ({}) IN TABLE ({}) IN SUBROUTINE ({}).",
                iw(m2, 8),
                a4s(m3),
                a4s(m4)
            ));
        }
        // 33 WRITE (OUTTAP,133) UFM,MSG(2,I)
        33 => {
            state.rec(&format!(
                "{} 3033, SUBCASE ID{} IS REFERENCED ON ONE OR MORE RANDPS CARDS",
                ufm,
                iw(m2, 9)
            ));
            state.rec("     BUT IS NOT A CURRENT SUBCASE ID.");
        }
        // 34 WRITE (OUTTAP,2010) UWM,LPLUS ; WRITE (OUTTAP,134) XMSG(2..3,I)
        34 => {
            state.rec(&format!("{}{}", uwm, iw(lplus, 5)));
            state.rec(&format!(
                "0ORTHOGONALITY CHECK FAILED, LARGEST TERM = {}, EPSILON = {}",
                efmt(f32_from_word(m2), 14, 7),
                efmt(f32_from_word(m3), 14, 7)
            ));
        }
        // 35 WRITE (OUTTAP,2020) UIM,LPLUS ; WRITE (OUTTAP,135) MSG(2,I),XMSG(3,I)
        35 => {
            state.rec(&format!("{}{}", uim, iw(lplus, 5)));
            state.rec(&format!(
                "     FOR SUBCASE NUMBER{}, EPSILON SUB E = {}",
                iw(m2, 6),
                efmt(f32_from_word(m3), 15, 7)
            ));
        }
        // 36 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,136) MSG(3..4,I)
        36 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0DATA SET {} IS REQUIRED AS INPUT BUT HAS NOT BEEN GENERATED OR PURGED",
                p1p2
            ));
        }
        // 37 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,137) MSG(3..4,I)
        37 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!("0JOB TERMINATED IN SUBROUTINE {}", p1p2));
        }
        // 38 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,138) MSG(2,I)
        38 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0DATA SET {} DOES NOT HAVE MULTI-REEL CAPABILITY",
                a4s(m2)
            ));
        }
        // 39 WRITE (OUTTAP,139) SFM
        39 => {
            state.rec(&format!("{} 3039, ENDSYS CANNOT FIND SAVE FILE.", sfm));
        }
        // 40 WRITE (OUTTAP,2000) PNG,LPLUS ; WRITE (OUTTAP,140) NAME,MSG(2,I)
        40 => {
            state.rec(&format!("0*** SYSTEM {} MESSAGE{}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0ATTEMPT TO WRITE DATA SET {}(FILE{}) WHEN IT IS AN INPUT FILE",
                names,
                iw(m2, 4)
            ));
        }
        // 41 WRITE (OUTTAP,2010) UWM,LPLUS ; WRITE (OUTTAP,141) MSG(2,I)
        41 => {
            state.rec(&format!("{}{}", uwm, iw(lplus, 5)));
            state.rec(&format!(
                "0EXTERNAL GRID POINT{} DOES NOT EXIST OR IS NOT A GEOMETRIC GRID POINT.",
                iw(m2, 9)
            ));
            state.rec("     THE BASIC ORIGIN WILL BE USED.");
        }
        // 42 WRITE (OUTTAP,2010) UWM,LPLUS ; WRITE (OUTTAP,142) XMSG(2,I)
        42 => {
            state.rec(&format!("{}{}", uwm, iw(lplus, 5)));
            state.rec(&format!(
                "0INCONSISTENT SCALAR MASSES HAVE BEEN USED.  EPSILON/DELTA = {}",
                efmt(f32_from_word(m2), 15, 7)
            ));
        }
        // 43 WRITE (OUTTAP,2015) UFM,LPLUS ; WRITE (OUTTAP,143) MSG(2..4,I)
        43 => {
            state.rec(&format!("{}{}", ufm, iw(lplus, 5)));
            state.rec(&format!(
                "0UNCONNECTED EXTRA POINT (MODAL COORDINATE ={}) HAS BEEN DETECTED BY SUBROUTINE {}",
                iw(m2, 9),
                p1p2
            ));
        }
        // 44 WRITE (OUTTAP,2015) UFM,LPLUS ; WRITE (OUTTAP,144) MSG(2..3,I)
        44 => {
            state.rec(&format!("{}{}", ufm, iw(lplus, 5)));
            state.rec(&format!(
                "0A POINT ON NON-LINEAR LOAD SET{} NOLIN{} IS NOT AN EXTRA POINT.",
                iw(m2, 9),
                iw(m3, 1)
            ));
            state.rec("     ONLY EXTRA POINTS MAY HAVE NON-LINEAR LOADS IN A MODAL FORMULATION.");
        }
        // 45 WRITE (OUTTAP,145) UWM,MSG(2..4,I)
        45 => {
            state.rec(&format!(
                "{} 3045, INSUFFICIENT TIME TO COMPLETE THE REMAINING{} SOLUTION(S) IN MODULE {}",
                uwm,
                iw(m2, 6),
                p1p2
            ));
        }
        // 46 WRITE (OUTTAP,146) UFM
        46 => {
            state.rec(&format!(
                "{} 3046, YOUR SELECTED LOADING CONDITION, INITIAL CONDITION, AND NON-LINEAR FORCES ARE NULL",
                ufm
            ));
            state.rec("     A ZERO SOLUTION WILL RESULT.");
        }
        // 47 WRITE (OUTTAP,147) UFM
        47 => {
            state.rec(&format!(
                "{} 3047, NO MODES WITHIN RANGE AND LMODES = 0. A MODAL FORMULATION CANNOT BE MADE.",
                ufm
            ));
        }
        // 48 WRITE (OUTTAP,148) SFM,MSG(2..4,I)
        48 => {
            state.rec(&format!(
                "{} 3048, BUFFER CONTROL WORD INCORRECT FOR GINO {} OPERATION ON DATA BLOCK {}",
                sfm,
                a4s(m2),
                p1p2
            ));
        }
        // 49 WRITE (OUTTAP,149) SFM,MSG(3,I),MSG(4,I),MSG(2,I)
        49 => {
            state.rec(&format!(
                "{} 3049, GINO UNABLE TO POSITION DATA BLOCK {} CORRECTLY DURING {} OPERATION.",
                sfm,
                p1p2,
                a4s(m2)
            ));
        }
        // 50 WRITE (OUTTAP,150) SFM,MSG(3,I),MSG(4,I),MSG(2,I)
        50 => {
            state.rec(&format!(
                "{} 3050, INSUFFICIENT TIME REMAINING FOR {}.  TIME ESTIMATE IS{} SECONDS.",
                sfm,
                p1p2,
                iw(m2, 9)
            ));
        }
        // 51 WRITE (OUTTAP,151) UFM,MSG(2,I)
        51 => {
            state.rec(&format!(
                "{} 3051, INITIAL CONDITION SET{} WAS SELECTED FOR A MODAL TRANSIENT PROBLEM.",
                ufm,
                iw(m2, 9)
            ));
            state.rec("     INITIAL CONDITIONS ARE NOT ALLOWED IN SUCH A PROBLEM.");
        }
        // 52 WRITE (OUTTAP,152) UWM,MSG(2..4,I)
        52 => {
            state.rec(&format!(
                "{} 3052, A RANDOM REQUEST FOR CURVE TYPE - {} -, POINT -{}",
                uwm,
                a4s(m2),
                iw(m3, 9)
            ));
            state.rec(&format!(
                "     COMPONENT -{} -, SPECIFIES TOO LARGE A COMPONENT ID.  THE LAST COMPONENT WILL BE USED.",
                iw(m4, 4)
            ));
        }
        // 53 WRITE (OUTTAP,153) UWM,MSG(2..3,I)
        53 => {
            state.rec(&format!(
                "{} 3053, THE ACCURACY OF EIGENVALUE{} IS IN DOUBT. GIVENS-QR FAILED TO CONVERGE IN{} ITERATIONS.",
                uwm,
                iw(m2, 6),
                iw(m3, 4)
            ));
        }
        // 54 WRITE (OUTTAP,154) UWM,MSG(2,I),XMSG(3,I)
        54 => {
            state.rec(&format!(
                "{} 3054, THE ACCURACY OF EIGENVECTOR{} CORRESPONDING TO THE EIGENVALUE {} IS IN DOUBT.",
                uwm,
                iw(m2, 6),
                efmt(f32_from_word(m3), 15, 7)
            ));
        }
        // 55 WRITE (OUTTAP,2001) PNG,LPLUS ; WRITE (OUTTAP,155) MSG(3..4,I)
        55 => {
            state.rec(&format!("0*** USER {} MESSAGE {}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0AN ATTEMPT TO MULTIPLY OR MULTIPLY AND ADD NON-CONFORMABLE MATRICES TOGETHER WAS MADE IN SUBROUTINE {}",
                p1p2
            ));
        }
        // 56 WRITE (OUTTAP,2001) PNG,LPLUS ; WRITE (OUTTAP,156)
        56 => {
            state.rec(&format!("0*** USER {} MESSAGE {}", pngs, iw(lplus, 5)));
            state.rec("0NO MASS MATRIX IS PRESENT BUT MASS DATA IS REQUIRED");
        }
        // 57 WRITE (OUTTAP,2001) PNG,LPLUS ; WRITE (OUTTAP,157) NAME
        57 => {
            state.rec(&format!("0*** USER {} MESSAGE {}", pngs, iw(lplus, 5)));
            state.rec(&format!("0MATRIX {} IS NOT POSITIVE DEFINITE.", names));
        }
        // 58 WRITE (OUTTAP,2001) PNG,LPLUS ; WRITE (OUTTAP,158) XMSG(2,I),MSG(3,I)
        58 => {
            state.rec(&format!("0*** USER {} MESSAGE {}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0EPSILON IS LARGER THAN {} FOR SUBCASE{}",
                efmt(f32_from_word(m2), 14, 7),
                iw(m3, 5)
            ));
        }
        // 59 WRITE (OUTTAP,2001) PNG,LPLUS ; WRITE (OUTTAP,159) MSG(2..4,I)
        59 => {
            state.rec(&format!("0*** USER {} MESSAGE {}", pngs, iw(lplus, 5)));
            state.rec(&format!(
                "0SET IDENTIFIER {} DOES NOT EXIST. ERROR DETECTED IN SUBROUTINE {}",
                a4s(m2),
                p1p2
            ));
        }
        // 60 WRITE (OUTTAP,160) UFM
        60 => {
            state.rec(&format!(
                "{} 3060, READ MODULE FINDS THAT THE INPUT STIFFNESS AND/OR MASS MATRIX IS NULL.",
                ufm
            ));
        }
        // 61 CONTINUE ; GO TO 99
        61 => {}
        // 62..70 WRITE (OUTTAP,16N) SFM
        62 => state.rec(&format!("{} 3062, NO MESSAGE.", sfm)),
        63 => state.rec(&format!("{} 3063, NO MESSAGE.", sfm)),
        64 => state.rec(&format!("{} 3064, NO MESSAGE.", sfm)),
        65 => state.rec(&format!("{} 3065, NO MESSAGE.", sfm)),
        66 => state.rec(&format!("{} 3066, NO MESSAGE.", sfm)),
        67 => state.rec(&format!("{} 3067, NO MESSAGE.", sfm)),
        68 => state.rec(&format!("{} 3068, NO MESSAGE.", sfm)),
        69 => state.rec(&format!("{} 3069, NO MESSAGE.", sfm)),
        70 => state.rec(&format!("{} 3070, NO MESSAGE.", sfm)),
        _ => unreachable!("dispatch is only called for L in 1..=70"),
    }
}

/// A Hollerith constant shorter than one `INTEGER` word, as gfortran
/// (`-fdec`) stores it.
///
/// gfortran pads the tail with `0x0A` bytes rather than blanks, so the
/// driver's `MSG(4,1) = 4HEF` lands as `0x0A0A4645` and not `0x20204645`.
/// The golden is the oracle here, so the port reproduces that padding.
pub fn holl(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut w = 0u32;
    for k in 0..4 {
        let c = if k < b.len() { b[k] } else { 0x0A };
        w |= (c as u32) << (8 * k);
    }
    w as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic stand-ins for the five external modules, byte-identical
    /// to the stubs at the bottom of `parity/drivers/msgwrt.f`.
    struct StubHost;

    impl MsgwrtHost for StubHost {
        fn page2(&mut self, lines: i32) -> String {
            format!("PAGE2 CALLED LINES={}\n", iw(lines, 4))
        }
        fn fname(&mut self, _file: i32) -> [i32; 2] {
            [a4("ABCD"), a4("NAME")]
        }
        fn msguni(&mut self, l: i32) -> String {
            format!("MSGUNI CALLED L={}\n", iw(l, 6))
        }
        fn usrmsg(&mut self, i: i32) -> String {
            format!("USRMSG CALLED I={}\n", iw(i, 4))
        }
        fn errtrc(&mut self, name: &str, l: i32) -> String {
            format!("ERRTRC CALLED NAME={:<8} L={}\n", name, iw(l, 5))
        }
    }

    /// `XMSG(2,1) = v` — the `REAL*4` bit pattern the `EQUIVALENCE` stores.
    fn xmsg(v: f32) -> i32 {
        v.to_bits() as i32
    }

    /// The fixed base state the driver resets before every case.
    fn base() -> MsgwrtState {
        let mut st = MsgwrtState::default();
        st.mach = 0;
        st.outtap = 6;
        st.n = 1;
        st.m = 8;
        st.msg = vec![[0; 4]; 8];
        st
    }

    /// The 30 fixed cases of `parity/drivers/msgwrt.f`, in driver order.
    fn case(k: i32) -> MsgwrtState {
        let mut st = base();
        let m1: [i32; 4];
        match k {
            1 => m1 = [1, 101, a4("ABCD"), holl("EF")],
            2 => m1 = [2, 102, a4("ABCD"), a4("EFGH")],
            3 => m1 = [4, 104, 0, 0],
            4 => m1 = [-7, 107, a4("ABCD"), a4("EFGH")],
            5 => {
                st.mach = 3;
                m1 = [8, 500, a4("ABCD"), a4("EFGH")];
            }
            6 => m1 = [8, -500, a4("ABCD"), a4("EFGH")],
            7 => m1 = [17, 0, 0, 0],
            8 => m1 = [17, 5, 0, 0],
            9 => m1 = [22, 0, a4("ABCD"), a4("EFGH")],
            10 => m1 = [23, 9, 10, 11],
            11 => m1 = [30, 30, 0, 0],
            12 => m1 = [34, xmsg(1.5), xmsg(-2.25), 0],
            13 => m1 = [54, 12, xmsg(3.5), 0],
            14 => m1 = [58, xmsg(0.125), 77, 0],
            15 => m1 = [61, 0, 0, 0],
            16 => m1 = [71, 0, 0, 0],
            17 => m1 = [117, 0, 0, 0],
            18 => m1 = [118, 1, 2, 3],
            19 => m1 = [0, 0, 0, 0],
            20 => {
                st.mach = 3;
                m1 = [1200, 0, 0, 0];
            }
            21 => {
                st.n = 2;
                st.m = 2;
                st.msg = vec![[0; 4]; 2];
                st.msg[0] = [1, 101, a4("ABCD"), a4("EFGH")];
                st.msg[1] = [2, 102, a4("IJKL"), a4("MNPQ")];
                return st;
            }
            22 => m1 = [-1, 101, a4("ABCD"), holl("EF")],
            23 => m1 = [1, 101, a4(" PAG"), holl("EF")],
            24 => m1 = [45, 123, a4("ABCD"), a4("EFGH")],
            25 => m1 = [52, a4("ABCD"), 123456789, 42],
            26 => m1 = [70, 0, 0, 0],
            27 => m1 = [29, 1234, 0, 0],
            28 => m1 = [6, 678, a4("ABCD"), a4("EFGH")],
            29 => m1 = [16, a4("ABCD"), a4("EFGH"), a4("IJKL")],
            30 => m1 = [19, a4("ABCD"), a4("EFGH"), a4("IJKL")],
            _ => unreachable!("driver has 30 cases"),
        }
        st.msg[0] = m1;
        st
    }

    /// Replay `parity/drivers/msgwrt.f` and return the text it prints.
    fn run_driver() -> String {
        let mut out = String::new();
        for k in 1..=30 {
            let mut st = case(k);
            out.push_str(&format!("--- CASE {} BEGIN ---\n", iw(k, 2)));
            msgwrt(&mut st, &mut StubHost);
            out.push_str(&st.out);
            let m1 = st.msg[0];
            out.push_str(&format!(
                "--- CASE {} END N={} M={} MSG={}{}{}{}\n",
                iw(k, 2),
                iw(st.n, 2),
                iw(st.m, 2),
                iw(m1[0], 12),
                iw(m1[1], 12),
                iw(m1[2], 12),
                iw(m1[3], 12)
            ));
        }
        out
    }

    /// The golden captured from the pinned Fortran baseline.
    fn golden() -> String {
        include_str!("../../../../parity/golden/msgwrt.txt").to_string()
    }

    #[test]
    fn driver_matches_golden_byte_for_byte() {
        let got = run_driver();
        let want = golden();
        if got != want {
            let mut diff = String::new();
            for (n, (a, b)) in got.lines().zip(want.lines()).enumerate() {
                if a != b {
                    diff.push_str(&format!("line {}:\n  rust: {:?}\n  fort: {:?}\n", n + 1, a, b));
                }
            }
            let gl = got.lines().count();
            let wl = want.lines().count();
            if gl != wl {
                diff.push_str(&format!("line count: rust {} fort {}\n", gl, wl));
            }
            panic!("MSGWRT output differs from parity/golden/msgwrt.txt:\n{}", diff);
        }
    }
}
