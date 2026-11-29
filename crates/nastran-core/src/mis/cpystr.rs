//! `CPYSTR` — copy a logical record written in string format from one file
//! to another.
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
//!       ...
//!    40 OUTBLK(8) = 1
//!       CALL ENDPUT (OUTBLK)
//!       OUTBLK(13) = (OUTBLK(13)+OUTBLK(7))*WORDS(TYPE)
//!       RETURN
//!    50 OUTBLK(2) = 1
//!       ...
//!       END
//! ```
//!
//! The `COMMON` blocks are not ported as globals. `/ZZZZZZ/` is the `buf`
//! argument of [`cpystr`], a slice of `INTEGER` words; `/TYPE/` is the
//! [`TypeTable`] argument. The four `/XNSTRN/` routines `CPYSTR` calls are
//! modelled as the [`Xnstrn`] trait, so the caller supplies the string
//! buffer bookkeeping.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `XNS` and `XND` are equivalenced over the same storage. The single
//!   precision arm copies one word per element; the double precision arm
//!   copies one `DOUBLE PRECISION` per element, which is two words. The
//!   word-wise copy in [`xnd_copy`] is bit-identical to the Fortran
//!   assignment, so the buffer contents match without any float arithmetic.
//! * `NSTR` is computed at label `14` but read again at label `30`, after
//!   the copy loop and after `GETSTR`. It is therefore hoisted out of the
//!   loop below rather than recomputed.
//!
//! The Fortran remains the oracle; `parity/golden/cpystr.txt` is captured
//! from `parity/drivers/cpystr.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` arrays.
pub const BLOCK_LEN: usize = 15;

/// 0-based index of the 1-based Fortran element `i` of a `BLOCK` array.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// `COMMON /TYPE/ PRC(2), WORDS(4), RLCMPX(4)`.
///
/// The machine-dependent initialization leaves `PRC = 1,2` (single, double),
/// `WORDS = 1,2,2,4` (words per element) and `RLCMPX = 1,1,2,2` (1 real,
/// 2 complex). `CPYSTR` reads `PRC(TYPE)` and `RLCMPX(TYPE)` and, at the
/// final return, `WORDS(TYPE)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeTable {
    /// `PRC(2)` — 1 for single precision, 2 for double precision.
    pub prc: [i32; 2],
    /// `WORDS(4)` — words per element for each of the four types.
    pub words: [i32; 4],
    /// `RLCMPX(4)` — 1 for a real type, 2 for a complex type.
    pub rlcmpx: [i32; 4],
}

impl TypeTable {
    /// The `/TYPE/` contents the pinned baseline initializes.
    pub const fn baseline() -> Self {
        Self {
            prc: [1, 2],
            words: [1, 2, 2, 4],
            rlcmpx: [1, 1, 2, 2],
        }
    }
}

impl Default for TypeTable {
    fn default() -> Self {
        Self::baseline()
    }
}

/// The four `/XNSTRN/` routines `CPYSTR` calls.
///
/// `GETSTR`'s alternate return is modelled as the `bool` it returns: `true`
/// means the Fortran `RETURN 1` arm was taken.
pub trait Xnstrn {
    /// `CALL GETSTR (*alt, INBLK)` — fetch the next string of the record.
    /// Returns `true` when the alternate return is taken.
    fn getstr(&mut self, inblk: &mut [i32; BLOCK_LEN]) -> bool;
    /// `CALL PUTSTR (OUTBLK)` — open an output string.
    fn putstr(&mut self, outblk: &mut [i32; BLOCK_LEN]);
    /// `CALL ENDPUT (OUTBLK)` — close the current output string.
    fn endput(&mut self, outblk: &mut [i32; BLOCK_LEN]);
    /// `CALL ENDGET (INBLK)` — release the current input string.
    fn endget(&mut self, inblk: &mut [i32; BLOCK_LEN]);
}

