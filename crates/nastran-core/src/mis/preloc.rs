//! Port of `mis/preloc.f` — open a file and position it to a data record.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE PRELOC (*,BUF,FILE)
//!       EXTERNAL        ANDF
//!       INTEGER         BUF(2),FILE  ,NAM(2),TRL(7),NM1(2),FLAG  ,ANDF  ,
//!      1                TWO   ,RET   ,BFF(1),ID(2) ,FLG
//!       COMMON /TWO   / TWO(32)
//!       DATA    NAM   ,        NM1          /
//!      1        4HPREL, 4HOC  ,4HLOCA,4HTE  /
//!       TRL(1) = FILE
//!       CALL RDTRL (TRL)
//!       IF (TRL(1) .LT. 0) GO TO 10
//!       IF (TRL(2)+TRL(3)+TRL(4)+TRL(5)+TRL(6)+TRL(7) .EQ. 0) GO TO 10
//!       CALL OPEN (*10,FILE,BUF(2),0)
//!       CALL FWDREC (*2,FILE)
//!       BUF(1) = FILE
//!       ICHECK = 123456789
//!       RETURN
//!    10 RETURN 1
//!     2 CALL MESAGE (-2,FILE,NAM)
//!     3 CALL MESAGE (-3,TRL,NM1)
//!       ENTRY LOCATE (*,BFF,ID,FLG)
//!       TRL(1) = BFF(1)
//!       CALL RDTRL (TRL)
//!       IF (TRL(1) .LT. 0) RETURN 1
//!       K = (ID(2)-1)/16
//!       L =  ID(2)- 16*K
//!       IF (ANDF(TRL(K+2),TWO(L+16)) .EQ. 0) RETURN 1
//!       LAST = 0
//!       ASSIGN 20 TO RET
//!    20 CALL READ (*50,*20,TRL(1),TRL(2),3,0,FLAG)
//!       IF (TRL(2) .NE. ID(1)) GO TO 22
//!       FLG = TRL(4)
//!       RETURN
//!    22 ASSIGN 30 TO RET
//!    25 CALL FWDREC (*2,TRL(1))
//!    30 CALL READ (*50,*3,TRL(1),TRL(5),3,0,FLAG)
//!       IF (TRL(5) .NE. ID(1)) GO TO 32
//!       FLG = TRL(7)
//!       RETURN
//!    32 IF (TRL(5) .NE. TRL(2)) GO TO 25
//!    35 CALL SSWTCH (40,J)
//!       CALL MESAGE (30,72,ID)
//!       CALL FWDREC (*2,TRL(1))
//!       RETURN 1
//!    50 CALL REWIND (TRL(1))
//!       IF (LAST .NE. 0) GO TO 35
//!       LAST = 1
//!       CALL FWDREC (*2,TRL(1))
//!       GO TO RET, (20,30)
//!       END
//! ```
//!
//! `PRELOC` and its `ENTRY LOCATE` share one set of local variables, so the
//! port keeps them in [`PrelocState`]: `TRL`, `FLAG`, `LAST`, `RET` and
//! `ICHECK` all survive from one call to the next, exactly as the Fortran
//! storage does.
//!
//! `RDTRL`, `OPEN`, `FWDREC`, `READ`, `REWIND`, `SSWTCH` and `MESAGE` are
//! separate modules and are not part of this ticket, so they are modelled as
//! the [`PrelocCalls`] trait. `ANDF` is a plain bitwise AND and is inlined.
//!
//! Two details of the oracle are preserved deliberately:
//!
//! * `GO TO RET, (20,30)` is a computed `GO TO` on an assigned label, so the
//!   rewind path resumes at whichever `READ` was interrupted. [`Ret`] names
//!   the two targets and the port dispatches on it.
//! * `MESAGE` with a negative code is fatal and never returns. The port
//!   states that with the diverging [`PrelocCalls::mesage_fatal`], so the
//!   fall-through from label 2 into label 3 and then into the `ENTRY` body
//!   is unreachable, as it is in the oracle.

use crate::mis::mesage::a4;

/// The `DATA NAM / 4HPREL, 4HOC   /` name `PRELOC` reports to `MESAGE`.
pub const NAM: [i32; 2] = [a4("PREL"), a4("OC  ")];

/// The `DATA NM1 / 4HLOCA, 4HTE   /` name `LOCATE` reports to `MESAGE`.
pub const NM1: [i32; 2] = [a4("LOCA"), a4("TE  ")];

