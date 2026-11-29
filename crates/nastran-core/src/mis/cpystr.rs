//! Port of `mis/cpystr.f` — copy one logical record written in string format
//! from one file to another.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE CPYSTR (INBLK,OUTBLK,FLAG,COL)
//!       INTEGER          INBLK(15),OUTBLK(15),FLAG,PRC,WORDS,RLCMPX,TYPE,
//!      1                 PREC,RC,OUT,COL
//!       DOUBLE PRECISION XND(1)
//!       COMMON /ZZZZZZ/  XNS(1)
//!       COMMON /TYPE  /  PRC(2),WORDS(4),RLCMPX(4)
//!       EQUIVALENCE      (XNS(1),XND(1))
//!       IF (FLAG .NE. 0) GO TO 10
//!       INBLK(8) = -1
//!       CALL GETSTR (*50,INBLK)
//!    10 OUTBLK(2) = INBLK(2)
//!       OUTBLK(3) = INBLK(3)
//!       OUTBLK(4) = INBLK(4)
//!       OUTBLK(8) = -1
//!       OUTBLK(12) = COL
//!       IF (COL .EQ. 0) OUTBLK(12) = INBLK(12)
//!       OUTBLK(13)= 0
//!       TYPE = INBLK(2)
//!       PREC = PRC(TYPE)
//!       RC   = RLCMPX(TYPE)
//!    12 CALL PUTSTR (OUTBLK)
//!       NPREV = 0
//!       OUTBLK(7) = MIN0(INBLK(6),OUTBLK(6))
//!    14 IN   = INBLK(5)
//!       OUT  = OUTBLK(5)
//!       NSTR = OUT + RC*(OUTBLK(7) - NPREV) - 1
//!       IF (PREC .EQ. 2) GO TO 18
//!       DO 16 JOUT = OUT,NSTR
//!       XNS(JOUT) = XNS(IN)
//!       IN = IN + 1
//!    16 CONTINUE
//!       GO TO 20
//!    18 DO 19 JOUT = OUT,NSTR
//!       XND(JOUT) = XND(IN)
//!       IN = IN + 1
//!    19 CONTINUE
//!    20 IF (OUTBLK(7) .EQ. INBLK(6)+NPREV) GO TO 30
//!       OUTBLK(13) = OUTBLK(13) + OUTBLK(7)
//!       CALL ENDPUT (OUTBLK)
//!       OUTBLK(4) = OUTBLK(4) + OUTBLK(7)
//!       INBLK(6)  = INBLK(6)  - (OUTBLK(7) - NPREV)
//!       INBLK(5)  = IN
//!       GO TO 12
//!    30 CALL ENDGET (INBLK)
//!       CALL GETSTR (*40,INBLK)
//!       IF (INBLK(4) .NE. OUTBLK(4)+OUTBLK(7)) GO TO 35
//!       IF (OUTBLK(7).GE. OUTBLK(6)) GO TO 35
//!       OUTBLK(5) = NSTR + 1
//!       NPREV     = OUTBLK(7)
//!       OUTBLK(7) = MIN0(OUTBLK(7)+INBLK(6),OUTBLK(6))
//!       GO TO 14
//!    35 OUTBLK(13) = OUTBLK(13) + OUTBLK(7)
//!       CALL ENDPUT (OUTBLK)
//!       OUTBLK(4) = INBLK(4)
//!       GO TO 12
//!    40 OUTBLK(8) = 1
//!       CALL ENDPUT (OUTBLK)
//!       OUTBLK(13) = (OUTBLK(13)+OUTBLK(7))*WORDS(TYPE)
//!       RETURN
//!    50 OUTBLK(2) = 1
//!       OUTBLK(3) = 0
//!       OUTBLK(8) = -1
//!       CALL PUTSTR (OUTBLK)
//!       OUTBLK(8) = 1
//!       CALL ENDPUT (OUTBLK)
//!       RETURN
//!       END
//! ```
//!
//! `XNS` and `XND` are `EQUIVALENCE`d, so a double-precision copy moves two
//! words per element. The buffer is therefore modelled as raw words: a
//! single-precision copy moves one word, a double-precision copy moves two.
//! That keeps the copy bit-exact and avoids any floating-point round trip.