/// `XNS(JOUT) = XNS(IN)` — copy one `INTEGER` word.
#[inline]
fn xns_copy(buf: &mut [i32], dst: i32, src: i32) {
    buf[at(dst)] = buf[at(src)];
}

/// `XND(JOUT) = XND(IN)` — copy one `DOUBLE PRECISION`, i.e. two words.
///
/// `XND` is equivalenced to `XNS`, so `XND(i)` starts at word `2*(i-1)+1`.
/// A word-wise copy of the two words is bit-identical to the Fortran
/// assignment, including for NaN payloads, so no float arithmetic is done.
#[inline]
fn xnd_copy(buf: &mut [i32], dst: i32, src: i32) {
    let d = 2 * at(dst);
    let s = 2 * at(src);
    let (lo, hi) = (buf[s], buf[s + 1]);
    buf[d] = lo;
    buf[d + 1] = hi;
}

/// `SUBROUTINE CPYSTR (INBLK, OUTBLK, FLAG, COL)`.
///
/// * `buf` — `COMMON /ZZZZZZ/ XNS(1)`, the string buffer, as `INTEGER`
///   words. `XND` is the same storage viewed as `DOUBLE PRECISION`.
/// * `inblk` / `outblk` — the 15-word string communication blocks.
/// * `flag` — `.NE. 0` means the first `GETSTR` has already been made.
/// * `col` — `.EQ. 0` means the column number is in `INBLK(12)`.
/// * `ty` — `COMMON /TYPE/`.
///
/// The Fortran `RETURN` arms are the two `return`s below; there is no
/// alternate return in `CPYSTR` itself.
pub fn cpystr<X: Xnstrn>(
    xn: &mut X,
    buf: &mut [i32],
    inblk: &mut [i32; BLOCK_LEN],
    outblk: &mut [i32; BLOCK_LEN],
    flag: i32,
    col: i32,
    ty: &TypeTable,
) {
    // NSTR is set at label 14 and read again at label 30, so it outlives
    // the copy loop.
    let mut nstr: i32 = 0;
    let mut nprev: i32 = 0;
    let prec: i32;
    let rc: i32;
    let type_: i32;

    // IF (FLAG .NE. 0) GO TO 10
    if flag == 0 {
        inblk[at(8)] = -1;
        // CALL GETSTR (*50,INBLK)
        if xn.getstr(inblk) {
            // 50 -- no strings in the record, make a null record.
            outblk[at(2)] = 1;
            outblk[at(3)] = 0;
            outblk[at(8)] = -1;
            xn.putstr(outblk);
            outblk[at(8)] = 1;
            xn.endput(outblk);
            return;
        }
    }

    // 10
    outblk[at(2)] = inblk[at(2)];
    outblk[at(3)] = inblk[at(3)];
    outblk[at(4)] = inblk[at(4)];
    outblk[at(8)] = -1;
    outblk[at(12)] = col;
    if col == 0 {
        outblk[at(12)] = inblk[at(12)];
    }
    outblk[at(13)] = 0;
    type_ = inblk[at(2)];
    prec = ty.prc[at(type_)];
    rc = ty.rlcmpx[at(type_)];

    // The Fortran jumps backwards to 12 and 14; `label` carries the target.
    let mut label: u8 = 12;
    loop {
        match label {
            12 => {
                // CALL PUTSTR (OUTBLK)
                xn.putstr(outblk);
                nprev = 0;
                outblk[at(7)] = inblk[at(6)].min(outblk[at(6)]);
                label = 14;
            }
            14 => {
                let mut in_ = inblk[at(5)];
                let out = outblk[at(5)];
                nstr = out + rc * (outblk[at(7)] - nprev) - 1;
                if prec == 2 {
                    // 18 -- DO 19 JOUT = OUT,NSTR / XND(JOUT) = XND(IN)
                    let mut jout = out;
                    while jout <= nstr {
                        xnd_copy(buf, jout, in_);
                        in_ += 1;
                        jout += 1;
                    }
                } else {
                    // DO 16 JOUT = OUT,NSTR / XNS(JOUT) = XNS(IN)
                    let mut jout = out;
                    while jout <= nstr {
                        xns_copy(buf, jout, in_);
                        in_ += 1;
                        jout += 1;
                    }
                }
                // 20 -- test for end of input string(s)
                if outblk[at(7)] == inblk[at(6)] + nprev {
                    label = 30;
                } else {
                    outblk[at(13)] += outblk[at(7)];
                    xn.endput(outblk);
                    outblk[at(4)] += outblk[at(7)];
                    inblk[at(6)] -= outblk[at(7)] - nprev;
                    inblk[at(5)] = in_;
                    label = 12;
                }
            }
            30 => {
                // CALL ENDGET (INBLK) / CALL GETSTR (*40,INBLK)
                xn.endget(inblk);
                if xn.getstr(inblk) {
                    // 40 -- no more strings, close the record and return.
                    outblk[at(8)] = 1;
                    xn.endput(outblk);
                    outblk[at(13)] = (outblk[at(13)] + outblk[at(7)]) * ty.words[at(type_)];
                    return;
                }
                // Test for a string contiguous with the previous string.
                if inblk[at(4)] != outblk[at(4)] + outblk[at(7)] {
                    label = 35;
                } else if outblk[at(7)] >= outblk[at(6)] {
                    label = 35;
                } else {
                    outblk[at(5)] = nstr + 1;
                    nprev = outblk[at(7)];
                    outblk[at(7)] = (outblk[at(7)] + inblk[at(6)]).min(outblk[at(6)]);
                    label = 14;
                }
            }
            35 => {
                outblk[at(13)] += outblk[at(7)];
                xn.endput(outblk);
                outblk[at(4)] = inblk[at(4)];
                label = 12;
            }
            _ => unreachable!("CPYSTR label {label}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The deterministic `/XNSTRN/` model `parity/drivers/cpystr.f` stubs.
    struct Stub {
        nget: i32,
        ngstr: i32,
        gstart: [i32; 20],
        glen: [i32; 20],
        grec: [i32; 20],
        opos: i32,
        ocap: i32,
    }

    impl Stub {
        fn new(ngstr: i32, opos: i32, ocap: i32) -> Self {
            Self {
                nget: 0,
                ngstr,
                gstart: [0; 20],
                glen: [0; 20],
                grec: [0; 20],
                opos,
                ocap,
            }
        }

        fn string(&mut self, i: usize, start: i32, len: i32, rec: i32) {
            self.gstart[i] = start;
            self.glen[i] = len;
            self.grec[i] = rec;
        }
    }

    impl Xnstrn for Stub {
        fn getstr(&mut self, inblk: &mut [i32; BLOCK_LEN]) -> bool {
            self.nget += 1;
            if self.nget > self.ngstr {
                return true;
            }
            let i = at(self.nget);
            inblk[at(4)] = self.grec[i];
            inblk[at(5)] = self.gstart[i];
            inblk[at(6)] = self.glen[i];
            false
        }

        fn putstr(&mut self, outblk: &mut [i32; BLOCK_LEN]) {
            outblk[at(5)] = self.opos;
            outblk[at(6)] = self.ocap;
            outblk[at(7)] = 0;
        }

        fn endput(&mut self, outblk: &mut [i32; BLOCK_LEN]) {
            self.opos += outblk[at(7)];
        }

        fn endget(&mut self, _inblk: &mut [i32; BLOCK_LEN]) {}
    }

    /// `IBUF(I) = 1000 + I`, the driver's `RESET`.
    fn reset() -> Vec<i32> {
        (1..=500).map(|i| 1000 + i).collect()
    }

    /// The driver's `SEED`.
    fn seed(itype: i32, opos: i32, ocap: i32) -> ([i32; BLOCK_LEN], [i32; BLOCK_LEN]) {
        let mut inblk = [0i32; BLOCK_LEN];
        let mut outblk = [0i32; BLOCK_LEN];
        inblk[at(1)] = 101;
        inblk[at(2)] = itype;
        inblk[at(3)] = 0;
        inblk[at(12)] = 3;
        outblk[at(1)] = 102;
        let _ = (opos, ocap);
        (inblk, outblk)
    }

    /// Fortran `I5` — right aligned in five columns.
    fn i5(v: i32) -> String {
        format!("{v:>5}")
    }

    /// The driver's `SHOW`.
    fn show(
        k: i32,
        inblk: &[i32; BLOCK_LEN],
        outblk: &[i32; BLOCK_LEN],
        buf: &[i32],
        stub: &Stub,
    ) -> String {
        let mut s = String::new();
        s.push_str(&format!("CASE{:>3}\n", k));
        s.push_str(" IN ");
        for v in inblk.iter() {
            s.push_str(&i5(*v));
        }
        s.push('\n');
        s.push_str(" IN ");
        for v in outblk.iter() {
            s.push_str(&i5(*v));
        }
        s.push('\n');
        for (name, lo) in [(" INB", 1usize), (" INB", 101), (" INB", 401)] {
            s.push_str(name);
            for i in lo..lo + 20 {
                s.push_str(&i5(buf[at(i as i32)]));
            }
            s.push('\n');
        }
        s.push_str(" CNT");
        for v in [stub.nget, stub.opos, stub.ocap] {
            s.push_str(&i5(v));
        }
        s.push('\n');
        s
    }

    /// One driver case: seed, call, render.
    fn case(
        k: i32,
        ngstr: i32,
        strings: &[(i32, i32, i32)],
        itype: i32,
        flag: i32,
        col: i32,
        opos: i32,
        ocap: i32,
    ) -> String {
        let mut buf = reset();
        let mut stub = Stub::new(ngstr, opos, ocap);
        for (i, (start, len, rec)) in strings.iter().enumerate() {
            stub.string(i, *start, *len, *rec);
        }
        let (mut inblk, mut outblk) = seed(itype, opos, ocap);
        cpystr(
            &mut stub,
            &mut buf,
            &mut inblk,
            &mut outblk,
            flag,
            col,
            &TypeTable::baseline(),
        );
        show(k, &inblk, &outblk, &buf, &stub)
    }

    /// The seven cases `parity/drivers/cpystr.f` runs, in order.
    fn driver_output() -> String {
        let mut s = String::new();
        // 1: single precision, two non-contiguous strings, both fit.
        s.push_str(&case(1, 2, &[(1, 3, 1), (4, 2, 2)], 1, 0, 0, 101, 6));
        // 2: single precision, second string contiguous with the first.
        s.push_str(&case(2, 2, &[(1, 3, 1), (4, 2, 4)], 1, 0, 0, 101, 6));
        // 3: single precision, one string split over two output strings.
        s.push_str(&case(3, 1, &[(1, 5, 1)], 1, 0, 0, 101, 3));
        // 4: double precision, one string.
        s.push_str(&case(4, 1, &[(1, 2, 1)], 2, 0, 0, 201, 4));
        // 5: no strings in the record -- the null-record path.
        s.push_str(&case(5, 0, &[], 1, 0, 0, 101, 6));
        // 6: FLAG .NE. 0 -- the first GETSTR has already been made.
        s.push_str(&case(6, 1, &[(1, 3, 1)], 1, 1, 0, 101, 6));
        // 7: COL .NE. 0 overrides INBLK(12).
        s.push_str(&case(7, 1, &[(1, 2, 1)], 1, 0, 7, 101, 6));
        s
    }

    /// Byte-for-byte parity with the golden captured from the baseline.
    #[test]
    fn cpystr_parity() {
        let golden = include_str!("../../../../parity/golden/cpystr.txt");
        assert_eq!(driver_output(), golden);
    }
}