/// The `ICHECK = 123456789` sentinel `PRELOC` leaves behind.
pub const ICHECK_MAGIC: i32 = 123_456_789;

/// `COMMON /TWO/ TWO(32)` — `TWO(I)` is `2**(I-1)`.
///
/// The table is only ever read at `TWO(L+16)` with `1 <= L <= 16`, so the
/// port computes the entry instead of carrying the shared block. `TWO(32)`
/// is `2**31`, which wraps to `i32::MIN` in two's complement, exactly as the
/// Fortran integer does.
#[inline]
pub fn two(i: i32) -> i32 {
    1i32 << (i - 1)
}

/// `ANDF (I,J)` — the bitwise AND `LOCATE` uses to test a trailer bit.
#[inline]
pub fn andf(i: i32, j: i32) -> i32 {
    i & j
}

/// The two targets of `GO TO RET, (20,30)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ret {
    /// `ASSIGN 20 TO RET` — resume at the first `READ`.
    L20,
    /// `ASSIGN 30 TO RET` — resume at the second `READ`.
    L30,
}

/// The local storage `PRELOC` and `LOCATE` share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrelocState {
    /// `INTEGER TRL(7)` — the trailer image.
    pub trl: [i32; 7],
    /// `FLAG` — the `M` output of `READ`.
    pub flag: i32,
    /// `LAST` — set once the file has been rewound and repositioned.
    pub last: i32,
    /// `RET` — the assigned label the rewind path resumes at.
    pub ret: Ret,
    /// `ICHECK` — `123456789` once `PRELOC` has opened the file.
    pub icheck: i32,
}

impl Default for PrelocState {
    fn default() -> Self {
        Self {
            trl: [0; 7],
            flag: 0,
            last: 0,
            ret: Ret::L20,
            icheck: 0,
        }
    }
}

/// Which return `READ` took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadReturn {
    /// Normal return: the record was read.
    Normal,
    /// Alternate return 1: end of file.
    Alt1,
    /// Alternate return 2: end of record.
    Alt2,
}

/// The routines `PRELOC` and `LOCATE` call.
pub trait PrelocCalls {
    /// `CALL RDTRL (TRL)` — fill the seven-word trailer image.
    fn rdtrl(&mut self, trl: &mut [i32; 7]);

    /// `CALL OPEN (*10,FILE,BUF(2),0)` — returns `true` for alternate
    /// return 1.
    fn open(&mut self, file: i32, buff: &mut [i32], op: i32) -> bool;

    /// `CALL FWDREC (*2,FILE)` — returns `true` for alternate return 1.
    fn fwdrec(&mut self, file: i32) -> bool;

    /// `CALL READ (*50,*20,FILE,IDATA,N,IEORFL,M)`.
    fn read(&mut self, file: i32, idata: &mut [i32], n: i32, ieorfl: i32, m: &mut i32)
        -> ReadReturn;

    /// `CALL REWIND (FILE)`.
    fn rewind(&mut self, file: i32);

    /// `CALL SSWTCH (40,J)` — returns `J`.
    fn sswtch(&mut self, nbit: i32) -> i32;

    /// `CALL MESAGE (30,72,ID)` — queue a non-fatal message.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);

    /// `CALL MESAGE (-2,FILE,NAM)` / `CALL MESAGE (-3,TRL,NM1)`.
    ///
    /// Diverges: the real `MESAGE` aborts the job for a negative code.
    fn mesage_fatal(&mut self, no: i32, parm: i32, name: [i32; 2]) -> !;
}

