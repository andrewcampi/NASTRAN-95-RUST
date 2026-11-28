//! Port of `mds/dsmsg.f` — MDS I/O error message dispatcher.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSMSG ( IFLAG )
//!       INTEGER         XNAME(2)
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!       COMMON / DDIOSV / IFLPOS( 2, MAXPRI )
//!       COMMON / SOFCOM / NFILES, FILNAM(10), FILSIZ(10)
//!       COMMON / SYS    / BLKSIZ, DIRSIZ, SUPSIZ, AVBLKS, HIBLK
//!       COMMON / SYSTEM / ISYSTM( 175 )
//!       COMMON / XFIST / LFIST, NFIST, IFIST( 100 )
//!       COMMON / XFIAT / IFIAT( 643 )
//!       COMMON / ZZZZZZ/ IBASE( 700000 )
//!       COMMON / DSIO   / MSSOFT
//!       EQUIVALENCE     ( IEOR, GINO( 1 ) )
//!       DATA BLANK / 1H /
//!       DATA INAME /4HDSMS/
//!       CALL FNAME ( NAME, XNAME )
//!       IF ( XNAME( 1 ) .NE. 0 ) GO TO 4
//!       XNAME( 1 ) = BLANK
//!       XNAME( 2 ) = BLANK
//!     4 CONTINUE
//!       IF ( IABS(IFLAG) .EQ. 777 ) GO TO 7770
//!       IF ( IFLAG .NE. 1 .AND. IFLAG .NE. 2 .AND. IFLAG .NE. 8 )
//!      C      WRITE( IWR, 5 ) IFLAG
//!     5 FORMAT(' I/O SUBSYSTEM ERROR NUMBER',I10)
//!       IF ( IFLAG .GT. 100 ) GO TO 1000
//!       GO TO ( 10, 20, 30, 40, 50, 60, 70, 80, 90 ),IFLAG
//!    10 CONTINUE
//!       WRITE ( LOUT, 15 ) 'OPEN ',XNAME, IOCODE
//!       LOGLIN = LOGLIN + 1
//!       GO TO 90000
//!    20 CONTINUE
//!       WRITE ( LOUT, 15 ) 'CLOSE ', XNAME, IOCODE
//!       LOGLIN = LOGLIN + 1
//!       GO TO 90000
//!    30 WRITE ( IWR, 35 ) XNAME, IFILEX
//!       GO TO 99999
//!    40 WRITE ( IWR, 45 ) XNAME, IFILEX
//!       GO TO 7000
//!    50 WRITE ( IWR, 55 ) XNAME, IFILEX
//!       GO TO 99999
//!    60 WRITE ( IWR, 65 ) XNAME, IFILEX
//!       GO TO 99999
//!    70 WRITE ( IWR, 75 ) XNAME, IFILEX
//!       GO TO 7000
//!    80 CONTINUE
//!       WRITE ( LOUT, 85 ) XNAME, IFILEX, IDSN
//!       GO TO 90000
//!    90 WRITE ( IWR, 95 ) NBLOCK
//!       GO TO 99999
//!   100 CONTINUE
//!       GO TO 7000
//!  1000 ITEMP = IFLAG - 100
//!       GO TO ( 1010, 1020, ... , 1240 ), ITEMP
//!  1010 GO TO 7000
//!  1020 WRITE ( IWR, 1025 ) XNAME, IFILEX
//!       GO TO 7000
//!   ...
//!  1230 CONTINUE
//!  1240 CONTINUE
//!  7000 CONTINUE
//!  7770 CONTINUE
//!       WRITE ( IWR, 91000 ) IOERR, NAME, XNAME, IFILEX
//!       WRITE ( IWR, 92000 )
//!       DO 7772 I = 1, MAXFCB
//!       CALL DSHXDD ( I, MDSFCB( 1, I ), 3 )
//!  7772 CONTINUE
//!       WRITE( IWR, 92001 )
//!       DO 7773 I = 1, 80
//!       WRITE ( IWR, 92003 ) I, ( FCB(K,I),K=1,17)
//!  7773 CONTINUE
//!       WRITE ( IWR, 92002) IDBBAS, ... , LENOPC
//!       IF ( IFLAG .GE. 118 .AND. IFLAG .LE. 120 ) GO TO 946
//!       WRITE ( IWR, 95020 )
//!       CALL DSHXDP ( NFILES, 16 )
//!       WRITE ( IWR, 95030 )
//!       CALL DSHXDP ( BLKSIZ, 1 )
//!       WRITE ( IWR, 96000 )
//!       CALL DSHXDP ( IEOR, 59 )
//!       WRITE ( IWR, 97000 )
//!       DO 944 I = 1, MAXPRI
//!       WRITE ( IWR, 97001 ) I, IFLPOS(1,I), IFLPOS(2,I)
//!   944 CONTINUE
//!       LOOP = (NBUFF+LENDSP) / 8 + 4
//!       INDEX = INDBAS
//!       WRITE ( IWR, 94510 )
//!       DO 945 I = 1, LOOP
//!       III = (I-1) * 8 + 1
//!       CALL DSHXDD ( III, IBASE( INDEX ), 8 )
//!       INDEX = INDEX + 8
//!   945 CONTINUE
//!       CALL DBMDIA
//!   946 IF ( IFLAG .NE. 777 ) GO TO 99999
//!       RETURN
//! 99999 CALL MESAGE (-61, 0, 0)
//! 90000 CONTINUE
//!       RETURN
//!    15 FORMAT( 40X, A6, 2A4, 2X, I2 )
//!    35 FORMAT( ' BUFFER CONFLICTS WITH EXISTING BUFFERS',
//!      * ' ON FILE ',2A4, ' LOGICAL UNIT', I4 )
//!    45 FORMAT(' ATTEMPT TO READ FILE OPENED FOR WRITE',
//!      * ' FILE=',2A4,' UNIT=',I4 )
//!    55 FORMAT(' FILE IS ALREADY OPENED-FILE ',2A4, ' UNIT=', I4 )
//!    65 FORMAT(' ATTEMPT TO WRITE LESS THAN ONE WORD',
//!      *       ' ON FILE ',2A4,' UNIT= ',I4 )
//!    75 FORMAT(' ATTEMPT TO WRITE ON FILE OPENED FOR READ ',
//!      *       '-FILE=',2A4,' UNIT =',I4)
//!    85 FORMAT(//,' ****** GINO SUBSYSTEM WILL EXTEND FILE ',2A4,
//!      *       ' ON UNIT',I4,' TO UNIT',I4,' ******' )
//!    95 FORMAT(//,' INSUFFICIENT SPACE ALLOCATION ON FILE NPTP',
//!      *      ' -, NUMBER OF BLOCKS WRITTEN WERE ',I10)
//!  1025 FORMAT(' INCORRECT BLOCK NUMBER ENCOUNTERED',
//!      *       ' ON FILE ',2A4,' UNIT=',I4)
//!   ...
//! 91000 FORMAT(' I/O ERROR #',I6,' ON FILE ',Z8,' NAME=',2A4,' UNIT=',I4)
//! 92000 FORMAT(//' CONTENTS OF MDSFCB' )
//! 92001 FORMAT(//' CONTENTS OF FCB' )
//! 92003 FORMAT(I3,'-',I3,I7,4I5,I12,I2,4I7,1X,2A4,I4,2I8)
//! 92002 FORMAT(/,' CONTENTS OF / DBM / FOLLOW:'
//!      &,/,' IDBBAS =',I8,' IDBFRE =',I8,' IDBDIR =',I8,' INDBAS =',I8
//!      &,/,' INDCLR =',I8,' INDCBP =',I8,' NBLOCK =',I8,' LENALC =',I8
//!      &,/,' IOCODE =',I8,' IFILEX =',I8,' NAME   =',I8,' MAXALC =',I8
//!      &,/,' MAXBLK =',I8,' MAXDSK =',I8,' IDBLEN =',I8,' IDBADR =',I8
//!      &,/,' IBASBF =',I8,' INDDIR =',I8,' NUMOPN =',I8,' NUMCLS =',I8
//!      &,/,' NUMWRI =',I8,' NUMREA =',I8,' LENOPC =',I8)
//! 94510 FORMAT(//' CONTENTS OF I/O BUFFER' )
//! 95020 FORMAT(//' CONTENTS OF SOFCOM ')
//! 95030 FORMAT(//' CONTENTS OF SYS ')
//! 96000 FORMAT(//' CONTENTS OF /DSIO/')
//! 97000 FORMAT(//' CONTENTS OF /DDIOSV/')
//! 97001 FORMAT(I5,2I10)
//! ```
//!
//! The Fortran remains the oracle; `parity/golden/dsmsg.txt` is captured
//! from `parity/drivers/dsmsg.f` built against the pinned baseline.
//!
//! Two gfortran behaviours are reproduced deliberately because the golden
//! was captured from gfortran: `A` edit descriptors right-justify their
//! value inside the field width, and `Z` edit descriptors emit blank-padded
//! upper-case hexadecimal rather than zero-padded hexadecimal.

