//! `WRTTRL` / `RDTRL` — write and read a data block trailer in the FIAT.
//!
//! ```text
//!       SUBROUTINE WRTTRL (FILBLK)
//!       EXTERNAL        LSHIFT,RSHIFT,ANDF,ORF
//!       INTEGER         FILBLK(7),FIAT,FIST,NAME(2),ORF,RSHIFT,ANDF,
//!      1                FILBK(7),LB(2)
//!       REAL            WORDS(4)
//!       COMMON /XMSSG / UFM,UWM,UIM,SFM,SWM
//!       COMMON /MACHIN/ MACH
//!       COMMON /XFIAT / FIAT(3)
//!       COMMON /XFIST / FIST(2)
//!       COMMON /XSORTX/ ISAV(6)
//!       COMMON /L15 L8/ L15,L8
//!       COMMON /SYSTEM/ SYSTEM(175)
//!       COMMON /LOGOUT/ LOUT
//!       EQUIVALENCE     (SYSTEM(2),IOUT), (SYSTEM(24),ICFIAT),
//!      1                (SYSTEM(40),NBPW)
//!       DATA    MBIT  / 0 /   ,WORDS / 1.0, 2.0, 2.0, 4.0 /
//!       DATA    NAME  / 4HWRTT,4HRL  /
//!       DATA    MASK  / 65535 /
//!       ...
//!       ENTRY RDTRL (FILBK)
//!       ...
//!       END
//! ```
//!
//! The `COMMON` blocks are not ported as globals. `/XFIAT/`, `/XFIST/`,
//! `/XSORTX/`, `/L15 L8/`, `/SYSTEM/` and `/LOGOUT/` are the fields of
//! [`WrttrlCommon`]; `/XMSSG/` and `/MACHIN/` are never read by either
//! entry point and are therefore not carried.
//!
//! `MESAGE`, `FNAME`, `SSWTCH`, `ERRTRC` and the three `WRITE` statements
//! are separate modules and are not part of this ticket, so they are
//! modelled as the [`WrttrlCalls`] trait. `LSHIFT`, `RSHIFT`, `ANDF` and
//! `ORF` are the machine-dependent bit primitives; the first three are
//! reused from [`crate::mis::sswtch`] and `ORF` is a plain bitwise OR.
//!
//! Three details of the oracle are preserved deliberately:
//!
//! * `WRTTRL` masks `FILBLK(2..7)` in place before packing, so the caller's
//!   trailer is modified. The port writes through `&mut [i32; 7]`.
//! * The density conversion at label 40 is single precision throughout
//!   (`1.E4` and `1.0E-3` are `REAL`), and the result is truncated on
//!   assignment to the `INTEGER` `FILBLK(7)`. The port uses `f32` and an
//!   `as i32` cast, which truncates toward zero exactly as the Fortran does.
//! * `MESAGE` with a negative code aborts the job and never returns. The
//!   port states that with the `bool` [`WrttrlCalls::mesage`] returns, so
//!   the fall-through past label 30 is not reachable when the job aborts.

use crate::mis::mesage::a4;
use crate::mis::sswtch::{andf, lshift, rshift};

/// `DATA MASK / 65535 /` — the sixteen-bit field mask.
pub const MASK: i32 = 65535;

/// `DATA NAME / 4HWRTT, 4HRL /` — the name both entries report to `MESAGE`.
pub const NAME: [i32; 2] = [a4("WRTT"), a4("RL  ")];

/// `DATA WORDS / 1.0, 2.0, 2.0, 4.0 /` — words per element, by type.
pub const WORDS: [f32; 4] = [1.0, 2.0, 2.0, 4.0];