/// `COMMON /TYPE/ PRC(2), WORDS(4), RLCMPX(4)`.
#[derive(Clone, Copy, Debug)]
pub struct TypeTable {
    /// `PRC(TYPE)` — 1 for single precision, 2 for double.
    pub prc: [i32; 2],
    /// `WORDS(TYPE)` — words per element.
    pub words: [i32; 4],
    /// `RLCMPX(TYPE)` — words per string element.
    pub rlcmpx: [i32; 4],
}

impl Default for TypeTable {
    fn default() -> Self {
        TypeTable {
            prc: [1, 2],
            words: [1, 2, 0, 0],
            rlcmpx: [1, 2, 0, 0],
        }
    }
}

/// Alternate-return outcome of `GETSTR`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GetstrReturn {
    /// `RETURN` — `inblk[1..7]` describe the next string.
    Normal,
    /// `RETURN 1` — there are no more strings in the record.
    Alt1,
}

/// The string primitives `CPYSTR` calls.
pub trait CpystrCalls {
    /// `CALL GETSTR (*alt, INBLK)`.
    fn getstr(&mut self, inblk: &mut [i32; 15]) -> GetstrReturn;

    /// `CALL PUTSTR (OUTBLK)`.
    fn putstr(&mut self, outblk: &mut [i32; 15]);

    /// `CALL ENDGET (INBLK)`.
    fn endget(&mut self, inblk: &mut [i32; 15]);

    /// `CALL ENDPUT (OUTBLK)`.
    fn endput(&mut self, outblk: &mut [i32; 15]);
}

/// The `CPYSTR` program counter — one variant per Fortran statement label.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pc {
    /// The prologue: the optional first `GETSTR`.
    Start,
    /// `10` — initialise `OUTBLK` from `INBLK`.
    L10,
    /// `12 CALL PUTSTR (OUTBLK)`
    L12,
    /// `14 IN = INBLK(5)` — start a string.
    L14,
    /// `20` — test for the end of the input string.
    L20,
    /// `30 CALL ENDGET (INBLK)` — fetch the next string.
    L30,
    /// `35` — flush the output string and start a new one.
    L35,
    /// `40` — no more strings: close the record.
    L40,
    /// `50` — the record is empty: write a null record.
    L50,
}

