//! Port of `mds/dbmmgr.f` — the in-memory data base manager.
//!
//! `DBMMGR` is the single entry point every DSIO caller goes through. It
//! dispatches on `OPCODE`:
//!
//! ```text
//! 1  OPEN      2  CLOSE     3  REWIND    4  WRITE     5  READ
//! 6  POSITION  7  DELETE    8  WRTBLK    9  RDBLK
//! ```
//!
//! and either walks the in-memory block chain held in `/ZZZZZZ/` or hands the
//! request to `DBMIO`, which owns the external file.
//!
//! The Fortran source is 566 lines of `GO TO`; the port keeps the original
//! label numbers as the arms of a small state machine so the control flow can
//! be checked against the oracle line by line. Every label that the Fortran
//! can reach is present, including the two fall-throughs (`190` into `200` and
//! `570` into `600`) that make an error path continue into the next opcode.
//!
//! State ownership follows the same rule as the other DSIO ports: nothing is a
//! global. `/DBM/` is [`DbmState`], `/FCB/` is a `&mut [i32]` laid out
//! column-major exactly like `FCB(17,89)`, and `/ZZZZZZ/` is a `&mut [i32]`.
//! The four routines that touch the outside world — `DBMIO`, `DBMFDP`,
//! `DSMSG` and `MESAGE` — plus `DBMDMP` and the `WRITE(IWR,...)` diagnostics
//! are behind the [`DbmIo`] trait, so a test can record them and a real caller
//! can wire them to the file system.
//!
//! Three details of the oracle are preserved literally because they are
//! observable:
//!
//! * `LENBUF` and `NBUFF3` are plain locals, not `SAVE`d, but the pinned
//!   baseline is built with `-fno-automatic` (`scripts/build-baseline.sh`), so
//!   they keep their value between calls. They live in [`DbmState`] here.
//! * `LOCFX( MEM(I) ) - IBASBF + 1` is the 1-based word offset of `MEM(I)`
//!   from the base of `/ZZZZZZ/`, i.e. exactly `I`. The absolute address is
//!   never modelled, only the offset, which is what `FCB(2,IFILEX)` stores.
//! * `DBMALB`, `DBMREL`, `DBMRLB` and `DBMMOV` are separate modules. `DBMRLB`
//!   and `DBMMOV` are already ported and are reused; `DBMALB` and `DBMREL` are
//!   not, so they are ported here as private helpers and marked as such.

use crate::mis::dbmmov::dbmmov;
use crate::mis::dbmrlb::dbmrlb;

/// Number of `FCB` rows: `FCB(17,MAXFCB)`.
pub const FCB_ROWS: usize = 17;

/// Number of `FCB` columns: `MAXFCB` from `DSIOF.COM`.
pub const MAXFCB: usize = 89;

/// `4HCASE` — the case control file name.
const CASE: i32 = 0x4341_5345;
/// `4HXYCD`
const XYCD: i32 = 0x5859_4344;
/// `4HPCDB`
const PCDB: i32 = 0x5043_4442;
/// `4HPOOL`
const POOL: i32 = 0x504F_4F4C;
/// `4HXPDT`
const XPDT: i32 = 0x5850_4454;

/// 1-based word index into `/ZZZZZZ/`.
#[inline]
fn word(i: i32) -> usize {
    (i - 1) as usize
}

/// 1-based `(row, column)` index into the column-major `FCB(17,MAXFCB)`.
#[inline]
fn fcb_word(i: i32, j: i32) -> usize {
    ((j - 1) as usize) * FCB_ROWS + ((i - 1) as usize)
}

/// `LOCFX( MEM(I) )`: the word address of `MEM(I)`. `LOCFX` is
/// `LOC(I)/(LQRO/1000)` from `mds/mapfns.f`, so it is a word address. The
/// absolute base is not modelled — it is neither deterministic nor observable
/// — so the base of `/ZZZZZZ/` is taken to be word address 0 and `MEM(I)` is
/// at `I - 1`. `IBASBF` is `LOCFX(MEM)`, i.e. 0, and
/// `LOCFX(MEM(I)) - IBASBF + 1` is exactly `I`.
#[inline]
fn locfx_mem(i: i32) -> i32 {
    i - 1
}

/// Render one `A4` word the way the oracle stores it: four characters in
/// memory order, low byte first on a little-endian machine.
fn a4(w: i32) -> String {
    let b = w.to_le_bytes();
    b.iter().map(|&c| c as char).collect()
}

/// The `/DBM/` common block from `DSIOF.COM`, plus the two saved locals that
/// `-fno-automatic` keeps alive between calls.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DbmState {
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
    /// `DATA LENBUF / 0 /` — set on the first call, then reused.
    pub lenbuf: i32,
    /// `NBUFF3 = ISYSBF - 4` — set on the first call, then reused.
    pub nbuff3: i32,
}

impl DbmState {
    /// A zeroed `/DBM/`, i.e. the state before the first `DBMMGR` call.
    pub fn new() -> Self {
        Self::default()
    }
}