/// `MAXFCB` from `DSIOF.COM`.
pub const MAXFCB: usize = 89;
/// `MAXPRI` from `DSIOF.COM`.
pub const MAXPRI: usize = 80;
/// Length of `COMMON / XFIST / IFIST( 100 )`.
pub const IFIST_LEN: usize = 100;
/// Length of `COMMON / ZZZZZZ/ IBASE( 700000 )`.
pub const IBASE_LEN: usize = 700000;

/// 0-based index of `FCB( k, j )`, a `FCB(17,MAXFCB)` column-major array.
#[inline]
fn fcb_at(k: i32, j: i32) -> usize {
    (j - 1) as usize * 17 + (k - 1) as usize
}

/// 0-based index of `IFLPOS( k, j )`, an `IFLPOS(2,MAXPRI)` array.
#[inline]
fn iflpos_at(k: i32, j: i32) -> usize {
    (j - 1) as usize * 2 + (k - 1) as usize
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON` state `DSMSG` reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DsmsgState {
    // ---- COMMON / DBM / ----
    /// `IDBBAS`.
    pub idbbas: i32,
    /// `IDBFRE`.
    pub idbfre: i32,
    /// `IDBDIR`.
    pub idbdir: i32,
    /// `INDBAS`.
    pub indbas: i32,
    /// `INDCLR`.
    pub indclr: i32,
    /// `INDCBP`.
    pub indcbp: i32,
    /// `NBLOCK`.
    pub nblock: i32,
    /// `LENALC`.
    pub lenalc: i32,
    /// `IOCODE`.
    pub iocode: i32,
    /// `IFILEX`.
    pub ifilex: i32,
    /// `NAME`.
    pub name: i32,
    /// `MAXALC`.
    pub maxalc: i32,
    /// `MAXBLK`.
    pub maxblk: i32,
    /// `MAXDSK`.
    pub maxdsk: i32,
    /// `IDBLEN`.
    pub idblen: i32,
    /// `IDBADR`.
    pub idbadr: i32,
    /// `IBASBF`.
    pub ibasbf: i32,
    /// `INDDIR`.
    pub inddir: i32,
    /// `NUMOPN`.
    pub numopn: i32,
    /// `NUMCLS`.
    pub numcls: i32,
    /// `NUMWRI`.
    pub numwri: i32,
    /// `NUMREA`.
    pub numrea: i32,
    /// `LENOPC`.
    pub lenopc: i32,

    // ---- COMMON / DSIO / ----
    /// `IOERR`.
    pub ioerr: i32,
    /// `IDSN`.
    pub idsn: i32,
    /// `NBUFF`.
    pub nbuff: i32,
    /// `LENDSP`.
    pub lendsp: i32,
    /// `IEOR` (equivalenced to `GINO( 1 )` in the oracle).
    pub ieor: i32,

    // ---- COMMON / FCB / ----
    /// `FCB(17,MAXFCB)`, 0-based.
    pub fcb: Vec<i32>,
    // ---- COMMON / GINOX / ----
    /// `MDSFCB(3,MAXFCB)`, 0-based.
    pub mdsfcb: Vec<i32>,
    // ---- COMMON / DDIOSV / ----
    /// `IFLPOS(2,MAXPRI)`, 0-based.
    pub iflpos: Vec<i32>,
    // ---- COMMON / SOFCOM / ----
    /// `NFILES`.
    pub nfiles: i32,
    // ---- COMMON / SYS / ----
    /// `BLKSIZ`.
    pub blksiz: i32,
    // ---- COMMON / SYSTEM / ----
    /// `IWR`.
    pub iwr: i32,
    /// `LOUT`.
    pub lout: i32,
    /// `NLLOG`.
    pub nllog: i32,
    /// `LOGLIN`.
    pub loglin: i32,
    // ---- COMMON / XFIST / ----
    /// `LFIST`.
    pub lfist: i32,
    /// `NFIST`.
    pub nfist: i32,
    /// `IFIST(100)`, 0-based.
    pub ifist: Vec<i32>,
    // ---- COMMON / XFIAT / ----
    /// `IFIAT(643)`, 0-based.
    pub ifiat: Vec<i32>,
    // ---- COMMON / ZZZZZZ/ ----
    /// `IBASE(700000)`, 0-based.
    pub ibase: Vec<i32>,
}

impl DsmsgState {
    /// A zeroed state, matching a freshly loaded `COMMON` area.
    pub fn new() -> Self {
        DsmsgState {
            idbbas: 0,
            idbfre: 0,
            idbdir: 0,
            indbas: 0,
            indclr: 0,
            indcbp: 0,
            nblock: 0,
            lenalc: 0,
            iocode: 0,
            ifilex: 0,
            name: 0,
            maxalc: 0,
            maxblk: 0,
            maxdsk: 0,
            idblen: 0,
            idbadr: 0,
            ibasbf: 0,
            inddir: 0,
            numopn: 0,
            numcls: 0,
            numwri: 0,
            numrea: 0,
            lenopc: 0,
            ioerr: 0,
            idsn: 0,
            nbuff: 0,
            lendsp: 0,
            ieor: 0,
            fcb: vec![0; 17 * MAXFCB],
            mdsfcb: vec![0; 3 * MAXFCB],
            iflpos: vec![0; 2 * MAXPRI],
            nfiles: 0,
            blksiz: 0,
            iwr: 6,
            lout: 6,
            nllog: 0,
            loglin: 0,
            lfist: 0,
            nfist: 0,
            ifist: vec![0; IFIST_LEN],
            ifiat: vec![0; 643],
            ibase: vec![0; IBASE_LEN],
        }
    }
}

impl Default for DsmsgState {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Edit-descriptor emulation
// ---------------------------------------------------------------------------

/// `Iw`: right-justified decimal integer in a field of `w` columns.
///
/// A value that does not fit is replaced by `w` asterisks, as gfortran does.
fn i_fmt(w: usize, v: i32) -> String {
    let s = v.to_string();
    if s.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// `Zw`: right-justified upper-case hexadecimal in a field of `w` columns.
///
/// gfortran blanks the unused columns instead of zero-filling them, and the
/// golden was captured from gfortran, so the blanks are reproduced here.
fn z_fmt(w: usize, v: i32) -> String {
    let s = format!("{:X}", v as u32);
    if s.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// `Aw`: the value right-justified in a field of `w` columns.
///
/// gfortran right-justifies character output inside an `A` field; the golden
/// was captured from gfortran, so the same justification is used here.
fn a_fmt(w: usize, s: &str) -> String {
    if s.len() > w {
        s[..w].to_string()
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// The eight characters of `XNAME(2)`, a pair of 4-character Hollerith words.
///
/// gfortran stores each word as a little-endian 32-bit integer, so the bytes
/// are recovered in that order.
fn xname_chars(xname: &[i32; 2]) -> [u8; 8] {
    let mut out = [b' '; 8];
    for (i, word) in xname.iter().enumerate() {
        let bytes = word.to_le_bytes();
        out[i * 4..i * 4 + 4].copy_from_slice(&bytes);
    }
    out
}

/// `2A4` of `XNAME`.
fn xname_field(xname: &[i32; 2]) -> String {
    let chars = xname_chars(xname);
    let mut out = String::new();
    for half in 0..2 {
        let s: String = chars[half * 4..half * 4 + 4]
            .iter()
            .map(|&b| b as char)
            .collect();
        out.push_str(&a_fmt(4, &s));
    }
    out
}

/// A 4-character Hollerith word built from four bytes.
fn hollerith(s: &[u8; 4]) -> i32 {
    i32::from_le_bytes(*s)
}

// ---------------------------------------------------------------------------
// FNAME — `mis/fname.f`
// ---------------------------------------------------------------------------

/// `FIST( j )` of `COMMON / XFIST / FIST(2)`, 1-based.
///
/// `FIST(1)` is `LFIST`, `FIST(2)` is `NFIST`, and `FIST(3..)` overlays
/// `IFIST(1..)`.
fn fist(state: &DsmsgState, j: i32) -> i32 {
    match j {
        1 => state.lfist,
        2 => state.nfist,
        _ => state.ifist[at(j - 2)],
    }
}

/// Port of `FNAME`: resolve a file number to its two-word BCD descriptor.
///
/// Returns `NAME(2)`. A file that is absent from `/XFIST/` yields the
/// `' (NO'` / `'NE) '` placeholder; a file present with a non-positive
/// index yields `NAME(1) = FILE` and a blank second word.
pub fn fname(state: &DsmsgState, file: i32) -> [i32; 2] {
    const NON1: [u8; 4] = *b" (NO";
    const NON2: [u8; 4] = *b"NE) ";
    const NBLANK: [u8; 4] = *b"    ";

    let n = fist(state, 2) * 2 + 2;
    let mut j = 3;
    while j <= n {
        if file == fist(state, j) {
            let k = fist(state, j + 1);
            if k <= 0 {
                return [file, hollerith(&NBLANK)];
            }
            // The `FIAT` branch returns raw BCD words; the driver never
            // reaches it, but the transcription is kept complete.
            let ix = k + 2;
            return [state.ifiat[at(ix)], state.ifiat[at(ix + 1)]];
        }
        j += 2;
    }
    [hollerith(&NON1), hollerith(&NON2)]
}

// ---------------------------------------------------------------------------
// DSMSG
// ---------------------------------------------------------------------------

/// Port of `DSMSG`: emit the diagnostic text for `IFLAG` and, for the
/// dump-class flags, the full `COMMON` snapshot.
///
/// The oracle writes to `IWR` and `LOUT`; both are unit 6 in the driver, so
/// the text is returned as one string in emission order.
pub fn dsmsg(state: &mut DsmsgState, iflag: i32) -> String {
    let mut out = String::new();

    // CALL FNAME ( NAME, XNAME )
    let mut xname = fname(state, state.name);
    if xname[0] == 0 {
        // DATA BLANK / 1H / with BLANK declared INTEGER: gfortran blank-pads
        // the one-character Hollerith to a full word.
        xname[0] = 0x2020_2020;
        xname[1] = 0x2020_2020;
    }
    let xf = xname_field(&xname);

    if iflag.abs() == 777 {
        return dump(state, iflag, &xf, out);
    }

    if iflag != 1 && iflag != 2 && iflag != 8 {
        // FORMAT( ' I/O SUBSYSTEM ERROR NUMBER', I10 )
        out.push_str(" I/O SUBSYSTEM ERROR NUMBER");
        out.push_str(&i_fmt(10, iflag));
        out.push('\n');
    }

    if iflag > 100 {
        return dispatch_1000(state, iflag, &xf, out);
    }

    // GO TO ( 10, 20, 30, 40, 50, 60, 70, 80, 90 ), IFLAG
    // An out-of-range selector falls through to the statement after the
    // computed GOTO, which is label 10.
    match iflag {
        1 => {
            // FORMAT( 40X, A6, 2A4, 2X, I2 )
            out.push_str(&" ".repeat(40));
            out.push_str(&a_fmt(6, "OPEN "));
            out.push_str(&xf);
            out.push_str("  ");
            out.push_str(&i_fmt(2, state.iocode));
            out.push('\n');
            state.loglin += 1;
        }
        2 => {
            out.push_str(&" ".repeat(40));
            out.push_str(&a_fmt(6, "CLOSE "));
            out.push_str(&xf);
            out.push_str("  ");
            out.push_str(&i_fmt(2, state.iocode));
            out.push('\n');
            state.loglin += 1;
        }
        3 => {
            // FORMAT( ' BUFFER CONFLICTS WITH EXISTING BUFFERS',
            //         ' ON FILE ',2A4, ' LOGICAL UNIT', I4 )
            out.push_str(" BUFFER CONFLICTS WITH EXISTING BUFFERS ON FILE ");
            out.push_str(&xf);
            out.push_str(" LOGICAL UNIT");
            out.push_str(&i_fmt(4, state.ifilex));
            out.push('\n');
            return mesage(out);
        }
        4 => {
            // FORMAT(' ATTEMPT TO READ FILE OPENED FOR WRITE',
            //        ' FILE=',2A4,' UNIT=',I4 )
            out.push_str(" ATTEMPT TO READ FILE OPENED FOR WRITE FILE=");
            out.push_str(&xf);
            out.push_str(" UNIT=");
            out.push_str(&i_fmt(4, state.ifilex));
            out.push('\n');
            return dump(state, iflag, &xf, out);
        }
        5 => {
            // FORMAT(' FILE IS ALREADY OPENED-FILE ',2A4, ' UNIT=', I4 )
            out.push_str(" FILE IS ALREADY OPENED-FILE ");
            out.push_str(&xf);
            out.push_str(" UNIT=");
            out.push_str(&i_fmt(4, state.ifilex));
            out.push('\n');
            return mesage(out);
        }
        6 => {
            // FORMAT(' ATTEMPT TO WRITE LESS THAN ONE WORD',
            //        ' ON FILE ',2A4,' UNIT= ',I4 )
            out.push_str(" ATTEMPT TO WRITE LESS THAN ONE WORD ON FILE ");
            out.push_str(&xf);
            out.push_str(" UNIT= ");
            out.push_str(&i_fmt(4, state.ifilex));
            out.push('\n');
            return mesage(out);
        }
        7 => {
            // FORMAT(' ATTEMPT TO WRITE ON FILE OPENED FOR READ ',
            //        '-FILE=',2A4,' UNIT =',I4)
            out.push_str(" ATTEMPT TO WRITE ON FILE OPENED FOR READ -FILE=");
            out.push_str(&xf);
            out.push_str(" UNIT =");
            out.push_str(&i_fmt(4, state.ifilex));
            out.push('\n');
            return dump(state, iflag, &xf, out);
        }
        8 => {
            // FORMAT(//,' ****** GINO SUBSYSTEM WILL EXTEND FILE ',2A4,
            //        ' ON UNIT',I4,' TO UNIT',I4,' ******' )
            out.push_str("\n\n ****** GINO SUBSYSTEM WILL EXTEND FILE ");
            out.push_str(&xf);
            out.push_str(" ON UNIT");
            out.push_str(&i_fmt(4, state.ifilex));
            out.push_str(" TO UNIT");
            out.push_str(&i_fmt(4, state.idsn));
            out.push_str(" ******\n");
        }
        9 => {
            // FORMAT(//,' INSUFFICIENT SPACE ALLOCATION ON FILE NPTP',
            //        ' -, NUMBER OF BLOCKS WRITTEN WERE ',I10)
            out.push_str("\n\n INSUFFICIENT SPACE ALLOCATION ON FILE NPTP");
            out.push_str(" -, NUMBER OF BLOCKS WRITTEN WERE ");
            out.push_str(&i_fmt(10, state.nblock));
            out.push('\n');
            return mesage(out);
        }
        _ => {
            // Out-of-range selector: fall through to label 10.
            out.push_str(&" ".repeat(40));
            out.push_str(&a_fmt(6, "OPEN "));
            out.push_str(&xf);
            out.push_str("  ");
            out.push_str(&i_fmt(2, state.iocode));
            out.push('\n');
            state.loglin += 1;
        }
    }

    // GO TO 90000
    out
}

/// `99999 CALL MESAGE (-61, 0, 0)`.
fn mesage(mut out: String) -> String {
    out.push_str("MESAGE");
    out.push_str(&i_fmt(6, -61));
    out.push_str(&i_fmt(6, 0));
    out.push('\n');
    out
}

/// The `IFLAG .GT. 100` branch: `ITEMP = IFLAG - 100` selects one of the
/// 24 detailed messages, and every arm falls through to label 7000.
fn dispatch_1000(state: &mut DsmsgState, iflag: i32, xf: &str, mut out: String) -> String {
    let itemp = iflag - 100;
    // (prefix, suffix) where the suffix is the trailing edit descriptor.
    let (head, tail): (&str, &str) = match itemp {
        1 => return dump(state, iflag, xf, out),
        2 => (
            " INCORRECT BLOCK NUMBER ENCOUNTERED ON FILE ",
            " UNIT=",
        ),
        3 => (
            " EXPECTED RH, SB, EF, OR EB CONTROL WORD ON FILE ",
            " UNIT=",
        ),
        4 => (" EXPECTED RT CONTROL WORD ON FILE ", " UNIT="),
        5 => (" EXPECTED RH OR EF CONTROL WORD ON FILE ", " UNIT="),
        6 => (" EXPECTED RH, EB OR SB CONTROL WORD ON FILE ", " UNIT="),
        7 => (
            " REFERENCE IS MADE TO FILE ",
            " THAT IS NOT OPENED-UNIT=",
        ),
        8 => (
            " INSUFFICIENT SPACE FOR I/O CONTROL WORDS ON FILE ",
            " UNIT=",
        ),
        9 => (" TOO MANY TERMS WRITTEN TO STRING ON FILE ", " UNIT="),
        10 => (" EXPECTED A SB OR EB CONTROL WORD ON FILE ", " UNIT="),
        11 => (" EXPECTED A CH CONTROL WORD ON FILE ", " UNIT="),
        12 => (
            " EXPECTED A SE, SD, CT, OR SH CONTROL WORD ON FILE ",
            " UNIT=",
        ),
        13 => (" ERROR  - CLR.GT. LCW  ON FILE ", " UNIT="),
        14 => (" EXPECTED A RT CONTROL WORD ON FILE ", " UNIT="),
        15 => (" EXPECTED A CH CONTROL WORD ON FILE ", " UNIT="),
        16 => (
            " EXPECTED A CH,ST,SH,SD,RT, OR SE CONTROL WORD ON FILE ",
            " UNIT=",
        ),
        17 => (" EXPECTED A ST CONTROL WORD ON FILE ", " UNIT="),
        18 => (
            " TYPIN OR TYPOUT FOR MATRIX PACK IS OUT OF RANGE ON FILE ",
            " UNIT=",
        ),
        19 => (" NON-ASCENDING ROW NUMBER GIVEN ON FILE ", " UNIT="),
        20 => (
            " FILE NAME DOES NOT MATCH STRING CONTROL BLOCK FOR FILE ",
            " UNIT=",
        ),
        21 => (" INVALID UNIT NUMBER IN MDSFCB FOR FILE ", " UNIT="),
        22 => (
            " INSUFFICIENT NUMBER OF FILES AVAILABLE FOR FILE ",
            " UNIT=",
        ),
        // 1230 / 1240 are bare CONTINUEs, and an out-of-range selector
        // falls through to the commented-out 1010 arm; both reach 7000.
        _ => return dump(state, iflag, xf, out),
    };
    out.push_str(head);
    out.push_str(xf);
    out.push_str(tail);
    if itemp == 19 {
        // FORMAT( ... ,' UNIT=',I10)
        out.push_str(&i_fmt(10, state.ifilex));
    } else {
        out.push_str(&i_fmt(4, state.ifilex));
    }
    out.push('\n');
    dump(state, iflag, xf, out)
}

/// Label 7000 / 7770: the `COMMON` snapshot, then `MESAGE (-61, 0, 0)`.
fn dump(state: &mut DsmsgState, iflag: i32, xf: &str, mut out: String) -> String {

    // 91000 FORMAT(' I/O ERROR #',I6,' ON FILE ',Z8,' NAME=',2A4,' UNIT=',I4)
    out.push_str(" I/O ERROR #");
    out.push_str(&i_fmt(6, state.ioerr));
    out.push_str(" ON FILE ");
    out.push_str(&z_fmt(8, state.name));
    out.push_str(" NAME=");
    out.push_str(xf);
    out.push_str(" UNIT=");
    out.push_str(&i_fmt(4, state.ifilex));
    out.push('\n');

    // 92000 FORMAT(//' CONTENTS OF MDSFCB' )
    out.push_str("\n\n CONTENTS OF MDSFCB\n");
    for i in 1..=MAXFCB as i32 {
        // CALL DSHXDD ( I, MDSFCB( 1, I ), 3 )
        out.push_str("DSHXDD");
        out.push_str(&i_fmt(5, i));
        out.push_str(&i_fmt(5, 3));
        out.push('\n');
    }

    // 92001 FORMAT(//' CONTENTS OF FCB' )
    out.push_str("\n\n CONTENTS OF FCB\n");
    for i in 1..=80i32 {
        // 92003 FORMAT(I3,'-',I3,I7,4I5,I12,I2,4I7,1X,2A4,I4,2I8)
        out.push_str(&i_fmt(3, i));
        out.push('-');
        out.push_str(&i_fmt(3, state.fcb[fcb_at(1, i)]));
        out.push_str(&i_fmt(7, state.fcb[fcb_at(2, i)]));
        for k in 3..=6 {
            out.push_str(&i_fmt(5, state.fcb[fcb_at(k, i)]));
        }
        out.push_str(&i_fmt(12, state.fcb[fcb_at(7, i)]));
        out.push_str(&i_fmt(2, state.fcb[fcb_at(8, i)]));
        for k in 9..=12 {
            out.push_str(&i_fmt(7, state.fcb[fcb_at(k, i)]));
        }
        out.push(' ');
        let pair = [state.fcb[fcb_at(13, i)], state.fcb[fcb_at(14, i)]];
        out.push_str(&xname_field(&pair));
        out.push_str(&i_fmt(4, state.fcb[fcb_at(15, i)]));
        out.push_str(&i_fmt(8, state.fcb[fcb_at(16, i)]));
        out.push_str(&i_fmt(8, state.fcb[fcb_at(17, i)]));
        out.push('\n');
    }

    // 92002 FORMAT(/,' CONTENTS OF / DBM / FOLLOW:' ... )
    out.push_str("\n CONTENTS OF / DBM / FOLLOW:\n");
    let dbm: [(&str, i32); 23] = [
        (" IDBBAS =", state.idbbas),
        (" IDBFRE =", state.idbfre),
        (" IDBDIR =", state.idbdir),
        (" INDBAS =", state.indbas),
        (" INDCLR =", state.indclr),
        (" INDCBP =", state.indcbp),
        (" NBLOCK =", state.nblock),
        (" LENALC =", state.lenalc),
        (" IOCODE =", state.iocode),
        (" IFILEX =", state.ifilex),
        (" NAME   =", state.name),
        (" MAXALC =", state.maxalc),
        (" MAXBLK =", state.maxblk),
        (" MAXDSK =", state.maxdsk),
        (" IDBLEN =", state.idblen),
        (" IDBADR =", state.idbadr),
        (" IBASBF =", state.ibasbf),
        (" INDDIR =", state.inddir),
        (" NUMOPN =", state.numopn),
        (" NUMCLS =", state.numcls),
        (" NUMWRI =", state.numwri),
        (" NUMREA =", state.numrea),
        (" LENOPC =", state.lenopc),
    ];
    for (row, chunk) in dbm.chunks(4).enumerate() {
        if row > 0 {
            out.push('\n');
        }
        for (label, value) in chunk {
            out.push_str(label);
            out.push_str(&i_fmt(8, *value));
        }
    }
    out.push('\n');

    // IF ( IFLAG .GE. 118 .AND. IFLAG .LE. 120 ) GO TO 946
    if (118..=120).contains(&iflag) {
        return mesage(out);
    }

    // 95020 FORMAT(//' CONTENTS OF SOFCOM ' )
    out.push_str("\n\n CONTENTS OF SOFCOM \n");
    // CALL DSHXDP ( NFILES, 16 )
    out.push_str("DSHXDP");
    out.push_str(&i_fmt(5, 16));
    out.push('\n');

    // 95030 FORMAT(//' CONTENTS OF SYS ' )
    out.push_str("\n\n CONTENTS OF SYS \n");
    // CALL DSHXDP ( BLKSIZ, 1 )
    out.push_str("DSHXDP");
    out.push_str(&i_fmt(5, 1));
    out.push('\n');

    // 96000 FORMAT(//' CONTENTS OF /DSIO/')
    out.push_str("\n\n CONTENTS OF /DSIO/\n");
    // CALL DSHXDP ( IEOR, 59 )
    out.push_str("DSHXDP");
    out.push_str(&i_fmt(5, 59));
    out.push('\n');

    // 97000 FORMAT(//' CONTENTS OF /DDIOSV/')
    out.push_str("\n\n CONTENTS OF /DDIOSV/\n");
    for i in 1..=MAXPRI as i32 {
        // 97001 FORMAT(I5,2I10)
        out.push_str(&i_fmt(5, i));
        out.push_str(&i_fmt(10, state.iflpos[iflpos_at(1, i)]));
        out.push_str(&i_fmt(10, state.iflpos[iflpos_at(2, i)]));
        out.push('\n');
    }

    // LOOP = (NBUFF+LENDSP) / 8 + 4
    let loop_count = (state.nbuff + state.lendsp) / 8 + 4;
    // 94510 FORMAT(//' CONTENTS OF I/O BUFFER' )
    out.push_str("\n\n CONTENTS OF I/O BUFFER\n");
    for i in 1..=loop_count {
        let iii = (i - 1) * 8 + 1;
        // CALL DSHXDD ( III, IBASE( INDEX ), 8 )
        out.push_str("DSHXDD");
        out.push_str(&i_fmt(5, iii));
        out.push_str(&i_fmt(5, 8));
        out.push('\n');
    }

    // CALL DBMDIA
    out.push_str("DBMDIA\n");

    // 946 IF ( IFLAG .NE. 777 ) GO TO 99999
    if iflag != 777 {
        return mesage(out);
    }
    out
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// The `COMMON` image `parity/drivers/dsmsg.f` establishes before the
    /// first `CALL DSMSG`.
    fn base_state() -> DsmsgState {
        let mut s = DsmsgState::new();
        // DO 10 J = 1, MAXFCB / FCB( 13, J ) = BLANK / FCB( 14, J ) = BLANK
        for j in 1..=MAXFCB as i32 {
            s.fcb[fcb_at(13, j)] = 0x2020_2020;
            s.fcb[fcb_at(14, j)] = 0x2020_2020;
        }
        s.iwr = 6;
        s.lout = 6;
        s.nllog = 0;
        s.loglin = 0;
        s.iocode = 3;
        s.ifilex = 1;
        s.idsn = 2;
        s.nblock = 4;
        s.indbas = 1;
        s.nfiles = 0;
        s.blksiz = 0;
        s.lfist = 0;
        s.nfist = 1;
        s.ifist[0] = 0;
        s.ifist[1] = 0;
        s
    }

    /// Replay `parity/drivers/dsmsg.f` and return its stdout.
    fn run_driver() -> String {
        let mut s = base_state();
        let mut out = String::new();

        for section in 1..=2i32 {
            if section == 1 {
                s.name = 42;
                s.ifist[0] = 43;
            } else {
                s.name = 0;
                s.ifist[0] = 0;
            }
            // 900 FORMAT('SECTION',I2,1X,'NAME=',I6)
            out.push_str("SECTION");
            out.push_str(&i_fmt(2, section));
            out.push(' ');
            out.push_str("NAME=");
            out.push_str(&i_fmt(6, s.name));
            out.push('\n');

            let flags: &[i32] = if section == 1 {
                &[1, 2, 3, 5, 6, 8, 9, 4, 7, 102, 777]
            } else {
                &[1, 2, 8]
            };
            for &iflag in flags {
                // 901 FORMAT('CALL IFLAG=',I6)
                out.push_str("CALL IFLAG=");
                out.push_str(&i_fmt(6, iflag));
                out.push('\n');
                out.push_str(&dsmsg(&mut s, iflag));
            }

            // 902 FORMAT('LOGLIN=',I6)
            out.push_str("LOGLIN=");
            out.push_str(&i_fmt(6, s.loglin));
            out.push('\n');
        }

        out
    }

    #[test]
    fn dsmsg_matches_fortran_golden() {
        let got = run_driver();
        let want = include_str!("../../../../parity/golden/dsmsg.txt");
        assert_eq!(got, want, "DSMSG output differs from Fortran golden");
    }

    #[test]
    fn fname_placeholder_and_blank_paths() {
        let mut s = base_state();
        // Absent from /XFIST/ -> ' (NO' / 'NE) '.
        s.ifist[0] = 43;
        assert_eq!(fname(&s, 42), [hollerith(b" (NO"), hollerith(b"NE) ")]);
        // Present with a non-positive index -> FILE plus a blank word.
        s.ifist[0] = 0;
        assert_eq!(fname(&s, 0), [0, hollerith(b"    ")]);
    }

    #[test]
    fn z_edit_descriptor_blanks_unused_columns() {
        assert_eq!(z_fmt(8, 0), "       0");
        assert_eq!(z_fmt(8, 42), "      2A");
        assert_eq!(z_fmt(8, -1), "FFFFFFFF");
    }

    #[test]
    fn a_edit_descriptor_right_justifies() {
        assert_eq!(a_fmt(6, "OPEN "), " OPEN ");
        assert_eq!(a_fmt(6, "CLOSE "), "CLOSE ");
        assert_eq!(a_fmt(4, " (NO"), " (NO");
    }
}
