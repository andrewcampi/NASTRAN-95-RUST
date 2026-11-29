//! Port of `mis/preloc.f` — open a GINO file and position it, and locate a
//! data record inside it.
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
//! Both entries carry an alternate return, so each returns an enum instead of
//! falling through. `TWO` is `COMMON /TWO/` and is passed in; `TWO(I)` is
//! `2**(32-I)` for `I = 2..32` and `2**31` for `I = 1`.
//!
//! The `ASSIGN ... TO RET` / `GO TO RET, (20,30)` pair is a two-state
//! computed `GO TO`. It is modelled by [`Ret`], which records which of the two
//! `READ` statements the rewind path must resume at.

use crate::mis::sswtch::andf;

/// `COMMON /TWO/ TWO(32)` — the bit masks, `TWO(I) = 2**(32-I)`.
pub type Two = [i32; 32];

/// The `ASSIGN n TO RET` state of `LOCATE`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ret {
    /// `ASSIGN 20 TO RET` — resume at the first `READ`.
    First,
    /// `ASSIGN 30 TO RET` — resume at the second `READ`.
    Second,
}

/// Alternate-return outcome of `PRELOC`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PrelocReturn {
    /// `RETURN` — the file is open and positioned at its first data record.
    Normal,
    /// `RETURN 1` — the file is purged, empty, or could not be opened.
    Alt1,
}

/// Alternate-return outcome of `LOCATE`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LocateReturn {
    /// `RETURN` — the record was found and `FLG` holds its flag word.
    Normal,
    /// `RETURN 1` — the record is not in the file.
    Alt1,
}

/// Alternate-return outcome of `FWDREC`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FwdrecReturn {
    /// `RETURN` — the record was skipped.
    Normal,
    /// `RETURN 2` — a fatal file error; the caller runs `MESAGE (-2,...)`.
    Alt2,
}

/// Alternate-return outcome of `READ`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReadReturn {
    /// `RETURN` — `n` words were read.
    Normal,
    /// `RETURN 1` — end of file.
    Eof,
    /// `RETURN 2` — a parity or other fatal read error.
    Alt2,
}

/// The GINO primitives `PRELOC` and `LOCATE` call.
pub trait PrelocCalls {
    /// `CALL RDTRL (TRL)` — fill `trl` from the FIAT.
    fn rdtrl(&mut self, trl: &mut [i32; 7]);

    /// `CALL OPEN (*alt, FILE, BUF, 0)` — `false` means the alternate return.
    fn open(&mut self, file: i32, buf: &mut [i32]) -> bool;

    /// `CALL FWDREC (*alt, FILE)`.
    fn fwdrec(&mut self, file: i32) -> FwdrecReturn;

    /// `CALL READ (*eof, *alt, FILE, BUF, N, 0, FLAG)`.
    fn read(&mut self, file: i32, buf: &mut [i32], n: i32) -> ReadReturn;

    /// `CALL REWIND (FILE)`.
    fn rewind(&mut self, file: i32);

    /// `CALL SSWTCH (NBIT, N)` — return the switch value.
    fn sswtch(&mut self, nbit: i32) -> i32;

    /// `CALL MESAGE (NO, PARM, NAME)`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// `4HPREL, 4HOC` — the name `PRELOC` reports with `MESAGE (-2,...)`.
pub const NAM: [i32; 2] = [0x4C45_5250, 0x2020_434F];
/// `4HLOCA, 4HTE` — the name `LOCATE` reports with `MESAGE (-3,...)`.
pub const NM1: [i32; 2] = [0x4143_4F4C, 0x2020_4554];

/// `SUBROUTINE PRELOC (*,BUF,FILE)`.
///
/// Opens `file` and skips its header record so the file is positioned at the
/// first data record. `buf` is the caller's 2-word buffer; `buf[0]` is set to
/// the file number on success.
pub fn preloc<C: PrelocCalls>(calls: &mut C, buf: &mut [i32], file: i32) -> PrelocReturn {
    let mut trl = [0i32; 7];
    trl[0] = file;
    calls.rdtrl(&mut trl);

    // A purged file has a negative file number; an empty one has an all-zero
    // trailer. Both give the alternate return without touching the file.
    if trl[0] < 0 {
        return PrelocReturn::Alt1;
    }
    if trl[1] + trl[2] + trl[3] + trl[4] + trl[5] + trl[6] == 0 {
        return PrelocReturn::Alt1;
    }

    if !calls.open(file, &mut buf[1..]) {
        return PrelocReturn::Alt1;
    }
    if calls.fwdrec(file) == FwdrecReturn::Alt2 {
        // FATAL FILE ERROR
        calls.mesage(-2, file, NAM);
        return PrelocReturn::Alt1;
    }
    buf[0] = file;
    PrelocReturn::Normal
}

/// The `LOCATE` program counter — one variant per Fortran statement label.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pc {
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
    /// `35 CALL SSWTCH (40,J)` — the "not in this file" report.
    L35,
    /// `50 CALL REWIND (TRL(1))` — end of file, reposition and retry.
    L50,
}