/// The routines `DBMMGR` calls that reach outside the in-memory data base.
///
/// The Fortran calls them with no arguments and reads the arguments out of the
/// shared COMMON blocks; here the state is passed explicitly so a test can
/// record exactly what the oracle would have printed.
pub trait DbmIo {
    /// `CALL DBMIO ( OPCODE )` — external file I/O.
    fn dbmio(&mut self, opcode: i32, st: &DbmState);
    /// `CALL DBMFDP` — dump the FCB.
    fn dbmfdp(&mut self);
    /// `CALL DBMDMP` — dump the directory (only reached from `DBMREL`).
    fn dbmdmp(&mut self);
    /// `CALL DSMSG ( IFLAG )`.
    fn dsmsg(&mut self, iflag: i32);
    /// `CALL MESAGE ( NO, PARM, NAME )`.
    fn mesage(&mut self, no: i32, parm: i32, name: i32);
    /// `WRITE ( IWR, ... )` — the diagnostics `DBMMGR` writes itself.
    fn iwr(&mut self, text: &str);
}
/// Port of `mds/dbmalb.f` — allocate a block of `lenreq` words from the free
/// chain and return its 1-based offset in `mem`, or `-1` when the chain is
/// exhausted.
///
/// This is a private helper of [`dbmmgr`]: `DBMALB` is not a ticket of its own
/// yet, and `DBMMGR` is its only caller in the paths this module exercises.
/// The free-block layout is `prev, next, length` in the first three words.
fn dbmalb(mem: &mut [i32], idbfre: &mut i32, lenreq: i32) -> i32 {
    // NEXT = IDBFRE
    let mut next = *idbfre;
    // IF ( IDBFRE .EQ. 0 ) GO TO 701
    if *idbfre == 0 {
        return -1;
    }

    // 10 OBTAIN THE LENGTH OF THE FREE BLOCK
    let mut lenavl;
    loop {
        lenavl = mem[word(next + 2)];
        // IF ( LENAVL .GE. LENREQ ) GO TO 100
        if lenavl >= lenreq {
            break;
        }
        // MEMORY NOT AVAILABLE IN THIS BLOCK, CHECK FOR OTHER BLOCKS
        next = mem[word(next + 1)];
        // IF NO MORE FREE BLOCKS, RETURN WITH INDEX SET TO -1
        if next == 0 {
            return -1;
        }
    }

    // 100 RETURN POINTER FOR THIS BLOCK
    let index = next;
    // IF ( LENREQ .NE. LENAVL ) GO TO 200
    if lenreq != lenavl {
        // 200 COME HERE WHEN FREE BLOCK HAS MORE SPACE THEN REQUESTED
        let newind = index + lenreq + 4;
        let iprev = mem[word(index)];
        let next = mem[word(index + 1)];
        // CHECK TO DETERMINE IF ANY SPACE REMAINS
        if lenavl - lenreq - 4 <= 0 {
            // 240 FREE CHAIN IS EXHAUSTED
            *idbfre = 0;
            return index;
        }
        // RECOMPUTE FREE SPACE AND SET UP CHAIN WORDS
        mem[word(newind + 2)] = lenavl - lenreq - 4;
        if iprev == 0 {
            // 210 NO PREVIOUS BLOCK, NEWLY CREATED BLOCK BECOMES THE FIRST
            if next == 0 {
                // 230 NEW BLOCK IS THE ONLY FREE BLOCK
                *idbfre = newind;
                mem[word(newind)] = 0;
                mem[word(newind + 1)] = 0;
                return index;
            }
            *idbfre = newind;
            mem[word(newind)] = 0;
            mem[word(newind + 1)] = next;
            mem[word(next)] = newind;
            return index;
        }
        if next == 0 {
            // 220 PREVIOUS BLOCK EXISTS BUT THE NEWLY CREATED BLOCK IS LAST
            mem[word(iprev + 1)] = newind;
            mem[word(newind)] = iprev;
            mem[word(newind + 1)] = 0;
            return index;
        }
        // CONNECT TO PREVIOUS AND NEXT FREE BLOCK
        mem[word(newind)] = iprev;
        mem[word(newind + 1)] = next;
        mem[word(iprev + 1)] = newind;
        mem[word(next)] = newind;
        return index;
    }

    // COME HERE WHEN REQUESTED BLOCK SAME SIZE AS FREE BLOCK
    let next = mem[word(next + 1)];
    let iprev = mem[word(index)];
    if iprev == 0 {
        // 110 NO PREVIOUS BLOCK, SET IDBFRE TO POINT TO NEW FIRST FREE BLOCK
        if next == 0 {
            // 130 NO MORE FREE BLOCKS EXIST, SET IDBFRE TO ZERO
            *idbfre = 0;
            return index;
        }
        *idbfre = next;
        mem[word(next)] = 0;
        return index;
    }
    if next == 0 {
        // 120 PREVIOUS BLOCK EXITS BUT BLOCK ALLOCATED WAS LAST IN CHAIN
        mem[word(iprev + 1)] = 0;
        return index;
    }
    // CONNECT THE PREVIOUS FREE BLOCK WITH THE NEXT FREE BLOCK
    mem[word(iprev + 1)] = next;
    mem[word(next)] = iprev;
    index
}