/// Port of `SUBROUTINE PRELOC`.
///
/// ```text
/// TRL(1) = FILE
/// CALL RDTRL (TRL)
/// IF (TRL(1) .LT. 0) GO TO 10
/// IF (TRL(2)+TRL(3)+TRL(4)+TRL(5)+TRL(6)+TRL(7) .EQ. 0) GO TO 10
/// CALL OPEN (*10,FILE,BUF(2),0)
/// CALL FWDREC (*2,FILE)
/// BUF(1) = FILE
/// ICHECK = 123456789
/// RETURN
/// 10 RETURN 1
/// ```
///
/// Returns `true` for the alternate return (label 10). The trailer is read
/// before anything else, so a purged file (`TRL(1) .LT. 0`) and a trailer
/// whose six count words are all zero both leave the file untouched.
///
/// The sum is accumulated left to right with wrapping integer addition, the
/// order and the wrap-around the Fortran has.
#[inline]
pub fn preloc<S: PrelocCalls>(
    st: &mut PrelocState,
    buf: &mut [i32],
    file: i32,
    calls: &mut S,
) -> bool {
    st.trl[0] = file;
    calls.rdtrl(&mut st.trl);
    if st.trl[0] < 0 {
        return true;
    }
    let mut sum = st.trl[1];
    for k in 2..7 {
        sum = sum.wrapping_add(st.trl[k]);
    }
    if sum == 0 {
        return true;
    }
    if calls.open(file, &mut buf[1..], 0) {
        return true;
    }
    if calls.fwdrec(file) {
        // Label 2: the fatal file error. MESAGE never returns.
        calls.mesage_fatal(-2, file, NAM);
    }
    buf[0] = file;
    st.icheck = ICHECK_MAGIC;
    false
}

/// The statement labels `LOCATE` jumps between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum L {
    /// `20 CALL READ (*50,*20,TRL(1),TRL(2),3,0,FLAG)`
    L20,
    /// `22 ASSIGN 30 TO RET`
    L22,
    /// `25 CALL FWDREC (*2,TRL(1))`
    L25,
    /// `30 CALL READ (*50,*3,TRL(1),TRL(5),3,0,FLAG)`
    L30,
    /// `32 IF (TRL(5) .NE. TRL(2)) GO TO 25`
    L32,
    /// `35 CALL SSWTCH (40,J)` — the "record not found" tail.
    L35,
    /// `50 CALL REWIND (TRL(1))` — the end-of-file tail.
    L50,
}