/// `ENTRY LOCATE (*,BFF,ID,FLG)`.
///
/// Positions `bff[0]` at the data record whose first id word is `id[0]`, and
/// stores that record's flag word in `flg`. The trailer bit test up front
/// rejects records the file's trailer says are not present, so a miss costs
/// no I/O.
pub fn locate<C: PrelocCalls>(
    calls: &mut C,
    two: &Two,
    bff: &[i32],
    id: [i32; 2],
    flg: &mut i32,
) -> LocateReturn {
    let mut trl = [0i32; 7];
    trl[0] = bff[0];
    calls.rdtrl(&mut trl);

    // A purged file has no records at all.
    if trl[0] < 0 {
        return LocateReturn::Alt1;
    }

    // ID(2) packs a word index K and a bit number L; the trailer word
    // TRL(K+2) carries the presence bit TWO(L+16).
    let k = (id[1] - 1) / 16;
    let l = id[1] - 16 * k;
    if andf(trl[(k + 1) as usize], two[(l + 15) as usize]) == 0 {
        return LocateReturn::Alt1;
    }

    let mut last = 0i32;
    let mut ret = Ret::First;
    let mut pc = Pc::L20;
    loop {
        match pc {
            Pc::L20 => match calls.read(trl[0], &mut trl[1..4], 3) {
                // END-OF-FILE: REPOSITION AND RETRY
                ReadReturn::Eof => pc = Pc::L50,
                // PARITY ERROR: RETRY THE SAME READ
                ReadReturn::Alt2 => pc = Pc::L20,
                ReadReturn::Normal => {
                    if trl[1] != id[0] {
                        pc = Pc::L22;
                    } else {
                        *flg = trl[3];
                        return LocateReturn::Normal;
                    }
                }
            },
            Pc::L22 => {
                ret = Ret::Second;
                pc = Pc::L25;
            }
            Pc::L25 => {
                if calls.fwdrec(trl[0]) == FwdrecReturn::Alt2 {
                    calls.mesage(-2, trl[0], NAM);
                    return LocateReturn::Alt1;
                }
                pc = Pc::L30;
            }
            Pc::L30 => match calls.read(trl[0], &mut trl[4..7], 3) {
                ReadReturn::Eof => pc = Pc::L50,
                ReadReturn::Alt2 => {
                    calls.mesage(-3, trl[0], NM1);
                    return LocateReturn::Alt1;
                }
                ReadReturn::Normal => {
                    if trl[4] != id[0] {
                        pc = Pc::L32;
                    } else {
                        *flg = trl[6];
                        return LocateReturn::Normal;
                    }
                }
            },
            Pc::L32 => {
                // A repeat of the first record means the file has wrapped.
                pc = if trl[4] != trl[1] { Pc::L25 } else { Pc::L35 };
            }
            Pc::L35 => {
                let _j = calls.sswtch(40);
                calls.mesage(30, 72, id);
                if calls.fwdrec(trl[0]) == FwdrecReturn::Alt2 {
                    calls.mesage(-2, trl[0], NAM);
                }
                return LocateReturn::Alt1;
            }
            Pc::L50 => {
                calls.rewind(trl[0]);
                if last != 0 {
                    // Second pass over the file: the record is not here.
                    pc = Pc::L35;
                } else {
                    last = 1;
                    if calls.fwdrec(trl[0]) == FwdrecReturn::Alt2 {
                        calls.mesage(-2, trl[0], NAM);
                        return LocateReturn::Alt1;
                    }
                    // `GO TO RET, (20,30)`
                    pc = match ret {
                        Ret::First => Pc::L20,
                        Ret::Second => Pc::L30,
                    };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in the stubbed FIAT: a 7-word trailer plus its data records.
    struct File {
        trailer: [i32; 7],
        /// `records[0]` is the header; the data records follow.
        records: Vec<[i32; 3]>,
    }

    /// The stubbed GINO layer, mirroring `parity/drivers/preloc.f`.
    struct Host {
        files: Vec<(i32, File)>,
        ptr: usize,
        out: String,
    }

    impl Host {
        fn new() -> Self {
            let mut host = Host {
                files: Vec::new(),
                ptr: 0,
                out: String::new(),
            };
            host.add(101, [101, 32768, 0, 0, 0, 0, 0], &[(11, 0, 111), (22, 0, 222), (33, 0, 333)]);
            host.add(301, [301, 0, 32768, 0, 0, 0, 0], &[(44, 0, 444)]);
            host.add(150, [150, 0, 0, 0, 0, 0, 0], &[]);
            host.add(999, [999, 1, 0, 0, 0, 0, 0], &[]);
            host
        }

        fn add(&mut self, no: i32, trailer: [i32; 7], recs: &[(i32, i32, i32)]) {
            let mut records = vec![[0i32; 3]];
            for &(a, b, c) in recs {
                records.push([a, b, c]);
            }
            self.files.push((no, File { trailer, records }));
        }

        fn find(&self, no: i32) -> Option<&File> {
            self.files.iter().find(|(n, _)| *n == no).map(|(_, f)| f)
        }
    }

    impl PrelocCalls for Host {
        fn rdtrl(&mut self, trl: &mut [i32; 7]) {
            match self.find(trl[0]) {
                Some(f) => *trl = f.trailer,
                // Not in the FIAT: the file is purged.
                None => trl[0] = -trl[0],
            }
        }

        fn open(&mut self, file: i32, _buf: &mut [i32]) -> bool {
            if file == 999 {
                return false;
            }
            if self.find(file).is_some() {
                self.ptr = 0;
                return true;
            }
            false
        }

        fn fwdrec(&mut self, _file: i32) -> FwdrecReturn {
            self.ptr += 1;
            FwdrecReturn::Normal
        }

        fn read(&mut self, file: i32, buf: &mut [i32], _n: i32) -> ReadReturn {
            let Some(f) = self.find(file) else {
                return ReadReturn::Alt2;
            };
            // `records[0]` is the header, so record `ptr` is at index `ptr`.
            if self.ptr > f.records.len() - 1 {
                return ReadReturn::Eof;
            }
            buf[..3].copy_from_slice(&f.records[self.ptr]);
            self.ptr += 1;
            ReadReturn::Normal
        }

        fn rewind(&mut self, _file: i32) {
            self.ptr = 0;
        }

        fn sswtch(&mut self, _nbit: i32) -> i32 {
            0
        }

        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) {
            self.out.push_str(&format!(
                "  MESAGE NO={:5} PARM={:6} NAME={:08X} {:08X}\n",
                no, parm, name[0], name[1]
            ));
        }
    }

    /// `TWO(I) = 2**(32-I)`, as set by BTSTRP / SEMDBD.
    fn two_table() -> Two {
        let mut two = [0i32; 32];
        two[0] = i32::MIN;
        for i in 1..32 {
            two[i] = 1i32 << (31 - i);
        }
        two
    }

    fn preloc_case(host: &mut Host, n: i32, file: i32) {
        let mut buf = [-1i32; 2];
        let r = preloc(host, &mut buf, file);
        let tag = match r {
            PrelocReturn::Normal => "NORMAL",
            PrelocReturn::Alt1 => "ALT1  ",
        };
        host.out.push_str(&format!(
            "PRELOC {:2} FILE={:5} {} BUF={:6}{:6}\n",
            n, file, tag, buf[0], buf[1]
        ));
    }

    fn locate_case(host: &mut Host, two: &Two, n: i32, file: i32, i1: i32, i2: i32) {
        let mut buf = [-1i32; 2];
        let mut flg = -1i32;
        // LOCATE assumes PRELOC has already positioned the file.
        if preloc(host, &mut buf, file) == PrelocReturn::Alt1 {
            host.out.push_str(&format!(
                "LOCATE {:2} FILE={:5} ID={:4}{:4} NOPOS  FLG={:6}\n",
                n, file, i1, i2, flg
            ));
            return;
        }
        let r = locate(host, two, &[file], [i1, i2], &mut flg);
        let tag = match r {
            LocateReturn::Normal => "NORMAL",
            LocateReturn::Alt1 => "ALT1  ",
        };
        host.out.push_str(&format!(
            "LOCATE {:2} FILE={:5} ID={:4}{:4} {} FLG={:6}\n",
            n, file, i1, i2, tag, flg
        ));
    }

    #[test]
    fn preloc_parity() {
        let two = two_table();
        let mut host = Host::new();
        host.out.push_str("PRELOC / LOCATE DRIVER\n");

        preloc_case(&mut host, 1, 101);
        preloc_case(&mut host, 2, 555);
        preloc_case(&mut host, 3, 150);
        preloc_case(&mut host, 4, 999);

        locate_case(&mut host, &two, 5, 101, 11, 1);
        locate_case(&mut host, &two, 6, 101, 33, 1);
        locate_case(&mut host, &two, 7, 101, 99, 1);
        locate_case(&mut host, &two, 8, 101, 11, 17);
        locate_case(&mut host, &two, 9, 555, 11, 1);
        locate_case(&mut host, &two, 10, 301, 44, 17);

        let golden = include_str!("../../../../parity/golden/preloc.txt");
        assert_eq!(host.out, golden, "PRELOC output differs from Fortran golden");
    }
}