/// `SUBROUTINE CPYSTR (INBLK,OUTBLK,FLAG,COL)`.
///
/// Copies the logical record described by `inblk` into `outblk`, moving the
/// string data through the `ZZZZZZ` buffer `buf`. `flag` non-zero means the
/// caller has already made the first `GETSTR`; `col` zero means the column
/// number comes from `inblk[11]`.
pub fn cpystr<C: CpystrCalls>(
    calls: &mut C,
    buf: &mut [i32],
    inblk: &mut [i32; 15],
    outblk: &mut [i32; 15],
    flag: i32,
    col: i32,
    ty: &TypeTable,
) {
    let mut nstr = 0i32;
    let mut nprev = 0i32;
    let mut prec = 0i32;
    let mut rc = 0i32;
    let mut typec = 0i32;
    let mut inp = 0i32;
    let mut pc = Pc::Start;

    loop {
        match pc {
            Pc::Start => {
                if flag != 0 {
                    pc = Pc::L10;
                } else {
                    inblk[7] = -1;
                    pc = if calls.getstr(inblk) == GetstrReturn::Alt1 {
                        Pc::L50
                    } else {
                        Pc::L10
                    };
                }
            }
            Pc::L10 => {
                outblk[1] = inblk[1];
                outblk[2] = inblk[2];
                outblk[3] = inblk[3];
                outblk[7] = -1;
                outblk[11] = col;
                if col == 0 {
                    outblk[11] = inblk[11];
                }
                outblk[12] = 0;
                typec = inblk[1];
                prec = ty.prc[typec as usize - 1];
                rc = ty.rlcmpx[typec as usize - 1];
                pc = Pc::L12;
            }
            Pc::L12 => {
                calls.putstr(outblk);
                nprev = 0;
                outblk[6] = inblk[5].min(outblk[5]);
                pc = Pc::L14;
            }
            Pc::L14 => {
                inp = inblk[4];
                let out = outblk[4];
                nstr = out + rc * (outblk[6] - nprev) - 1;
                if prec == 2 {
                    // XND(JOUT) = XND(IN) — two words per element.
                    for jout in out..=nstr {
                        let d = 2 * (jout as usize - 1);
                        let s = 2 * (inp as usize - 1);
                        buf[d] = buf[s];
                        buf[d + 1] = buf[s + 1];
                        inp += 1;
                    }
                } else {
                    // XNS(JOUT) = XNS(IN) — one word per element.
                    for jout in out..=nstr {
                        buf[jout as usize - 1] = buf[inp as usize - 1];
                        inp += 1;
                    }
                }
                pc = Pc::L20;
            }
            Pc::L20 => {
                if outblk[6] == inblk[5] + nprev {
                    pc = Pc::L30;
                } else {
                    outblk[12] += outblk[6];
                    calls.endput(outblk);
                    outblk[3] += outblk[6];
                    inblk[5] -= outblk[6] - nprev;
                    // INBLK(5) is only advanced on the not-done branch.
                    inblk[4] = inp;
                    pc = Pc::L12;
                }
            }
            Pc::L30 => {
                calls.endget(inblk);
                if calls.getstr(inblk) == GetstrReturn::Alt1 {
                    pc = Pc::L40;
                } else if inblk[3] != outblk[3] + outblk[6] {
                    pc = Pc::L35;
                } else if outblk[6] >= outblk[5] {
                    pc = Pc::L35;
                } else {
                    // The next string is contiguous: concatenate it.
                    outblk[4] = nstr + 1;
                    nprev = outblk[6];
                    outblk[6] = (outblk[6] + inblk[5]).min(outblk[5]);
                    pc = Pc::L14;
                }
            }
            Pc::L35 => {
                outblk[12] += outblk[6];
                calls.endput(outblk);
                outblk[3] = inblk[3];
                pc = Pc::L12;
            }
            Pc::L40 => {
                outblk[7] = 1;
                calls.endput(outblk);
                outblk[12] = (outblk[12] + outblk[6]) * ty.words[typec as usize - 1];
                return;
            }
            Pc::L50 => {
                outblk[1] = 1;
                outblk[2] = 0;
                outblk[7] = -1;
                calls.putstr(outblk);
                outblk[7] = 1;
                calls.endput(outblk);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stubbed string layer, mirroring `parity/drivers/cpystr.f`.
    struct Host {
        /// `(type, rec, ptr, cnt)` for each string in the record.
        strings: Vec<(i32, i32, i32, i32)>,
        pos: usize,
        empty: bool,
        out: String,
    }

    impl Host {
        fn new() -> Self {
            Host {
                strings: Vec::new(),
                pos: 0,
                empty: false,
                out: String::new(),
            }
        }

        fn setup(&mut self, t: i32, r: i32, p: i32, c: i32) {
            self.strings.push((t, r, p, c));
        }
    }

    impl CpystrCalls for Host {
        fn getstr(&mut self, inblk: &mut [i32; 15]) -> GetstrReturn {
            if self.empty || self.pos >= self.strings.len() {
                return GetstrReturn::Alt1;
            }
            let (t, r, p, c) = self.strings[self.pos];
            inblk[1] = t;
            inblk[2] = 1;
            inblk[3] = r;
            inblk[4] = p;
            inblk[5] = c;
            inblk[6] = 0;
            self.out.push_str(&format!(
                "  GETSTR TYPE={:2} REC={:3} PTR={:3} CNT={:3}\n",
                inblk[1], inblk[3], inblk[4], inblk[5]
            ));
            self.pos += 1;
            GetstrReturn::Normal
        }

        fn putstr(&mut self, outblk: &mut [i32; 15]) {
            // Allocate the string buffer at the start of ZZZZZZ.
            outblk[4] = 1;
            self.out.push_str(&format!(
                "  PUTSTR TYPE={:2} REC={:3} PTR={:3} MAX={:3} CNT={:3} COL={:3}\n",
                outblk[1], outblk[3], outblk[4], outblk[5], outblk[6], outblk[11]
            ));
        }

        fn endget(&mut self, inblk: &mut [i32; 15]) {
            self.out.push_str(&format!(
                "  ENDGET REC={:3} PTR={:3} CNT={:3}\n",
                inblk[3], inblk[4], inblk[5]
            ));
        }

        fn endput(&mut self, outblk: &mut [i32; 15]) {
            self.out.push_str(&format!(
                "  ENDPUT REC={:3} CNT={:3} NWDS={:6}\n",
                outblk[3], outblk[6], outblk[12]
            ));
        }
    }

    fn run(host: &mut Host, buf: &mut [i32], n: i32, flag: i32, col: i32, icol: i32) {
        let mut inblk = [0i32; 15];
        let mut outblk = [0i32; 15];
        inblk[0] = 101;
        inblk[11] = icol;
        outblk[0] = 201;
        outblk[5] = 4;
        // FLAG.NE.0 means the caller already ran GETSTR.
        if flag != 0 {
            inblk[1] = 1;
            inblk[2] = 1;
            inblk[3] = 1;
            inblk[4] = 1;
            inblk[5] = 3;
        }
        host.pos = 0;
        host.out.push_str(&format!("CASE {:2} FLAG={:2} COL={:2}\n", n, flag, col));
        cpystr(host, buf, &mut inblk, &mut outblk, flag, col, &TypeTable::default());
        host.out.push_str(&format!(
            "  OUT TYPE={:2} FORM={:2} REC={:3} DIR={:3} COL={:3} NWDS={:6}\n",
            outblk[1], outblk[2], outblk[3], outblk[7], outblk[11], outblk[12]
        ));
    }

    #[test]
    fn cpystr_parity() {
        let mut buf = [0i32; 200];
        for (i, w) in buf.iter_mut().enumerate() {
            *w = 1000 + i as i32 + 1;
        }
        let mut host = Host::new();
        host.out.push_str("CPYSTR DRIVER\n");

        // CASE 1: FLAG=0, COL=0 (column comes from INBLK(12)).
        host.setup(1, 1, 1, 3);
        host.setup(1, 1, 4, 2);
        host.setup(1, 2, 1, 4);
        host.setup(1, 2, 5, 1);
        host.empty = false;
        run(&mut host, &mut buf, 1, 0, 0, 7);

        // CASE 2: FLAG=1 (GETSTR already done), COL=5.
        host.strings.clear();
        host.setup(1, 1, 1, 3);
        host.setup(1, 1, 4, 2);
        host.empty = false;
        run(&mut host, &mut buf, 2, 1, 5, 9);

        // CASE 3: empty record.
        host.strings.clear();
        host.empty = true;
        run(&mut host, &mut buf, 3, 0, 0, 0);

        // CASE 4: double-precision strings.
        host.strings.clear();
        host.setup(2, 1, 1, 2);
        host.setup(2, 1, 3, 2);
        host.empty = false;
        run(&mut host, &mut buf, 4, 0, 0, 0);

        host.out.push_str("BUFFER\n");
        for i in 0..24 {
            host.out.push_str(&format!("  XNS({:2})={:8}\n", i + 1, buf[i]));
        }

        let golden = include_str!("../../../../parity/golden/cpystr.txt");
        assert_eq!(host.out, golden, "CPYSTR output differs from Fortran golden");
    }
}