/// Port of `ENTRY LOCATE`.
///
/// ```text
/// TRL(1) = BFF(1)
/// CALL RDTRL (TRL)
/// IF (TRL(1) .LT. 0) RETURN 1
/// K = (ID(2)-1)/16
/// L =  ID(2)- 16*K
/// IF (ANDF(TRL(K+2),TWO(L+16)) .EQ. 0) RETURN 1
/// LAST = 0
/// ASSIGN 20 TO RET
/// 20 CALL READ (*50,*20,TRL(1),TRL(2),3,0,FLAG)
/// IF (TRL(2) .NE. ID(1)) GO TO 22
/// FLG = TRL(4)
/// RETURN
/// 22 ASSIGN 30 TO RET
/// 25 CALL FWDREC (*2,TRL(1))
/// 30 CALL READ (*50,*3,TRL(1),TRL(5),3,0,FLAG)
/// IF (TRL(5) .NE. ID(1)) GO TO 32
/// FLG = TRL(7)
/// RETURN
/// 32 IF (TRL(5) .NE. TRL(2)) GO TO 25
/// 35 CALL SSWTCH (40,J)
/// CALL MESAGE (30,72,ID)
/// CALL FWDREC (*2,TRL(1))
/// RETURN 1
/// 50 CALL REWIND (TRL(1))
/// IF (LAST .NE. 0) GO TO 35
/// LAST = 1
/// CALL FWDREC (*2,TRL(1))
/// GO TO RET, (20,30)
/// ```
///
/// `ID(2)` selects the trailer word and the bit: `K = (ID(2)-1)/16` is the
/// zero-based word offset and `L = ID(2)-16*K` the one-based bit number, so
/// the test is `TRL(K+2)` against `TWO(L+16)`. Both divisions truncate
/// toward zero, as the Fortran does.
///
/// Returns `true` for the alternate return. `FLG` is written only on the two
/// matching returns; every other exit leaves it alone.
#[inline]
pub fn locate<S: PrelocCalls>(
    st: &mut PrelocState,
    bff: &[i32],
    id: &[i32; 2],
    flg: &mut i32,
    calls: &mut S,
) -> bool {
    st.trl[0] = bff[0];
    calls.rdtrl(&mut st.trl);
    if st.trl[0] < 0 {
        return true;
    }
    let k = (id[1] - 1) / 16;
    let l = id[1] - 16 * k;
    if andf(st.trl[(k + 1) as usize], two(l + 16)) == 0 {
        return true;
    }
    st.last = 0;
    st.ret = Ret::L20;
    let mut pc = L::L20;
    loop {
        match pc {
            L::L20 => {
                let file = st.trl[0];
                match calls.read(file, &mut st.trl[1..4], 3, 0, &mut st.flag) {
                    ReadReturn::Normal => {}
                    ReadReturn::Alt1 => {
                        pc = L::L50;
                        continue;
                    }
                    // Alternate return 2 re-executes the same READ.
                    ReadReturn::Alt2 => {
                        pc = L::L20;
                        continue;
                    }
                }
                if st.trl[1] != id[0] {
                    pc = L::L22;
                    continue;
                }
                *flg = st.trl[3];
                return false;
            }
            L::L22 => {
                st.ret = Ret::L30;
                pc = L::L25;
            }
            L::L25 => {
                let file = st.trl[0];
                if calls.fwdrec(file) {
                    calls.mesage_fatal(-2, file, NAM);
                }
                pc = L::L30;
            }
            L::L30 => {
                let file = st.trl[0];
                match calls.read(file, &mut st.trl[4..7], 3, 0, &mut st.flag) {
                    ReadReturn::Normal => {}
                    ReadReturn::Alt1 => {
                        pc = L::L50;
                        continue;
                    }
                    // Label 3: the fatal end-of-record error.
                    ReadReturn::Alt2 => calls.mesage_fatal(-3, st.trl[0], NM1),
                }
                if st.trl[4] != id[0] {
                    pc = L::L32;
                    continue;
                }
                *flg = st.trl[6];
                return false;
            }
            L::L32 => {
                if st.trl[4] != st.trl[1] {
                    pc = L::L25;
                    continue;
                }
                pc = L::L35;
            }
            L::L35 => {
                // `J` is written by SSWTCH and never read.
                let _j = calls.sswtch(40);
                calls.mesage(30, 72, *id);
                let file = st.trl[0];
                if calls.fwdrec(file) {
                    calls.mesage_fatal(-2, file, NAM);
                }
                return true;
            }
            L::L50 => {
                let file = st.trl[0];
                calls.rewind(file);
                if st.last != 0 {
                    pc = L::L35;
                    continue;
                }
                st.last = 1;
                if calls.fwdrec(file) {
                    calls.mesage_fatal(-2, file, NAM);
                }
                pc = match st.ret {
                    Ret::L20 => L::L20,
                    Ret::L30 => L::L30,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the seven callees, matching the stubs in
    /// `parity/drivers/preloc.f`. Every branch is selected by the per-case
    /// tables the driver seeds, so the Rust side can replay the same script.
    struct Rec {
        case: usize,
        nopen: i32,
        nfwd: i32,
        nrew: i32,
        nrdtrl: i32,
        nssw: i32,
        nread: i32,
        mesno: i32,
        mesparm: i32,
        mesnam: [i32; 2],
        nmes: i32,
        trltab: [[i32; 7]; 16],
        opentab: [i32; 16],
        fwdt: [i32; 16],
        sswt: [i32; 16],
        rcode: [[i32; 4]; 16],
        rdat: [[[i32; 3]; 4]; 16],
        fatal: Option<(i32, i32, [i32; 2])>,
    }

    impl Rec {
        fn new() -> Self {
            Self {
                case: 0,
                nopen: 0,
                nfwd: 0,
                nrew: 0,
                nrdtrl: 0,
                nssw: 0,
                nread: 0,
                mesno: 0,
                mesparm: 0,
                mesnam: [0; 2],
                nmes: 0,
                trltab: [[0; 7]; 16],
                opentab: [0; 16],
                fwdt: [0; 16],
                sswt: [0; 16],
                rcode: [[0; 4]; 16],
                rdat: [[[0; 3]; 4]; 16],
                fatal: None,
            }
        }

        fn reset(&mut self, case: usize) {
            self.case = case;
            self.nopen = 0;
            self.nfwd = 0;
            self.nrew = 0;
            self.nrdtrl = 0;
            self.nssw = 0;
            self.nread = 0;
            self.mesno = 0;
            self.mesparm = 0;
            self.mesnam = [0; 2];
            self.nmes = 0;
            self.fatal = None;
        }

        fn counts(&self) -> String {
            format!(
                "CNT{:3}{:3}{:3}{:3}{:3}{:3} MSG{:4} {:6}",
                self.nopen, self.nfwd, self.nrew, self.nrdtrl, self.nssw, self.nread,
                self.mesno, self.mesparm
            )
        }
    }

    impl PrelocCalls for Rec {
        fn rdtrl(&mut self, trl: &mut [i32; 7]) {
            self.nrdtrl += 1;
            *trl = self.trltab[self.case];
        }

        fn open(&mut self, _file: i32, _buff: &mut [i32], _op: i32) -> bool {
            self.nopen += 1;
            self.opentab[self.case] == 1
        }

        fn fwdrec(&mut self, _file: i32) -> bool {
            self.nfwd += 1;
            self.fwdt[self.case] == 1
        }

        fn read(
            &mut self,
            _file: i32,
            idata: &mut [i32],
            n: i32,
            _ieorfl: i32,
            m: &mut i32,
        ) -> ReadReturn {
            self.nread += 1;
            let i = (self.nread - 1) as usize;
            match self.rcode[self.case][i] {
                1 => return ReadReturn::Alt1,
                2 => return ReadReturn::Alt2,
                _ => {}
            }
            for k in 0..n as usize {
                idata[k] = self.rdat[self.case][i][k];
            }
            *m = n;
            ReadReturn::Normal
        }

        fn rewind(&mut self, _file: i32) {
            self.nrew += 1;
        }

        fn sswtch(&mut self, _nbit: i32) -> i32 {
            self.nssw += 1;
            self.sswt[self.case]
        }

        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) {
            self.nmes += 1;
            self.mesno = no;
            self.mesparm = parm;
            self.mesnam = name;
        }

        fn mesage_fatal(&mut self, no: i32, parm: i32, name: [i32; 2]) -> ! {
            self.fatal = Some((no, parm, name));
            panic!("fatal MESAGE");
        }
    }

    /// Run `f`, returning `true` if it diverged. The panic hook is muted so
    /// the expected fatal `MESAGE` does not print a backtrace.
    fn catch_fatal<F: FnOnce()>(f: F) -> bool {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        std::panic::set_hook(prev);
        r.is_err()
    }

    /// The per-case tables `parity/drivers/preloc.f` seeds, in the same order.
    fn seeded() -> Rec {
        let mut r = Rec::new();
        // PRELOC case 1: purged file.
        r.trltab[1][0] = -5;
        // PRELOC case 2: empty trailer.
        r.trltab[2][0] = 7;
        // PRELOC case 3: normal.
        r.trltab[3][0] = 7;
        r.trltab[3][1] = 1;
        // PRELOC case 4: OPEN alternate return.
        r.trltab[4][0] = 7;
        r.trltab[4][1] = 1;
        r.opentab[4] = 1;
        // PRELOC case 5: FWDREC alternate return (fatal).
        r.trltab[5][0] = 7;
        r.trltab[5][1] = 1;
        r.fwdt[5] = 1;
        // LOCATE case 6: purged file.
        r.trltab[6][0] = -3;
        // LOCATE case 7: trailer bit clear.
        r.trltab[7][0] = 7;
        // LOCATE case 8: first READ matches.
        r.trltab[8][0] = 7;
        r.trltab[8][1] = 65536;
        r.trltab[8][3] = 4242;
        r.rdat[8][0] = [900, 901, 902];
        // LOCATE case 9: second READ matches.
        r.trltab[9][0] = 7;
        r.trltab[9][1] = 65536;
        r.trltab[9][6] = 4343;
        r.rdat[9][0] = [800, 0, 0];
        r.rdat[9][1] = [900, 901, 903];
        // LOCATE case 10: skip one record, third READ matches.
        r.trltab[10][0] = 7;
        r.trltab[10][1] = 65536;
        r.trltab[10][6] = 4444;
        r.rdat[10][0] = [800, 0, 0];
        r.rdat[10][1] = [801, 0, 0];
        r.rdat[10][2] = [900, 901, 904];
        // LOCATE case 11: EOF on the first READ.
        r.trltab[11][0] = 7;
        r.trltab[11][1] = 65536;
        r.trltab[11][3] = 4545;
        r.rcode[11][0] = 1;
        r.rdat[11][1] = [900, 901, 905];
        // LOCATE case 12: EOF on the second READ.
        r.trltab[12][0] = 7;
        r.trltab[12][1] = 65536;
        r.trltab[12][6] = 4646;
        r.rdat[12][0] = [800, 0, 0];
        r.rcode[12][1] = 1;
        r.rdat[12][2] = [900, 901, 906];
        // LOCATE case 13: no match, TRL(5) = TRL(2).
        r.trltab[13][0] = 7;
        r.trltab[13][1] = 65536;
        r.rdat[13][0] = [800, 0, 0];
        r.rdat[13][1] = [800, 0, 0];
        r.sswt[13] = 1;
        // LOCATE case 14: ID(2) = 17 selects TRL(K+2) with K = 1.
        r.trltab[14][0] = 7;
        r.trltab[14][2] = 65536;
        r.rdat[14][0] = [900, 901, 907];
        r
    }

    /// Replays `parity/drivers/preloc.f` and returns the text it prints.
    fn driver_output() -> String {
        let mut rec = seeded();
        let mut out = String::new();

        // PRELOC cases 1..4 (case 5 is fatal, so it runs last).
        for case in 1..=4usize {
            rec.reset(case);
            let mut st = PrelocState::default();
            let mut buf = [-1i32; 2];
            let file = 500 + case as i32;
            let alt = preloc(&mut st, &mut buf, file, &mut rec);
            out.push_str(&format!(
                "CASE{:3} {:4} RET{:2} FLG{:6} BUF{:6}{:6} ID{:6} {}\n",
                case,
                "PRLC",
                alt as i32,
                0,
                buf[0],
                buf[1],
                file,
                rec.counts()
            ));
        }

        // LOCATE cases 6..14.
        for case in 6..=14usize {
            rec.reset(case);
            let mut st = PrelocState::default();
            let buf = [600 + case as i32, -1];
            let id = [900, if case == 14 { 17 } else { 1 }];
            let mut flg = -1;
            let alt = locate(&mut st, &buf, &id, &mut flg, &mut rec);
            out.push_str(&format!(
                "CASE{:3} {:4} RET{:2} FLG{:6} BUF{:6}{:6} ID{:6} {}\n",
                case,
                "LCTE",
                alt as i32,
                flg,
                buf[0],
                buf[1],
                id[0],
                rec.counts()
            ));
        }

        // PRELOC case 5: the fatal FWDREC error ends the run.
        rec.reset(5);
        let mut st = PrelocState::default();
        let mut buf = [-1i32; 2];
        let caught = catch_fatal(|| {
            preloc(&mut st, &mut buf, 505, &mut rec);
        });
        assert!(caught, "PRELOC must not return after a fatal MESAGE");
        let (no, parm, name) = rec.fatal.expect("MESAGE must have been called");
        out.push_str(&format!(
            "MESAGE {:4} {:6} {}{}\n",
            no,
            parm,
            crate::mis::pexit::a4(name[0]),
            crate::mis::pexit::a4(name[1])
        ));
        out
    }

    #[test]
    fn preloc_parity() {
        let golden = include_str!("../../../../parity/golden/preloc.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "PRELOC output diverges from Fortran golden");
    }

    #[test]
    fn preloc_purged_file_returns_alternate() {
        let mut rec = seeded();
        rec.reset(1);
        let mut st = PrelocState::default();
        let mut buf = [-1i32; 2];
        assert!(preloc(&mut st, &mut buf, 501, &mut rec));
        assert_eq!(rec.nrdtrl, 1, "the trailer is read before anything else");
        assert_eq!(rec.nopen, 0, "a purged file is never opened");
        assert_eq!(buf, [-1, -1], "BUF is left alone");
        assert_eq!(st.icheck, 0);
    }

    #[test]
    fn preloc_empty_trailer_returns_alternate() {
        let mut rec = seeded();
        rec.reset(2);
        let mut st = PrelocState::default();
        let mut buf = [-1i32; 2];
        assert!(preloc(&mut st, &mut buf, 502, &mut rec));
        assert_eq!(rec.nopen, 0);
        assert_eq!(buf, [-1, -1]);
    }

    #[test]
    fn preloc_normal_sets_buf_and_icheck() {
        let mut rec = seeded();
        rec.reset(3);
        let mut st = PrelocState::default();
        let mut buf = [-1i32; 2];
        assert!(!preloc(&mut st, &mut buf, 503, &mut rec));
        assert_eq!(rec.nopen, 1);
        assert_eq!(rec.nfwd, 1, "PRELOC forwards past the header record");
        assert_eq!(buf, [503, -1], "BUF(1) = FILE, BUF(2) is OPEN's to touch");
        assert_eq!(st.icheck, ICHECK_MAGIC);
    }

    #[test]
    fn preloc_open_alternate_return_skips_the_forward() {
        let mut rec = seeded();
        rec.reset(4);
        let mut st = PrelocState::default();
        let mut buf = [-1i32; 2];
        assert!(preloc(&mut st, &mut buf, 504, &mut rec));
        assert_eq!(rec.nopen, 1);
        assert_eq!(rec.nfwd, 0, "FWDREC is not reached when OPEN fails");
        assert_eq!(buf, [-1, -1]);
        assert_eq!(st.icheck, 0);
    }

    #[test]
    fn preloc_fwdrec_alternate_return_is_fatal() {
        let mut rec = seeded();
        rec.reset(5);
        let mut st = PrelocState::default();
        let mut buf = [-1i32; 2];
        assert!(catch_fatal(|| {
            preloc(&mut st, &mut buf, 505, &mut rec);
        }));
        assert_eq!(rec.fatal, Some((-2, 505, NAM)));
        assert_eq!(buf, [-1, -1], "BUF(1) is set only after FWDREC succeeds");
    }

    #[test]
    fn locate_bit_test_uses_the_id2_offset() {
        // ID(2) = 1 selects TRL(2) bit 1; ID(2) = 17 selects TRL(3) bit 1.
        let mut rec = seeded();
        rec.reset(7);
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(locate(&mut st, &[607, -1], &[900, 1], &mut flg, &mut rec));
        assert_eq!(rec.nread, 0, "a clear trailer bit stops before any READ");

        rec.reset(14);
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(!locate(&mut st, &[614, -1], &[900, 17], &mut flg, &mut rec));
        assert_eq!(flg, 907, "FLG comes from TRL(4)");
    }

    #[test]
    fn locate_second_read_reports_trl7() {
        let mut rec = seeded();
        rec.reset(9);
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(!locate(&mut st, &[609, -1], &[900, 1], &mut flg, &mut rec));
        assert_eq!(rec.nfwd, 1);
        assert_eq!(rec.nread, 2);
        assert_eq!(flg, 903, "the second arm reports TRL(7), not TRL(4)");
    }

    #[test]
    fn locate_eof_rewinds_once_then_reports() {
        let mut rec = seeded();
        rec.reset(11);
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(!locate(&mut st, &[611, -1], &[900, 1], &mut flg, &mut rec));
        assert_eq!(rec.nrew, 1);
        assert_eq!(rec.nfwd, 1);
        assert_eq!(st.last, 1, "LAST latches so the rewind happens once");
        assert_eq!(flg, 905);
    }

    #[test]
    fn locate_second_eof_resumes_at_label_30() {
        let mut rec = seeded();
        rec.reset(12);
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(!locate(&mut st, &[612, -1], &[900, 1], &mut flg, &mut rec));
        assert_eq!(rec.nrew, 1);
        assert_eq!(rec.nfwd, 2);
        assert_eq!(flg, 906, "GO TO RET, (20,30) resumes at the second READ");
    }

    #[test]
    fn locate_missing_record_reports_thirty_seventy_two() {
        let mut rec = seeded();
        rec.reset(13);
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(locate(&mut st, &[613, -1], &[900, 1], &mut flg, &mut rec));
        assert_eq!(rec.nssw, 1);
        assert_eq!((rec.mesno, rec.mesparm), (30, 72));
        assert_eq!(rec.mesnam, [900, 1], "MESAGE is handed ID, not a name");
        assert_eq!(flg, -1, "the alternate return leaves FLG alone");
    }

    #[test]
    fn locate_second_read_eor_is_fatal() {
        let mut rec = seeded();
        rec.reset(12);
        rec.rcode[12][1] = 2;
        let mut st = PrelocState::default();
        let mut flg = -1;
        assert!(catch_fatal(|| {
            locate(&mut st, &[612, -1], &[900, 1], &mut flg, &mut rec);
        }));
        assert_eq!(rec.fatal, Some((-3, 7, NM1)));
    }

    #[test]
    fn two_table_matches_the_fortran_common_block() {
        assert_eq!(two(1), 1);
        assert_eq!(two(17), 65536);
        assert_eq!(two(32), i32::MIN, "2**31 wraps, as the Fortran integer does");
        assert_eq!(andf(65536, two(17)), 65536);
        assert_eq!(andf(0, two(17)), 0);
    }

    #[test]
    fn names_decode_to_the_fortran_hollerith() {
        use crate::mis::pexit::a4 as decode;
        assert_eq!(decode(NAM[0]), "PREL");
        assert_eq!(decode(NAM[1]), "OC  ");
        assert_eq!(decode(NM1[0]), "LOCA");
        assert_eq!(decode(NM1[1]), "TE  ");
    }
}