/// Port of `mds/dbmrel.f` — release every in-memory block allocated to
/// `ifilex` back to the free chain and clear `FCB(9..11,IFILEX)`.
///
/// Private helper of [`dbmmgr`] for the same reason as [`dbmalb`].
fn dbmrel(
    mem: &mut [i32],
    idbfre: &mut i32,
    fcb: &mut [i32],
    ifilex: i32,
    io: &mut dyn DbmIo,
) {
    // IF ( FCB( 9, IFILEX ) .EQ. 0 .OR. FCB( 10, IFILEX ) .EQ. 0 ) GO TO 701
    if fcb[fcb_word(9, ifilex)] == 0 || fcb[fcb_word(10, ifilex)] == 0 {
        // 701 ERROR IN ATTEMPT TO FREE BLOCKS TO FREE CHAIN
        io.iwr(
            "\n\n\n ERROR IN ATTEMPT TO FREE BLOCKS TO FREE CHAIN\n \
             CONTENTS OF THE DIRECTORY ARE AS FOLLOWS\n",
        );
        io.dbmdmp();
        io.mesage(-61, 0, 0);
    } else if *idbfre == 0 {
        // FREE CHAIN IS EMPTY, THIS CHAIN BECOMES FREE CHAIN
        *idbfre = fcb[fcb_word(9, ifilex)];
    } else if fcb[fcb_word(9, ifilex)] == fcb[fcb_word(10, ifilex)] {
        // 20 FILE HAD ONLY ONLY ONE BLOCK ALLOCATED TO IT
        let isave = *idbfre;
        *idbfre = fcb[fcb_word(9, ifilex)];
        mem[word(isave)] = *idbfre;
        mem[word(*idbfre + 1)] = isave;
    } else {
        // 10 SET FIRST OF BLOCKS TO BE FREED AT FIRST OF FREE CHAIN AND
        //    THEN CONNECT LAST OF BLOCKS TO BE FREED WITH FIRST OF EXISTING
        //    FREE CHAIN
        let isave = *idbfre;
        *idbfre = fcb[fcb_word(9, ifilex)];
        mem[word(isave)] = fcb[fcb_word(10, ifilex)];
        let index = fcb[fcb_word(10, ifilex)];
        mem[word(index + 1)] = isave;
    }

    // 777 CONTINUE
    fcb[fcb_word(9, ifilex)] = 0;
    fcb[fcb_word(10, ifilex)] = 0;
    fcb[fcb_word(11, ifilex)] = 0;
}
/// `SUBROUTINE DBMMGR ( OPCODE )` — the in-memory data base manager.
///
/// `fcb` is the column-major `FCB(17,MAXFCB)` from `DSIOF.COM`, `mem` is the
/// `/ZZZZZZ/` open-core array, `isysbf` is `ISYSBF` from `/SYSTEM/`, and `io`
/// carries the five routines that leave the in-memory data base.
///
/// An `opcode` outside 1..9 is not reachable from the oracle's computed `GO TO`
/// and simply returns, which is what the port does too.
// The locals below mirror the oracle's own locals, several of which are
// assigned on one label and read on another; the initialisers are therefore
// dead on some paths, exactly as in the Fortran.
#[allow(unused_assignments)]
pub fn dbmmgr(
    opcode: i32,
    st: &mut DbmState,
    fcb: &mut [i32],
    mem: &mut [i32],
    isysbf: i32,
    io: &mut dyn DbmIo,
) {
    let ifilex = st.ifilex;

    // DATA LENBUF / 0 /
    // IF ( LENBUF .NE. 0 ) GO TO 10
    if st.lenbuf == 0 {
        // SET UP BLOCK ALLOCATIONS FOR DOUBLE WORD BOUNDARIES
        st.ibasbf = locfx_mem(1);
        st.lenbuf = isysbf - 3 + 8;
        st.lenalc = st.lenbuf;
        st.nbuff3 = isysbf - 4;
        let itest = st.lenbuf % 2;
        if itest != 0 {
            st.lenbuf += 1;
        }
    }

    // 10 IF ( IDBDIR .NE. 0 ) GO TO 30
    if st.idbdir == 0 {
        // OPCODES OF 8 AND 9 HAVE NO PURPOSE WHEN THERE IS NO USE OF THE
        // IN-MEMORY DATA BASE
        if opcode == 8 || opcode == 9 {
            return;
        }
        // 20 CALL DBMIO DIRECTLY, NO IN-MEMORY DATA BASE
        io.dbmio(opcode, st);
        return;
    }

    // 30 IF ( NAME .GT. 100 .AND. NAME .LT. 400 ) GO TO 50
    // CHECK FOR CASECC, XYCD, AND PCDB (SETUP IN FIAT FOR PREFACE)
    let in_memory_name = (st.name > 100 && st.name < 400)
        || st.name == CASE
        || st.name == XYCD
        || st.name == PCDB
        || st.name == XPDT
        || st.name == POOL;
    if !in_memory_name {
        // OPCODES OF 8 AND 9 HAVE NO PURPOSE WHEN THERE IS NO USE OF THE
        // IN-MEMORY DATA BASE
        if opcode == 8 || opcode == 9 {
            return;
        }
        // CALL DBMIO DIRECTLY BECAUSE THIS IS AN EXECUTIVE FILE
        if fcb[fcb_word(9, ifilex)] != 0 {
            dbmrel(mem, &mut st.idbfre, fcb, ifilex, io);
        }
        // 20
        io.dbmio(opcode, st);
        return;
    }

    // 50 GO TO ( 100,200,300,400,500,600,700,800,900),OPCODE
    let mut pc: i32 = match opcode {
        1 => 100,
        2 => 200,
        3 => 300,
        4 => 400,
        5 => 500,
        6 => 600,
        7 => 700,
        8 => 800,
        9 => 900,
        _ => 7777,
    };

    // Locals that the oracle relies on surviving from one label to the next
    // (for example NEXBLK set at 505 and used at 510, or at 570 and 600).
    let mut nexblk: i32 = 0;
    let mut iblk1: i32 = 0;
    let mut iblk2: i32 = 0;
    let mut iblk3: i32 = 0;
    let mut indblk: i32 = 0;
    let mut isave: i32 = 0;
    let mut isaveb: i32 = 0;
    let mut iprblk: i32 = 0;
    let mut ioff: i32 = 0;
    let mut nblk: i32 = 0;
    let mut icndex: i32 = 0;
    let mut icblk: i32 = 0;
    let mut idiff: i32 = 0;

    loop {
        match pc {
            // ****************
            // OPEN CODE ******
            // ****************
            100 => {
                fcb[fcb_word(1, ifilex)] = st.iocode;
                fcb[fcb_word(12, ifilex)] = fcb[fcb_word(2, ifilex)];
                if fcb[fcb_word(9, ifilex)] != 0 {
                    pc = 130;
                } else if fcb[fcb_word(5, ifilex)] != 0 {
                    // CHECK TO SEE IF FILE IS SELF CONTAINED ON DISK
                    pc = 120;
                } else {
                    pc = 105;
                }
            }
            105 => {
                if st.iocode != 0 && st.iocode != 2 {
                    pc = 108;
                } else {
                    // DBMMGR ERROR, ATTEMPT TO OPEN FOR READ OR WRITE APPEND
                    io.iwr(&format!(
                        "\n\n\n DBMMGR ERROR, ATTEMPT TO OPEN FOR READ OR WRITE APPEND:\n \
                         UNIT-{:4}  NAME={}{} WHICH DOES NOT EXIST.\n",
                        ifilex,
                        a4(fcb[fcb_word(13, ifilex)]),
                        a4(fcb[fcb_word(14, ifilex)])
                    ));
                    io.dsmsg(777);
                    io.mesage(-61, 0, 0);
                    pc = 108;
                }
            }
            108 => {
                // NEW FILE NAME FOR IFILEX, RELEASE ANY PREVIOUSLY ALLOCATED
                // BLOCKS
                if fcb[fcb_word(9, ifilex)] != 0 {
                    dbmrel(mem, &mut st.idbfre, fcb, ifilex, io);
                }
                // CREATE FILE ENTRY IN FCB
                for i in 3..=11 {
                    if i == 7 {
                        continue;
                    }
                    fcb[fcb_word(i, ifilex)] = 0;
                }
                fcb[fcb_word(4, ifilex)] = 1;
                st.nblock = 1;
                pc = 115;
            }
            115 => {
                // ALLOCATE FIRST BLOCK
                let nexblk = dbmalb(mem, &mut st.idbfre, st.lenbuf);
                if nexblk <= 0 {
                    // NO MORE SPACE WITHIN IN-MEMORY DATA BASE, USE I/O
                    pc = 120;
                } else {
                    fcb[fcb_word(9, ifilex)] = nexblk;
                    fcb[fcb_word(10, ifilex)] = nexblk;
                    fcb[fcb_word(11, ifilex)] = nexblk;
                    // INITIALIZE PREVIOUS, NEXT, LENGTH AND BLOCK NUMBER FOR
                    // ALLOCATED BLK
                    mem[word(nexblk)] = 0;
                    mem[word(nexblk + 1)] = 0;
                    mem[word(nexblk + 2)] = st.lenbuf;
                    mem[word(nexblk + 3)] = 1;
                    fcb[fcb_word(2, ifilex)] =
                        locfx_mem(nexblk + 4) - st.ibasbf + 1;
                    dbmmov(mem, st.indbas, nexblk + 4, 4);
                    pc = 7000;
                }
            }
            120 => {
                io.dbmio(opcode, st);
                pc = 7777;
            }
            130 => {
                // FILE EXISTS IN IN-MEMORY DATA BASE
                pc = match st.iocode {
                    0 => 150,
                    1 => 160,
                    2 => 170,
                    3 => 180,
                    _ => 190,
                };
            }
            150 => {
                // FILE IS OPENED FOR READ WITH REWIND
                let nexblk = fcb[fcb_word(9, ifilex)];
                if nexblk > 0 {
                    pc = 155;
                } else {
                    // DBMMGR ERROR, ATTEMPT TO READ FILE WITH NO BLOCKS
                    io.iwr(&format!(
                        "\n\n\n DBMMGR ERROR, ATTEMPT TO READ FILE WITH NO BLOCKS\n \
                         UNIT={:4}\n",
                        ifilex
                    ));
                    io.dsmsg(777);
                    io.mesage(-61, 0, 0);
                    pc = 155;
                }
            }
            155 => {
                let nexblk = fcb[fcb_word(9, ifilex)];
                fcb[fcb_word(11, ifilex)] = nexblk;
                fcb[fcb_word(4, ifilex)] = 1;
                st.nblock = 1;
                fcb[fcb_word(2, ifilex)] = locfx_mem(nexblk + 4) - st.ibasbf + 1;
                dbmmov(mem, st.indbas, nexblk + 4, 3);
                pc = 7000;
            }
            160 => {
                // FILE IS OPENED FOR WRITE WITH REWIND
                pc = 105;
            }
            170 => {
                // FILE IS OPENED FOR READ WITHOUT REWIND
                let nexblk = fcb[fcb_word(10, ifilex)];
                let lastib = mem[word(nexblk + 3)];
                st.nblock = fcb[fcb_word(4, ifilex)];
                if fcb[fcb_word(4, ifilex)] > lastib {
                    pc = 120;
                } else if fcb[fcb_word(4, ifilex)] == 1 {
                    pc = 150;
                } else {
                    let nexblk = fcb[fcb_word(11, ifilex)];
                    let iblk1 = fcb[fcb_word(4, ifilex)];
                    let iblk2 = mem[word(nexblk + 3)];
                    let iblk3 = mem[word(nexblk + 7)];
                    fcb[fcb_word(2, ifilex)] =
                        locfx_mem(nexblk + 4) - st.ibasbf + 1;
                    // CHECK THAT CURRENT BLOCK NUMBER MATCHES BLOCK NO. IN
                    // IN-MEM BLK
                    if iblk1 == iblk2 && iblk1 == iblk3 {
                        pc = 7000;
                    } else {
                        pc = 190;
                    }
                }
            }
            180 => {
                // FILE IS OPENED FOR WRITE WITHOUT REWIND
                let nexblk = fcb[fcb_word(10, ifilex)];
                let lastib = mem[word(nexblk + 3)];
                if fcb[fcb_word(4, ifilex)] > lastib {
                    pc = 120;
                } else {
                    let nexblk = fcb[fcb_word(11, ifilex)];
                    // IGNORE ANY PREVIOUSLY WRITTEN BLOCKS FOR THIS FILE
                    fcb[fcb_word(5, ifilex)] = 0;
                    fcb[fcb_word(6, ifilex)] = 0;
                    let iblk1 = fcb[fcb_word(4, ifilex)];
                    let iblk2 = mem[word(nexblk + 3)];
                    let iblk3 = mem[word(nexblk + 7)];
                    fcb[fcb_word(2, ifilex)] =
                        locfx_mem(nexblk + 4) - st.ibasbf + 1;
                    // CHECK THAT CURRENT BLOCK NUMBER MATCHES BLOCK NO. IN
                    // IN-MEM BLK
                    if iblk1 == iblk2 && iblk1 == iblk3 {
                        pc = 7000;
                    } else {
                        pc = 190;
                    }
                }
            }
            190 => {
                let nexblk = fcb[fcb_word(11, ifilex)];
                let iblk1 = fcb[fcb_word(4, ifilex)];
                let iblk2 = mem[word(nexblk + 3)];
                let iblk3 = mem[word(nexblk + 7)];
                // BLOCK NUMBERS INCONSISTANT ON OPEN IN DBMMGR
                io.iwr(&format!(
                    "\n\n\n BLOCK NUMBERS INCONSISTANT ON OPEN IN DBMMGR\n \
                     UNIT ={:4}\n \
                     BLOCK NUMBER EXPECTED (IN FCB)  ={:8}\n \
                     BLOCK NUMBER IN IN-MEMORY BLOCK ={:8}\n \
                     BLOCK NUMBER IN BUFFER          ={:8}\n",
                    ifilex, iblk1, iblk2, iblk3
                ));
                io.dbmfdp();
                io.dsmsg(777);
                io.mesage(-61, 0, 0);
                // FALLS THROUGH INTO THE CLOSE CODE
                pc = 200;
            }
            // ****************
            // CLOSE CODE *****
            // ****************
            200 => {
                // CHECK TO SEE IF FILE HAS IN-MEMORY BLOCKS
                if fcb[fcb_word(9, ifilex)] != 0 {
                    pc = 225;
                } else {
                    // 210
                    io.dbmio(opcode, st);
                    pc = 7000;
                }
            }
            225 => {
                // IF FILE IS OPENED FOR READ THAN GO COMPUTE STATISTICS
                if fcb[fcb_word(1, ifilex)] == 0 || fcb[fcb_word(1, ifilex)] == 2 {
                    pc = 240;
                } else if fcb[fcb_word(15, ifilex)] != 0 {
                    pc = 240;
                } else {
                    // FILE OPENED FOR WRITE AND FILE NOT SPILLED TO DISK, THEN
                    // RELEASE LAST ALLOCATED BLOCK, BECAUSE IT WAS NOT USED
                    let mut nexblk = fcb[fcb_word(11, ifilex)];
                    // 228 RESET LAST BLOCK POINTER, GET PREVIOUS BLOCK
                    // ALLOCATED. CHECK IF LAST BLOCK NOT USED, THERE COULD
                    // HAVE BEEN A BACKSPACE BACK TO A PREVIOUS USED BLOCK.
                    loop {
                        let iblock = mem[word(nexblk + 3)];
                        if iblock > st.nblock {
                            break;
                        }
                        nexblk = mem[word(nexblk + 1)];
                        if nexblk == 0 {
                            break;
                        }
                    }
                    if nexblk == 0 {
                        pc = 240;
                    } else {
                        // 230
                        let indblk = mem[word(nexblk)];
                        fcb[fcb_word(10, ifilex)] = indblk;
                        fcb[fcb_word(11, ifilex)] = indblk;
                        fcb[fcb_word(4, ifilex)] = mem[word(indblk + 3)];
                        fcb[fcb_word(2, ifilex)] =
                            locfx_mem(indblk + 4) - st.ibasbf + 1;
                        dbmrlb(mem, &mut st.idbfre, nexblk);
                        pc = 240;
                    }
                }
            }
            240 => {
                if st.iocode == 1 {
                    // CLOSE FILE WITH REWIND
                    fcb[fcb_word(11, ifilex)] = fcb[fcb_word(9, ifilex)];
                    fcb[fcb_word(4, ifilex)] = 1;
                }
                // 245
                if fcb[fcb_word(5, ifilex)] != 0 {
                    io.dbmio(opcode, st);
                }
                if fcb[fcb_word(5, ifilex)] <= fcb[fcb_word(6, ifilex)] {
                    pc = 7000;
                } else {
                    // SPECIAL CASE, LAST BLOCK ALLOCATED WAS FOR DISK BUT NEVER
                    // USED, RESET INDBAS BACK TO LAST IN-MEMORY BLOCK
                    let nexblk = fcb[fcb_word(10, ifilex)];
                    fcb[fcb_word(2, ifilex)] =
                        locfx_mem(nexblk + 4) - st.ibasbf + 1;
                    fcb[fcb_word(5, ifilex)] = 0;
                    fcb[fcb_word(6, ifilex)] = 0;
                    fcb[fcb_word(11, ifilex)] = fcb[fcb_word(10, ifilex)];
                    pc = 7000;
                }
            }
            // ****************
            // REWIND OPCODE **
            // ****************
            300 => {
                // IF FILE IS ON EXTERNAL FILE CALL DBMIO DIRECTLY
                if fcb[fcb_word(9, ifilex)] != 0 {
                    pc = 320;
                } else {
                    io.dbmio(opcode, st);
                    pc = 7777;
                }
            }
            320 => {
                let nexblk = fcb[fcb_word(9, ifilex)];
                fcb[fcb_word(11, ifilex)] = nexblk;
                fcb[fcb_word(4, ifilex)] = 1;
                // REPLACE BUFFER ADDRESS IN FCB
                fcb[fcb_word(2, ifilex)] = locfx_mem(nexblk + 4) - st.ibasbf + 1;
                dbmmov(mem, st.indbas, nexblk + 4, 3);
                st.iocode = 0;
                if fcb[fcb_word(5, ifilex)] != 0 {
                    io.dbmio(2, st);
                }
                pc = 7000;
            }
            // ****************
            // WRITE CODE *****
            // ****************
            400 => {
                // CHECK TO SEE IF THIS BLOCK IS ON EXTERNAL FILE
                if fcb[fcb_word(15, ifilex)] != 0 {
                    pc = 450;
                } else {
                    // CHECK THAT BLOCK NUMBER MATCHES
                    nexblk = fcb[fcb_word(11, ifilex)];
                    iblk1 = fcb[fcb_word(4, ifilex)];
                    iblk2 = mem[word(nexblk + 3)];
                    iblk3 = mem[word(nexblk + 7)];
                    if iblk1 == iblk2 && iblk1 == iblk3 {
                        pc = 410;
                    } else {
                        io.iwr(&format!(
                            "\n\n\n BLOCK NUMBERS INCONSISTANT ON WRITE IN DBMMGR\n \
                             UNIT = {:4}\n \
                             BLOCK NUMBER EXPECTED (IN FCB)  ={:8}\n \
                             BLOCK NUMBER IN IN-MEMORY BLOCK ={:8}\n \
                             BLOCK NUMBER IN BUFFER          ={:8}\n",
                            ifilex, iblk1, iblk2, iblk3
                        ));
                        io.dbmfdp();
                        io.dsmsg(777);
                        io.mesage(-61, 0, 0);
                        pc = 410;
                    }
                }
            }
            410 => {
                fcb[fcb_word(4, ifilex)] = fcb[fcb_word(4, ifilex)] + 1;
                nexblk = mem[word(st.indbas - 3)];
                if nexblk == 0 {
                    pc = 420;
                } else {
                    // USE EXISTING BLOCK ALREADY ALLOCATED FROM PREVIOUS OPEN
                    // FOR WRITE
                    fcb[fcb_word(11, ifilex)] = nexblk;
                    fcb[fcb_word(2, ifilex)] =
                        locfx_mem(nexblk + 4) - st.ibasbf + 1;
                    dbmmov(mem, st.indbas, nexblk + 4, 4);
                    pc = 7000;
                }
            }
            420 => {
                nexblk = dbmalb(mem, &mut st.idbfre, st.lenbuf);
                if nexblk <= 0 {
                    // NO MORE SPACE IN IN-MEMORY DATA BASE, WRITE DATA TO FILE
                    pc = 440;
                } else {
                    // ANOTHER BLOCK SUCCESSFULLY ALLOCATED, CONNECT TO CHAIN
                    indblk = fcb[fcb_word(11, ifilex)];
                    mem[word(indblk + 1)] = nexblk;
                    mem[word(nexblk)] = indblk;
                    mem[word(nexblk + 1)] = 0;
                    mem[word(nexblk + 2)] = st.lenbuf;
                    mem[word(nexblk + 3)] = fcb[fcb_word(4, ifilex)];
                    fcb[fcb_word(10, ifilex)] = nexblk;
                    fcb[fcb_word(11, ifilex)] = nexblk;
                    fcb[fcb_word(2, ifilex)] =
                        locfx_mem(nexblk + 4) - st.ibasbf + 1;
                    dbmmov(mem, st.indbas, nexblk + 4, 4);
                    pc = 7000;
                }
            }
            440 => {
                // CALL DBMIO TO OPEN EXTERNAL FILE WITH REWIND
                isave = st.iocode;
                isaveb = st.nblock;
                st.iocode = 1;
                st.nblock = fcb[fcb_word(4, ifilex)];
                iprblk = st.indbas;
                // RESET BUFFER ADDRESS TO BUFFER IN USER'S OPEN CORE
                fcb[fcb_word(2, ifilex)] = fcb[fcb_word(12, ifilex)];
                st.indbas = fcb[fcb_word(2, ifilex)];
                io.dbmio(1, st);
                st.iocode = isave;
                st.nblock = isaveb;
                dbmmov(mem, iprblk, st.indbas, 4);
                pc = 7000;
            }
            450 => {
                io.dbmio(opcode, st);
                pc = 7777;
            }
            // ****************
            // READ CODE ******
            // ****************
            500 => {
                if fcb[fcb_word(5, ifilex)] == 0 {
                    pc = 505;
                } else if fcb[fcb_word(4, ifilex)] >= fcb[fcb_word(5, ifilex)] - 1 {
                    pc = 540;
                } else {
                    pc = 505;
                }
            }
            505 => {
                fcb[fcb_word(4, ifilex)] = fcb[fcb_word(4, ifilex)] + 1;
                nexblk = mem[word(st.indbas - 3)];
                if nexblk > 0 {
                    pc = 510;
                } else {
                    io.iwr(&format!(
                        "\n\n\n ERROR IN DBMMGR DURING READ\n \
                         EXPECTED ANOTHER IN-MEMORY BLOCK FOR BLOCK={:8} UNIT={:3}\n",
                        fcb[fcb_word(4, ifilex)],
                        ifilex
                    ));
                    io.dbmfdp();
                    io.dsmsg(777);
                    io.mesage(-61, 0, 0);
                    pc = 510;
                }
            }
            510 => {
                fcb[fcb_word(2, ifilex)] = locfx_mem(nexblk + 4) - st.ibasbf + 1;
                fcb[fcb_word(11, ifilex)] = nexblk;
                dbmmov(mem, st.indbas, nexblk + 4, 3);
                iblk1 = fcb[fcb_word(4, ifilex)];
                iblk2 = mem[word(nexblk + 3)];
                iblk3 = mem[word(nexblk + 7)];
                if iblk1 == iblk2 && iblk1 == iblk3 {
                    pc = 7000;
                } else {
                    io.iwr(&format!(
                        "\n\n\n BLOCK NUMBERS INCONSISTANT ON READ IN DBMMGR\n \
                         UNIT ={:4}\n \
                         BLOCK NUMBER  (IN FCB)          ={:8}\n \
                         BLOCK NUMBER IN IN-MEMORY BLOCK ={:8}\n \
                         BLOCK NUMBER IN BUFFER          ={:8}\n",
                        ifilex, iblk1, iblk2, iblk3
                    ));
                    io.dbmfdp();
                    io.dsmsg(777);
                    io.mesage(-61, 0, 0);
                    // BLOCK IS NOT IN MEMORY, CALL DBMIO
                    pc = 540;
                }
            }
            540 => {
                if fcb[fcb_word(15, ifilex)] != 0 {
                    pc = 550;
                } else {
                    isave = st.iocode;
                    isaveb = st.nblock;
                    st.iocode = 0;
                    st.nblock = fcb[fcb_word(4, ifilex)] + 1;
                    iprblk = st.indbas;
                    st.indbas = fcb[fcb_word(12, ifilex)];
                    fcb[fcb_word(2, ifilex)] = st.indbas;
                    io.dbmio(1, st);
                    st.iocode = isave;
                    st.nblock = isaveb;
                    dbmmov(mem, iprblk, st.indbas, 3);
                    pc = 7777;
                }
            }
            550 => {
                if fcb[fcb_word(4, ifilex)] > fcb[fcb_word(6, ifilex)] {
                    pc = 570;
                } else {
                    st.indbas = fcb[fcb_word(12, ifilex)];
                    fcb[fcb_word(2, ifilex)] = st.indbas;
                    io.dbmio(opcode, st);
                    pc = 7777;
                }
            }
            570 => {
                io.iwr(&format!(
                    "\n\n\n DBMMGR ERROR, ATTEMPT TO READ BEYOND EOF\n UNIT={:5}\n",
                    ifilex
                ));
                io.dbmfdp();
                io.dsmsg(777);
                io.mesage(-61, 0, 0);
                // FALLS THROUGH INTO THE POSITION CODE
                pc = 600;
            }
            // ****************
            // POSITION CODE **
            // ****************
            600 => {
                if fcb[fcb_word(5, ifilex)] == 0 {
                    pc = 605;
                } else if st.nblock >= fcb[fcb_word(5, ifilex)] {
                    pc = 690;
                } else {
                    pc = 605;
                }
            }
            605 => {
                // BLOCK IS IN THE IN-MEMORY DATA BASE, WALK CHAIN TO CORRECT
                // BLOCK
                ioff = 1;
                nblk = st.nblock - 1;
                nexblk = fcb[fcb_word(9, ifilex)];
                if st.nblock == 1 {
                    pc = 670;
                } else {
                    icndex = fcb[fcb_word(11, ifilex)];
                    if icndex == 0 {
                        pc = 610;
                    } else {
                        nexblk = icndex;
                        icblk = mem[word(icndex + 3)];
                        if icblk == st.nblock {
                            pc = 670;
                        } else {
                            idiff = st.nblock - icblk;
                            nblk = idiff.abs();
                            if idiff < 0 {
                                ioff = 0;
                            }
                            pc = 610;
                        }
                    }
                }
            }
            610 => {
                for _ in 1..=nblk {
                    nexblk = mem[word(nexblk + ioff)];
                }
                pc = 670;
            }
            670 => {
                // SET DIRECTORY ENTRIES FOR THE POSITIONED BLOCK
                fcb[fcb_word(11, ifilex)] = nexblk;
                fcb[fcb_word(4, ifilex)] = st.nblock;
                fcb[fcb_word(2, ifilex)] = locfx_mem(nexblk + 4) - st.ibasbf + 1;
                dbmmov(mem, st.indbas, nexblk + 4, 3);
                pc = 7000;
            }
            690 => {
                if fcb[fcb_word(15, ifilex)] != 0 {
                    pc = 695;
                } else {
                    isave = st.iocode;
                    st.iocode = 0;
                    iprblk = st.indbas;
                    st.indbas = fcb[fcb_word(12, ifilex)];
                    fcb[fcb_word(2, ifilex)] = st.indbas;
                    fcb[fcb_word(4, ifilex)] = st.nblock;
                    io.dbmio(1, st);
                    st.iocode = isave;
                    dbmmov(mem, iprblk, st.indbas, 3);
                    pc = 7777;
                }
            }
            695 => {
                fcb[fcb_word(4, ifilex)] = st.nblock;
                st.indbas = fcb[fcb_word(12, ifilex)];
                fcb[fcb_word(2, ifilex)] = st.indbas;
                io.dbmio(opcode, st);
                pc = 7777;
            }
            // ****************
            // DELETE CODE ****
            // ****************
            700 => {
                if fcb[fcb_word(9, ifilex)] != 0 {
                    dbmrel(mem, &mut st.idbfre, fcb, ifilex, io);
                }
                // 710
                io.dbmio(7, st);
                for k in 1..=15 {
                    if k == 7 {
                        continue;
                    }
                    fcb[fcb_word(k, ifilex)] = 0;
                }
                pc = 7777;
            }
            // ****************
            // WRTBLK CODE ****
            // ****************
            800 => {
                // SPECIAL ENTRY FOR SUBSTRUCTURING, MOVE DATA FROM OPENCORE
                // BUFFER, CALLED BY WRTBLK OF GINO
                if fcb[fcb_word(15, ifilex)] != 0 {
                    // ORIGINAL BUFFER IS BEING USED BY GINO, JUST RETURN
                    pc = 7777;
                } else {
                    let ind1 = fcb[fcb_word(2, ifilex)] + 2;
                    let ind2 = fcb[fcb_word(12, ifilex)] + 2;
                    for i in 1..=st.nbuff3 {
                        mem[word(ind1 + i)] = mem[word(ind2 + i)];
                    }
                    pc = 7000;
                }
            }
            // ****************
            // RDBLK CODE *****
            // ****************
            900 => {
                // SPECIAL ENTRY FOR SUBSTRUCTURING, MOVE DATA TO ORIGINAL
                // BUFFER IF THE IN-MEMORY DATA BASE IS BEING USED, CALLED BY
                // RDBLK
                if fcb[fcb_word(15, ifilex)] != 0 {
                    // ORIGINAL BUFFER IS BEING USED, JUST RETURN
                    pc = 7777;
                } else {
                    let ind1 = fcb[fcb_word(2, ifilex)] + 2;
                    let ind2 = fcb[fcb_word(12, ifilex)] + 2;
                    for i in 1..=st.nbuff3 {
                        mem[word(ind2 + i)] = mem[word(ind1 + i)];
                    }
                    pc = 7000;
                }
            }
            7000 => {
                // SET INDBAS TO POINT TO CURRENT BUFFER
                st.indbas = fcb[fcb_word(2, ifilex)];
                pc = 7777;
            }
            7777 => return,
            _ => unreachable!("label {pc}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{dbmmgr, fcb_word, DbmIo, DbmState, FCB_ROWS, MAXFCB};

    /// Records every call `DBMMGR` makes to the outside world, in the exact
    /// fixed format the Fortran stubs in `parity/drivers/dbmmgr.f` print.
    #[derive(Default)]
    struct Recorder {
        out: String,
    }

    impl DbmIo for Recorder {
        fn dbmio(&mut self, opcode: i32, st: &DbmState) {
            self.out.push_str(&format!(
                "DBMIO OPCODE={:2} IOCODE={:4} NBLOCK={:4} IFILEX={:4} NAME={:4} INDBAS={:4}\n",
                opcode, st.iocode, st.nblock, st.ifilex, st.name, st.indbas
            ));
        }
        fn dbmfdp(&mut self) {
            self.out.push_str("DBMFDP\n");
        }
        fn dbmdmp(&mut self) {
            self.out.push_str("DBMDMP\n");
        }
        fn dsmsg(&mut self, iflag: i32) {
            self.out.push_str(&format!("DSMSG IFLAG={:6}\n", iflag));
        }
        fn mesage(&mut self, no: i32, parm: i32, name: i32) {
            self.out.push_str(&format!(
                "MESAGE NO={:6} PARM={:6} NAME={:6}\n",
                no, parm, name
            ));
        }
        fn iwr(&mut self, text: &str) {
            self.out.push_str(text);
        }
    }

    /// `CALL SEED` from the driver: zero `FCB` and `MEM`, then install the
    /// fixed `/DBM/` state and the 190-word free block at `MEM(1)`.
    ///
    /// `LENBUF` and `NBUFF3` are *not* reset: they are `DBMMGR`'s own saved
    /// locals, which the oracle computes once on the first call.
    fn seed(st: &mut DbmState) -> (Vec<i32>, Vec<i32>) {
        let fcb = vec![0i32; FCB_ROWS * MAXFCB];
        let mut mem = vec![0i32; 200];

        st.idbbas = 0;
        st.idbfre = 1;
        st.idbdir = 0;
        st.indbas = 150;
        st.indclr = 0;
        st.indcbp = 0;
        st.nblock = 0;
        st.lenalc = 0;
        st.iocode = 0;
        st.ifilex = 1;
        st.name = 0;
        st.maxalc = 0;
        st.maxblk = 0;
        st.maxdsk = 0;
        st.idblen = 0;
        st.idbadr = 0;
        st.ibasbf = 0;
        st.inddir = 0;
        st.numopn = 0;
        st.numcls = 0;
        st.numwri = 0;
        st.numrea = 0;
        st.lenopc = 0;

        // ONE FREE BLOCK COVERING MEM(1..190): PREV=0, NEXT=0, LEN=190
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 190;
        // THE USER BUFFER LIVES AT MEM(150..): PREV, NEXT, LEN, BLOCK NUMBER
        mem[149] = 0;
        mem[150] = 0;
        mem[151] = 18;
        mem[152] = 1;
        // MEM(147) IS MEM(INDBAS-3), THE "NEXT" WORD OF THE CURRENT BLOCK.
        // IT IS ZERO HERE, SO THE FIRST WRITE ALLOCATES A NEW BLOCK.
        mem[146] = 0;

        (fcb, mem)
    }

    /// `CALL DUMP ( K, OPCODE )` from the driver.
    fn dump(out: &mut String, k: i32, opcode: i32, st: &DbmState, fcb: &[i32], mem: &[i32]) {
        out.push_str(&format!("CASE {:2} OPCODE={:2}\n", k, opcode));
        out.push_str(&format!(
            "DBM IDBDIR={:4} IDBFRE={:4} INDBAS={:4} NBLOCK={:4} LENALC={:4} \
             IOCODE={:4} IFILEX={:4} NAME={:4}\n",
            st.idbdir, st.idbfre, st.indbas, st.nblock, st.lenalc, st.iocode, st.ifilex, st.name
        ));
        for i in 1..=15 {
            out.push_str(&format!("FCB {:3}{:12}\n", i, fcb[fcb_word(i, st.ifilex)]));
        }
        for i in 1..=80 {
            out.push_str(&format!("MEM {:3}{:12}\n", i, mem[i - 1]));
        }
        for i in 145..=165 {
            out.push_str(&format!("MEM {:3}{:12}\n", i, mem[i - 1]));
        }
    }

    /// Replay `parity/drivers/dbmmgr.f` case for case and return the text the
    /// Fortran driver prints.
    fn driver_output() -> String {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let isysbf = 12;

        // PHASE 1: NO IN-MEMORY DATA BASE (IDBDIR = 0)
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 0;
        let mut opcode = 1;
        st.iocode = 1;
        st.ifilex = 1;
        st.name = 101;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 1, opcode, &st, &fcb, &mem);

        // OPCODES 8 AND 9 ARE IGNORED WHEN THERE IS NO IN-MEMORY DATA BASE
        opcode = 8;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 2, opcode, &st, &fcb, &mem);

        // PHASE 2: IN-MEMORY DATA BASE, NEW FILE OPENED FOR WRITE
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 1;
        st.ifilex = 1;
        st.name = 101;
        opcode = 1;
        st.iocode = 1;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 3, opcode, &st, &fcb, &mem);

        // WRITE BLOCK 1 -> ALLOCATES THE SECOND IN-MEMORY BLOCK
        opcode = 4;
        mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, st.ifilex)];
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 4, opcode, &st, &fcb, &mem);

        // WRITE BLOCK 2 -> ALLOCATES THE THIRD IN-MEMORY BLOCK
        opcode = 4;
        mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, st.ifilex)];
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 5, opcode, &st, &fcb, &mem);

        // POSITION BACK TO BLOCK 1 (WALKS THE CHAIN BACKWARDS)
        opcode = 6;
        st.nblock = 1;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 6, opcode, &st, &fcb, &mem);

        // POSITION FORWARD TO BLOCK 3 (WALKS THE CHAIN FORWARDS)
        opcode = 6;
        st.nblock = 3;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 7, opcode, &st, &fcb, &mem);

        // POSITION TO BLOCK 1 AGAIN, THEN READ BLOCK 2
        opcode = 6;
        st.nblock = 1;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        opcode = 5;
        mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, st.ifilex)] + 1;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 8, opcode, &st, &fcb, &mem);

        // CLOSE THE FILE WITH REWIND: THE LAST ALLOCATED BLOCK IS UNUSED AND
        // IS RELEASED BACK TO THE FREE CHAIN
        opcode = 2;
        st.iocode = 1;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 9, opcode, &st, &fcb, &mem);

        // REWIND THE FILE
        opcode = 3;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 10, opcode, &st, &fcb, &mem);

        // DELETE THE FILE
        opcode = 7;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 11, opcode, &st, &fcb, &mem);

        // PHASE 3: SUBSTRUCTURING ENTRY POINTS (WRTBLK / RDBLK)
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 1;
        st.ifilex = 1;
        st.name = 101;
        fcb[fcb_word(2, 1)] = 5;
        fcb[fcb_word(12, 1)] = 150;
        fcb[fcb_word(15, 1)] = 0;
        for i in 1..=8 {
            mem[(152 + i - 1 - 1) as usize] = 7000 + i;
        }
        // WRTBLK COPIES NBUFF3 = 8 WORDS FROM THE ORIGINAL BUFFER TO THE
        // IN-MEMORY BLOCK BUFFER
        opcode = 8;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 12, opcode, &st, &fcb, &mem);

        // CLOBBER THE ORIGINAL BUFFER SO RDBLK HAS SOMETHING TO RESTORE
        for i in 1..=8 {
            mem[(152 + i - 1) as usize] = -1;
        }
        // RDBLK COPIES THEM BACK
        opcode = 9;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 13, opcode, &st, &fcb, &mem);

        // WRTBLK IS A NO-OP WHEN GINO OWNS THE ORIGINAL BUFFER
        fcb[fcb_word(15, 1)] = 1;
        opcode = 8;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 14, opcode, &st, &fcb, &mem);

        // PHASE 4: EXECUTIVE FILE (NAME OUTSIDE 101..399) GOES TO DBMIO
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 1;
        st.ifilex = 1;
        st.name = 500;
        opcode = 1;
        st.iocode = 1;
        fcb[fcb_word(9, 1)] = 1;
        fcb[fcb_word(10, 1)] = 1;
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 18;
        mem[3] = 1;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 15, opcode, &st, &fcb, &mem);

        // PHASE 5: OPEN FOR READ OF A FILE THAT DOES NOT EXIST
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 1;
        st.ifilex = 1;
        st.name = 101;
        opcode = 1;
        st.iocode = 0;
        fcb[fcb_word(13, 1)] = 0x4443_4241; // 4HABCD
        fcb[fcb_word(14, 1)] = 0x4847_4645; // 4HEFGH
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 16, opcode, &st, &fcb, &mem);

        // PHASE 6: WRITE WITH A BLOCK NUMBER THAT DOES NOT MATCH THE BLOCK
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 1;
        st.ifilex = 1;
        st.name = 101;
        opcode = 4;
        st.iocode = 1;
        fcb[fcb_word(1, 1)] = 1;
        fcb[fcb_word(4, 1)] = 5;
        fcb[fcb_word(9, 1)] = 1;
        fcb[fcb_word(10, 1)] = 1;
        fcb[fcb_word(11, 1)] = 1;
        fcb[fcb_word(2, 1)] = 5;
        mem[0] = 0;
        mem[1] = 0;
        mem[2] = 18;
        mem[3] = 1;
        mem[7] = 1;
        st.idbfre = 100;
        mem[99] = 0;
        mem[100] = 0;
        mem[101] = 190;
        dbmmgr(opcode, &mut st, &mut fcb, &mut mem, isysbf, &mut rec);
        dump(&mut rec.out, 17, opcode, &st, &fcb, &mem);

        rec.out
    }

    #[test]
    fn dbmmgr_parity() {
        let golden = include_str!("../../../../parity/golden/dbmmgr.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "DBMMGR output diverges from Fortran golden");
    }

    /// Open a fresh in-memory file for write, exactly as the driver does.
    fn open_for_write(st: &mut DbmState, fcb: &mut [i32], mem: &mut [i32], rec: &mut Recorder) {
        st.idbdir = 1;
        st.ifilex = 1;
        st.name = 101;
        st.iocode = 1;
        dbmmgr(1, st, fcb, mem, 12, rec);
    }

    #[test]
    fn open_allocates_the_first_block_from_the_free_chain() {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let (mut fcb, mut mem) = seed(&mut st);
        open_for_write(&mut st, &mut fcb, &mut mem, &mut rec);

        // The 190-word free block at 1 is split: 18 words go to the file and
        // the 168-word remainder becomes the new free head at 23.
        assert_eq!(st.idbfre, 23);
        assert_eq!(mem[2], 18, "allocated block length");
        assert_eq!(mem[3], 1, "allocated block number");
        assert_eq!(mem[24], 168, "remainder free length");

        // The file's directory points at the single allocated block.
        assert_eq!(fcb[fcb_word(9, 1)], 1);
        assert_eq!(fcb[fcb_word(10, 1)], 1);
        assert_eq!(fcb[fcb_word(11, 1)], 1);
        assert_eq!(fcb[fcb_word(4, 1)], 1);
        // FCB(2) is the 1-based offset of the block's data area.
        assert_eq!(fcb[fcb_word(2, 1)], 5);
        assert_eq!(st.indbas, 5);
        assert_eq!(st.nblock, 1);
        // No external I/O was needed.
        assert_eq!(rec.out, "");
    }

    #[test]
    fn writes_extend_the_block_chain() {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let (mut fcb, mut mem) = seed(&mut st);
        open_for_write(&mut st, &mut fcb, &mut mem, &mut rec);

        for _ in 0..2 {
            mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, 1)];
            dbmmgr(4, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        }

        // Chain 1 -> 23 -> 45, each block 18 words.
        assert_eq!(mem[23], 45, "block 23 next");
        assert_eq!(mem[44], 23, "block 45 prev");
        assert_eq!(mem[45], 0, "block 45 next");
        assert_eq!(mem[46], 18, "block 45 length");
        assert_eq!(mem[47], 3, "block 45 number");
        assert_eq!(fcb[fcb_word(10, 1)], 45);
        assert_eq!(fcb[fcb_word(11, 1)], 45);
        assert_eq!(fcb[fcb_word(4, 1)], 3);
        assert_eq!(st.idbfre, 67);
        assert_eq!(st.indbas, 49);
    }

    #[test]
    fn close_with_rewind_releases_the_unused_tail() {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let (mut fcb, mut mem) = seed(&mut st);
        open_for_write(&mut st, &mut fcb, &mut mem, &mut rec);

        for _ in 0..2 {
            mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, 1)];
            dbmmgr(4, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        }
        // Position back to block 1 and read block 2, as the driver does.
        st.nblock = 1;
        dbmmgr(6, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, 1)] + 1;
        dbmmgr(5, &mut st, &mut fcb, &mut mem, 12, &mut rec);

        st.iocode = 1;
        dbmmgr(2, &mut st, &mut fcb, &mut mem, 12, &mut rec);

        // Block 23 was never written, so it goes back to the free chain and
        // the file is left with block 1 only.
        assert_eq!(st.idbfre, 23);
        assert_eq!(mem[23], 45, "released block links the old free head");
        assert_eq!(mem[44], 23, "old free head points back at the release");
        assert_eq!(fcb[fcb_word(10, 1)], 1);
        assert_eq!(fcb[fcb_word(11, 1)], 1);
        assert_eq!(fcb[fcb_word(4, 1)], 1);
        assert_eq!(st.indbas, 5);
    }

    #[test]
    fn delete_returns_every_block_and_clears_the_fcb() {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let (mut fcb, mut mem) = seed(&mut st);
        open_for_write(&mut st, &mut fcb, &mut mem, &mut rec);

        for _ in 0..2 {
            mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, 1)];
            dbmmgr(4, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        }
        st.nblock = 1;
        dbmmgr(6, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        mem[(st.indbas + 3 - 1) as usize] = fcb[fcb_word(4, 1)] + 1;
        dbmmgr(5, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        st.iocode = 1;
        dbmmgr(2, &mut st, &mut fcb, &mut mem, 12, &mut rec);

        dbmmgr(7, &mut st, &mut fcb, &mut mem, 12, &mut rec);

        // The whole file chain is back on the free chain: 1 -> 23 -> 45 -> 67.
        assert_eq!(st.idbfre, 1);
        assert_eq!(mem[1], 23);
        assert_eq!(mem[23], 45);
        assert_eq!(mem[45], 67);
        assert_eq!(mem[67], 0);
        // Every FCB word except the reserved column 7 is cleared.
        for i in 1..=15 {
            if i == 7 {
                continue;
            }
            assert_eq!(fcb[fcb_word(i, 1)], 0, "FCB({i},1) not cleared");
        }
        // DELETE always reaches DBMIO.
        assert!(rec.out.contains("DBMIO OPCODE= 7"));
    }

    #[test]
    fn opcodes_8_and_9_are_ignored_without_an_in_memory_data_base() {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 0;
        st.name = 101;
        st.iocode = 1;

        dbmmgr(8, &mut st, &mut fcb, &mut mem, 12, &mut rec);
        dbmmgr(9, &mut st, &mut fcb, &mut mem, 12, &mut rec);

        // Neither opcode reaches DBMIO nor touches the free chain.
        assert_eq!(rec.out, "");
        assert_eq!(st.idbfre, 1);
        assert_eq!(mem[2], 190);
    }

    #[test]
    fn executive_files_bypass_the_in_memory_data_base() {
        let mut st = DbmState::new();
        let mut rec = Recorder::default();
        let (mut fcb, mut mem) = seed(&mut st);
        st.idbdir = 1;
        st.name = 500;
        st.iocode = 1;
        fcb[fcb_word(9, 1)] = 1;
        fcb[fcb_word(10, 1)] = 1;

        dbmmgr(1, &mut st, &mut fcb, &mut mem, 12, &mut rec);

        // The file's blocks are released and the request goes to DBMIO.
        assert_eq!(st.idbfre, 1);
        assert_eq!(fcb[fcb_word(9, 1)], 0);
        assert_eq!(fcb[fcb_word(10, 1)], 0);
        assert_eq!(fcb[fcb_word(11, 1)], 0);
        assert!(rec.out.starts_with("DBMIO OPCODE= 1"));
    }
}