/// `ORF ( I, J )` — bitwise OR.
#[inline]
pub fn orf(i: i32, j: i32) -> i32 {
    i | j
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON` blocks `WRTTRL` and `RDTRL` share.
///
/// `FIAT` and `FIST` are the real `/XFIAT/` and `/XFIST/` storage, so they
/// are slices rather than fixed arrays: the Fortran declares `FIAT(3)` and
/// `FIST(2)` but indexes far past those bounds.
pub struct WrttrlCommon<'a> {
    /// `COMMON /XFIAT/ FIAT(3)` — the file information table.
    pub fiat: &'a mut [i32],
    /// `COMMON /XFIST/ FIST(2)` — the file information system table.
    pub fist: &'a mut [i32],
    /// `COMMON /XSORTX/ ISAV(6)` — the saved scratch-1 trailer.
    pub isav: &'a mut [i32; 6],
    /// `COMMON /L15 L8/ L15, L8` — the two diagnostic switches.
    pub l15: i32,
    /// `COMMON /L15 L8/ L15, L8`.
    pub l8: i32,
    /// `COMMON /LOGOUT/ LOUT` — the log unit.
    pub lout: i32,
    /// `COMMON /SYSTEM/ SYSTEM(175)` — read only here.
    pub system: &'a [i32; 175],
}

impl WrttrlCommon<'_> {
    /// `IOUT` — `EQUIVALENCE (SYSTEM(2),IOUT)`.
    #[inline]
    fn iout(&self) -> i32 {
        self.system[at(2)]
    }

    /// `ICFIAT` — `EQUIVALENCE (SYSTEM(24),ICFIAT)`.
    #[inline]
    fn icfiat(&self) -> i32 {
        self.system[at(24)]
    }

    /// `NBPW` — `EQUIVALENCE (SYSTEM(40),NBPW)`.
    #[inline]
    fn nbpw(&self) -> i32 {
        self.system[at(40)]
    }
}

/// The routines `WRTTRL` and `RDTRL` call.
pub trait WrttrlCalls {
    /// `CALL MESAGE (NO,PARM,NAME)`.
    ///
    /// Returns `true` when the job aborted, which is what a negative `NO`
    /// does in the real `MESAGE`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) -> bool;

    /// `CALL FNAME (FILE,NAME)` — the two-word BCD descriptor.
    fn fname(&mut self, file: i32, name: &mut [i32; 2]);

    /// `CALL SSWTCH (NBIT,N)` — returns `N`.
    fn sswtch(&mut self, nbit: i32) -> i32;

    /// `CALL ERRTRC ('WRTTRL  ',LOC)`.
    fn errtrc(&mut self, name: &str, loc: i32);

    /// `WRITE (IOUT,10) SWM,LB(1),LB(2),FILBLK(2),FILBLK(3),FILBLK(4)`.
    /// Returns `true` on an I/O error.
    fn write_mislabelled(&mut self, name: [i32; 2], filblk: &[i32; 7]) -> bool;

    /// `WRITE (NOUT,60,ERR=70) FIAT(INDEX+1),FIAT(INDEX+2),(FILBLK(I),I=2,7)`.
    /// Returns `true` on an I/O error.
    fn write_trailer(&mut self, fiat: &[i32], index: i32, filblk: &[i32; 7]) -> bool;

    /// `WRITE (NOUT,80,ERR=90) (FILBLK(I),I=2,7)`.
    /// Returns `true` on an I/O error.
    fn write_diag8(&mut self, filblk: &[i32; 7]) -> bool;
}

/// Port of `SUBROUTINE WRTTRL (FILBLK)`.
///
/// Returns `true` when the routine reached a `RETURN`, `false` when a
/// `MESAGE` aborted the job first.
///
/// `FILBLK` is the seven-word trailer: file number, column, row, form,
/// type, and the two count words. It is modified in place, as in the
/// oracle.
pub fn wrttrl<C: WrttrlCalls>(calls: &mut C, cm: &mut WrttrlCommon, filblk: &mut [i32; 7]) -> bool {
    // WRTTRL WILL NOT CHANGE TRAILER FOR 100 SERIES FILES
    if filblk[at(1)] > 100 && filblk[at(1)] < 199 {
        if calls.mesage(-40, filblk[at(1)], NAME) {
            return false;
        }
    }

    // ONLY MATGEN, OPTION 10, SENDS FILE 199 OVER HERE
    if filblk[at(1)] == 199 {
        filblk[at(1)] = 101;
    }

    // THIS 'NEXT TO SIGN' MBIT IS SET BY SDCOMP AND SDCMPS
    let nbpw = cm.nbpw();
    let mbit = lshift(1, nbpw - 2 - (nbpw - 32));
    let iout = cm.iout();
    let icfiat = cm.icfiat();
    let nout = cm.lout;

    // VERIFY SQUARE AND SYMM. MATRICES
    let mut lb = [0i32; 2];
    if cm.l8 != 0 && cm.l15 != 0 {
        let mut skip = false;
        if filblk[at(7)] < mbit {
            skip = true;
        }
        if filblk[at(4)] != 1 && filblk[at(4)] != 6 {
            skip = true;
        }
        if filblk[at(2)] == filblk[at(3)] {
            skip = true;
        }
        if !skip {
            calls.fname(filblk[at(1)], &mut lb);
            let _ = iout;
            let _ = calls.write_mislabelled(lb, filblk);
            let n = calls.sswtch(1);
            // CWKBD IF (N .NE. 0) CALL ERRTRC ('WRTTRL  ',10)
            let _ = n;
        }
    }

    // 20 -- SEARCH FIST FOR THE FILE
    let n = cm.fist[at(2)] * 2 + 1;
    let mut index: Option<i32> = None;
    let mut i = 3;
    while i <= n {
        if cm.fist[at(i)] == filblk[at(1)] {
            index = Some(cm.fist[at(i + 1)] + 1);
            break;
        }
        i += 2;
    }
    let index = match index {
        Some(index) => index,
        None => {
            // CALL MESAGE (-11,FILBLK(1),NAME)
            if calls.mesage(-11, filblk[at(1)], NAME) {
                return false;
            }
            // The real MESAGE aborts, so INDEX is never read here.
            return false;
        }
    };

    // 40 -- CONVERT A MATRIX TRAILER TO A DENSITY PERCENTAGE
    if filblk[at(7)] >= mbit {
        let count = filblk[at(7)] - mbit;
        let itype = filblk[at(5)];
        if filblk[at(2)] != 0 && filblk[at(3)] != 0 && (1..=4).contains(&itype) {
            let fn_ = filblk[at(2)];
            let fm = filblk[at(3)];
            let v = (count as f32) / ((fn_ * fm) as f32 * WORDS[at(itype)]) * 1.0e4 + 1.0e-3;
            filblk[at(7)] = v as i32;
            if filblk[at(7)] == 0 && filblk[at(6)] != 0 {
                filblk[at(7)] = 1;
            }
        }
    }

    // 50 -- DIAG 8 TRAILER TRACE
    if cm.l8 != 0 {
        let _ = nout;
        if calls.write_trailer(cm.fiat, index, filblk) {
            // 70
            let n = calls.sswtch(1);
            if n != 0 {
                if calls.write_diag8(filblk) {
                    // 90 -- CWKBR CALL ERRTRC ('WRTTRL  ',70)
                }
            }
        }
    }

    // 100 -- PACK OR STORE THE TRAILER
    if icfiat == 11 {
        // 120 -- 11 WORD ENTRY, TRAILER NOT PACKED
        cm.fiat[at(index + 3)] = filblk[at(2)];
        cm.fiat[at(index + 4)] = filblk[at(3)];
        cm.fiat[at(index + 5)] = filblk[at(4)];
        cm.fiat[at(index + 8)] = filblk[at(5)];
        cm.fiat[at(index + 9)] = filblk[at(6)];
        cm.fiat[at(index + 10)] = filblk[at(7)];
    } else {
        for k in 2..=7 {
            filblk[at(k)] = andf(MASK, filblk[at(k)].abs());
        }
        cm.fiat[at(index + 3)] = orf(filblk[at(3)], lshift(filblk[at(2)], 16));
        cm.fiat[at(index + 4)] = orf(filblk[at(5)], lshift(filblk[at(4)], 16));
        cm.fiat[at(index + 5)] = orf(filblk[at(7)], lshift(filblk[at(6)], 16));
    }

    // 130 -- FIND EQUIVALENCED FILES IN FIAT AND WRITE TRAILER ON THEM
    if cm.fiat[at(index)] < 0 {
        let iucb = andf(cm.fiat[at(index)], MASK);
        let iendf = cm.fiat[at(3)] * icfiat - 2;
        let mut i = 4;
        while i <= iendf {
            if cm.fiat[at(i)] < 0 {
                let itucb = andf(cm.fiat[at(i)], MASK);
                if itucb == iucb {
                    cm.fiat[at(i + 3)] = cm.fiat[at(index + 3)];
                    cm.fiat[at(i + 4)] = cm.fiat[at(index + 4)];
                    cm.fiat[at(i + 5)] = cm.fiat[at(index + 5)];
                    if icfiat != 8 {
                        cm.fiat[at(i + 8)] = cm.fiat[at(index + 8)];
                        cm.fiat[at(i + 9)] = cm.fiat[at(index + 9)];
                        cm.fiat[at(i + 10)] = cm.fiat[at(index + 10)];
                    }
                }
            }
            i += icfiat;
        }
    }

    // 150 -- SAVE THE TRAILER IN ISAV IF FILE IS SCRATCH 1
    if filblk[at(1)] != 301 {
        return true;
    }
    cm.isav[at(1)] = cm.fiat[at(index + 3)];
    cm.isav[at(2)] = cm.fiat[at(index + 4)];
    cm.isav[at(3)] = cm.fiat[at(index + 5)];
    if icfiat != 8 {
        cm.isav[at(4)] = cm.fiat[at(index + 8)];
        cm.isav[at(5)] = cm.fiat[at(index + 9)];
        cm.isav[at(6)] = cm.fiat[at(index + 10)];
    }
    true
}

/// Port of `ENTRY RDTRL (FILBK)`.
///
/// Unpacks the three words stored in the FIAT and returns the six words of
/// trailer information. A file that is not in the FIST comes back with a
/// negative file number.
pub fn rdtrl<C: WrttrlCalls>(_calls: &mut C, cm: &mut WrttrlCommon, filbk: &mut [i32; 7]) {
    // SEARCH THE FIST FOR THE FILE
    let n = cm.fist[at(2)] * 2 + 1;
    let mut index: Option<i32> = None;
    let mut i = 3;
    while i <= n {
        if cm.fist[at(i)] == filbk[at(1)] {
            index = Some(cm.fist[at(i + 1)] + 1);
            break;
        }
        i += 2;
    }
    let index = match index {
        Some(index) => index,
        None => {
            // FILE WAS NOT FOUND, SET THE FILE NAME NEGATIVE
            filbk[at(1)] = -filbk[at(1)].abs();
            return;
        }
    };

    // 210 -- CHECK FIAT ENTRY 8 OR 11 WORDS PER ENTRY
    if cm.icfiat() == 11 {
        // 220 -- 11 WORD ENTRY, TRAILER NOT PACKED
        filbk[at(2)] = cm.fiat[at(index + 3)];
        filbk[at(3)] = cm.fiat[at(index + 4)];
        filbk[at(4)] = cm.fiat[at(index + 5)];
        filbk[at(5)] = cm.fiat[at(index + 8)];
        filbk[at(6)] = cm.fiat[at(index + 9)];
        filbk[at(7)] = cm.fiat[at(index + 10)];
    } else {
        // 8 WORD ENTRY, UNPACK THE TRAILER INFORMATION
        filbk[at(2)] = rshift(cm.fiat[at(index + 3)], 16);
        filbk[at(3)] = andf(cm.fiat[at(index + 3)], MASK);
        filbk[at(4)] = rshift(cm.fiat[at(index + 4)], 16);
        filbk[at(5)] = andf(cm.fiat[at(index + 4)], MASK);
        filbk[at(6)] = rshift(cm.fiat[at(index + 5)], 16);
        filbk[at(7)] = andf(cm.fiat[at(index + 5)], MASK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::conmsg::a4 as decode_a4;

    /// Fortran `Iw` — right aligned, `*`-filled on overflow.
    fn ifmt(v: i32, w: usize) -> String {
        let s = v.to_string();
        if s.len() > w {
            "*".repeat(w)
        } else {
            format!("{:>width$}", s, width = w)
        }
    }

    /// The `MESAGE`, `FNAME`, `SSWTCH`, `ERRTRC` and `WRITE` stubs that
    /// `parity/drivers/wrttrl.f` supplies.
    struct Calls {
        out: String,
        fist: Vec<i32>,
        fiat: Vec<i32>,
    }

    impl WrttrlCalls for Calls {
        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) -> bool {
            self.out.push_str("MESAGE");
            self.out.push_str(&ifmt(no, 8));
            self.out.push_str(&ifmt(parm, 8));
            self.out.push_str(&ifmt(name[0], 12));
            self.out.push_str(&ifmt(name[1], 12));
            self.out.push('\n');
            // The driver's stub STOPs on -11 and returns on -40.
            no == -11
        }

        fn fname(&mut self, file: i32, name: &mut [i32; 2]) {
            // The real vendor FNAME, linked by the driver.
            let n = self.fist[at(2)] * 2 + 2;
            let mut j = 3;
            while j <= n {
                if file == self.fist[at(j)] {
                    let k = self.fist[at(j + 1)];
                    if k <= 0 {
                        name[0] = file;
                        name[1] = a4("    ");
                    } else {
                        let ix = k + 2;
                        name[0] = self.fiat[at(ix)];
                        name[1] = self.fiat[at(ix + 1)];
                    }
                    return;
                }
                j += 2;
            }
            name[0] = a4(" (NO");
            name[1] = a4("NE) ");
        }

        fn sswtch(&mut self, _nbit: i32) -> i32 {
            0
        }

        fn errtrc(&mut self, name: &str, loc: i32) {
            self.out.push_str(&format!("ERRTRC {name}{loc}\n"));
        }

        fn write_mislabelled(&mut self, name: [i32; 2], filblk: &[i32; 7]) -> bool {
            self.out.push_str(&" ".repeat(27));
            self.out.push_str(", DATA BLOCK ");
            self.out.push_str(&decode_a4(name[0]));
            self.out.push_str(&decode_a4(name[1]));
            self.out.push(',');
            self.out.push_str(&ifmt(filblk[at(2)], 9));
            self.out.push_str(" BY");
            self.out.push_str(&ifmt(filblk[at(3)], 8));
            self.out.push_str(", IS MIS-LABLED SQUARE OR SYMM.  (FORM=");
            self.out.push_str(&ifmt(filblk[at(4)], 3));
            self.out.push_str(")\n");
            self.out.push_str("     TURN DIAGS 1, 8 AND 15 ON FOR ERROR TRACEBACK\n");
            false
        }

        fn write_trailer(&mut self, fiat: &[i32], index: i32, filblk: &[i32; 7]) -> bool {
            self.out
                .push_str(" *** DIAG 8, MESSAGE -- TRAILER FOR DATA BLOCK ");
            self.out.push_str(&decode_a4(fiat[at(index + 1)]));
            self.out.push_str(&decode_a4(fiat[at(index + 2)]));
            self.out.push_str(" =");
            for k in 2..=7 {
                self.out.push_str(&ifmt(filblk[at(k)], 10));
            }
            self.out.push('\n');
            false
        }

        fn write_diag8(&mut self, filblk: &[i32; 7]) -> bool {
            self.out.push_str("  (");
            for k in 2..=7 {
                self.out.push_str(&ifmt(filblk[at(k)], 8));
            }
            self.out.push_str(")\n");
            false
        }
    }

    /// The driver's `RESET`: five files, 201/202/150/101/301.
    fn reset() -> (Vec<i32>, Vec<i32>, [i32; 6]) {
        let mut fiat = vec![0i32; 200];
        let mut fist = vec![0i32; 200];
        let isav = [0i32; 6];
        fist[at(2)] = 5;
        for (k, (file, idx)) in [(201, 8), (202, 16), (150, 24), (101, 32), (301, 40)]
            .iter()
            .enumerate()
        {
            fist[at(3 + 2 * k as i32)] = *file;
            fist[at(4 + 2 * k as i32)] = *idx;
        }
        fiat[at(3)] = 5;
        fiat[at(10)] = a4("GRID");
        fiat[at(11)] = a4("SET1");
        fiat[at(18)] = a4("LOAD");
        fiat[at(19)] = a4("SET2");
        fiat[at(26)] = a4("SPCF");
        fiat[at(27)] = a4("SET3");
        fiat[at(34)] = a4("MPC ");
        fiat[at(35)] = a4("SET4");
        fiat[at(42)] = a4("SCR1");
        fiat[at(43)] = a4("SET5");
        (fiat, fist, isav)
    }

    /// The driver's `SHOW`.
    fn show(k: i32, filblk: &[i32; 7], fiat: &[i32], isav: &[i32; 6]) -> String {
        let mut s = format!("CASE{}\n", ifmt(k, 3));
        s.push_str(" TRL");
        for v in filblk.iter() {
            s.push_str(&ifmt(*v, 12));
        }
        s.push('\n');
        s.push_str(" FIA");
        for i in 1..=30 {
            s.push_str(&ifmt(fiat[at(i)], 12));
        }
        s.push('\n');
        s.push_str(" SAV");
        for v in isav.iter() {
            s.push_str(&ifmt(*v, 12));
        }
        s.push('\n');
        s
    }

    /// One driver case: reset, seed, call, render.
    fn case(
        k: i32,
        icfiat: i32,
        l8: i32,
        l15: i32,
        filblk: [i32; 7],
        tweak: impl FnOnce(&mut Vec<i32>),
        is_rdtrl: bool,
    ) -> String {
        let (mut fiat, mut fist, mut isav) = reset();
        tweak(&mut fiat);
        let mut system = [0i32; 175];
        system[at(2)] = 6;
        system[at(24)] = icfiat;
        system[at(40)] = 32;
        let mut calls = Calls {
            out: String::new(),
            fist: fist.clone(),
            fiat: fiat.clone(),
        };
        let mut cm = WrttrlCommon {
            fiat: &mut fiat,
            fist: &mut fist,
            isav: &mut isav,
            l15,
            l8,
            lout: 6,
            system: &system,
        };
        let mut filblk = filblk;
        let completed = if is_rdtrl {
            rdtrl(&mut calls, &mut cm, &mut filblk);
            true
        } else {
            wrttrl(&mut calls, &mut cm, &mut filblk)
        };
        let mut s = calls.out;
        if completed {
            s.push_str(&show(k, &filblk, &fiat, &isav));
        }
        s
    }

    /// The fourteen driver cases, in the order `parity/drivers/wrttrl.f`
    /// runs them.
    fn driver_output() -> String {
        let mut s = String::new();
        s.push_str(&case(1, 8, 0, 0, [201, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s.push_str(&case(2, 11, 0, 0, [201, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s.push_str(&case(
            3,
            8,
            0,
            0,
            [201, 10, 10, 1, 1, 0, 1073742824],
            |_| {},
            false,
        ));
        s.push_str(&case(
            4,
            8,
            0,
            0,
            [201, 10, 10, 1, 5, 0, 1073742824],
            |_| {},
            false,
        ));
        s.push_str(&case(5, 8, 0, 0, [201, 10, 20, 1, 1, 0, 0], |fiat| {
            fiat[at(3)] = 2;
            fiat[at(9)] = -5;
            fiat[at(4)] = -5;
            fiat[at(12)] = 0;
        }, false));
        s.push_str(&case(6, 8, 0, 0, [199, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s.push_str(&case(
            7,
            8,
            1,
            1,
            [201, 10, 20, 1, 1, 0, 1073741824],
            |_| {},
            false,
        ));
        s.push_str(&case(8, 8, 0, 0, [150, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s.push_str(&case(9, 8, 0, 0, [201, 0, 0, 0, 0, 0, 0], |fiat| {
            fiat[at(12)] = 655360 + 10;
            fiat[at(13)] = 1310720 + 20;
            fiat[at(14)] = 1966080 + 30;
        }, true));
        s.push_str(&case(10, 11, 0, 0, [201, 0, 0, 0, 0, 0, 0], |fiat| {
            fiat[at(12)] = 11;
            fiat[at(13)] = 22;
            fiat[at(14)] = 33;
            fiat[at(17)] = 44;
            fiat[at(18)] = 55;
            fiat[at(19)] = 66;
        }, true));
        s.push_str(&case(11, 8, 0, 0, [777, 0, 0, 0, 0, 0, 0], |_| {}, true));
        s.push_str(&case(12, 8, 0, 0, [301, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s.push_str(&case(13, 11, 0, 0, [301, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s.push_str(&case(14, 8, 0, 0, [777, 10, 20, 1, 1, 0, 0], |_| {}, false));
        s
    }

    /// Byte-for-byte parity with the golden captured from the baseline.
    #[test]
    fn wrttrl_parity() {
        let golden = include_str!("../../../../parity/golden/wrttrl.txt");
        assert_eq!(driver_output(), golden);
    }
}
