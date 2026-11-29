//! Port of `mis/wrttrl.f` — store a data-block trailer in the FIAT, and
//! read it back.
//!
//! The Fortran source is one subroutine with two entries:
//!
//! ```text
//!       SUBROUTINE WRTTRL (FILBLK)
//!       ...
//!       ENTRY RDTRL (FILBK)
//! ```
//!
//! `WRTTRL` takes the 7-word trailer `FILBLK` in and out: it rewrites
//! `FILBLK(1)` (199 becomes 101) and `FILBLK(7)` (a matrix trailer is
//! converted to a density percentage), then stores the six trailer words
//! in the FIAT entry for that file. `RDTRL` unpacks them again.
//!
//! The `COMMON` blocks are owned by the caller, so they live in
//! [`WrttrlCommon`]. `MESAGE`, `FNAME`, `SSWTCH` and the three `WRITE`s are
//! separate modules and are modelled as the [`WrttrlCalls`] trait.
//!
//! Details that are load-bearing and are reproduced exactly:
//!
//! * The 100-series warning is `FILBLK(1) .GT. 100 .AND. .LT. 199`, so 199
//!   is *not* warned about even though it is rewritten to 101.
//! * `MBIT = LSHIFT(1,NBPW-2-(NBPW-32))`, i.e. bit 30 for a 32-bit word.
//!   A trailer word at or above `MBIT` marks a matrix trailer.
//! * The density conversion is skipped unless `FILBLK(2)` and `FILBLK(3)`
//!   are both non-zero and the type `FILBLK(5)` is in `1..=4`.
//! * `FILBLK(7) = (COUNT/(FN*FM*WORDS(I)))*1.E4 + 1.0E-3` is single
//!   precision throughout and is truncated on assignment to the integer
//!   `FILBLK(7)`; the port keeps `f32` and the same operand order.
//! * `MESAGE(-11,...)` is fatal, so the Fortran never reaches the code
//!   after it with an undefined `INDEX`; the port returns there.
//! * `RDTRL` does *not* call `MESAGE` for a missing file — it negates
//!   `FILBK(1)` and returns.

/// `DATA NAME / 4HWRTT,4HRL  /` — the name `WRTTRL` reports to `MESAGE`.
pub const NAME: [i32; 2] = [0x5454_5257, 0x2020_4C52];

/// `DATA MASK / 65535 /`.
pub const MASK: i32 = 65535;

/// `DATA WORDS / 1.0, 2.0, 2.0, 4.0 /` — words per grid point by form.
pub const WORDS: [f32; 4] = [1.0, 2.0, 2.0, 4.0];

/// `ICFIAT` value that stores the trailer packed into three 16-bit pairs.
pub const ICFIAT_PACKED: i32 = 8;

/// `ICFIAT` value that stores the six trailer words directly.
pub const ICFIAT_DIRECT: i32 = 11;

/// The file number whose trailer is also saved in `ISAV` for `GINOFL`.
pub const SCRATCH1: i32 = 301;

/// `LSHIFT(I,J)` from `mds/mapfns.f` — `ISHFT(I,J)`.
#[inline]
pub fn lshift(i: i32, j: i32) -> i32 {
    i.wrapping_shl(j as u32)
}

/// `RSHIFT(I,J)` from `mds/mapfns.f` — `ISHFT(I,-J)`, arithmetic.
#[inline]
pub fn rshift(i: i32, j: i32) -> i32 {
    i.wrapping_shr(j as u32)
}

/// `ANDF(I,J)` from `mds/mapfns.f` — `IAND(I,J)`.
#[inline]
pub fn andf(i: i32, j: i32) -> i32 {
    i & j
}

/// `ORF(I,J)` from `mds/mapfns.f` — `IOR(I,J)`.
#[inline]
pub fn orf(i: i32, j: i32) -> i32 {
    i | j
}

/// The `COMMON` blocks `WRTTRL` and `RDTRL` share with their caller.
///
/// `fist` is `/XFIST/`, `fiat` is `/XFIAT/`, `isav` is `/XSORTX/`,
/// `l15`/`l8` are `/L15 L8/`, `system` is `/SYSTEM/`, `lout` is
/// `/LOGOUT/`, `mach` is `/MACHIN/` and `swm` is the `/XMSSG/` word the
/// mis-labelled-matrix warning prints.
#[derive(Clone, Debug)]
pub struct WrttrlCommon {
    /// `COMMON /XFIST/ FIST(2)` — file numbers and FIAT indices.
    pub fist: Vec<i32>,
    /// `COMMON /XFIAT/ FIAT(3)` — the file attribute table.
    pub fiat: Vec<i32>,
    /// `COMMON /XSORTX/ ISAV(6)` — scratch-1 trailer saved for `GINOFL`.
    pub isav: [i32; 6],
    /// `COMMON /L15 L8/ L15` — DIAG 15 switch.
    pub l15: i32,
    /// `COMMON /L15 L8/ L8` — DIAG 8 switch.
    pub l8: i32,
    /// `COMMON /SYSTEM/ SYSTEM(175)`.
    pub system: Vec<i32>,
    /// `COMMON /LOGOUT/ LOUT`.
    pub lout: i32,
    /// `COMMON /MACHIN/ MACH`.
    pub mach: i32,
    /// `COMMON /XMSSG/ SWM` — the 27-character warning prefix.
    pub swm: String,
}

impl WrttrlCommon {
    /// `EQUIVALENCE (SYSTEM(2),IOUT)`.
    #[inline]
    pub fn iout(&self) -> i32 {
        self.system[1]
    }

    /// `EQUIVALENCE (SYSTEM(24),ICFIAT)`.
    #[inline]
    pub fn icfiat(&self) -> i32 {
        self.system[23]
    }

    /// `EQUIVALENCE (SYSTEM(40),NBPW)`.
    #[inline]
    pub fn nbpw(&self) -> i32 {
        self.system[39]
    }

    /// `MBIT = LSHIFT(1,NBPW-2 - (NBPW-32))`.
    #[inline]
    pub fn mbit(&self) -> i32 {
        let nbpw = self.nbpw();
        lshift(1, nbpw - 2 - (nbpw - 32))
    }
}

/// The external calls `WRTTRL` and `RDTRL` make.
///
/// `MESAGE`, `FNAME` and `SSWTCH` are separate modules; the three `WRITE`s
/// are modelled here so the port can be driven without a unit table. The
/// two `WRITE`s that carry `ERR=` return `false` when the Fortran would
/// have taken the `ERR=` branch.
pub trait WrttrlCalls {
    /// `CALL MESAGE (NO,PARM,NAME)`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);

    /// `CALL FNAME (FILE,NAME)` — returns the two-word BCD name.
    fn fname(&mut self, file: i32) -> [i32; 2];

    /// `CALL SSWTCH (NBIT,N)` — returns `N`.
    fn sswtch(&mut self, nbit: i32) -> i32;

    /// `WRITE (IOUT,10) SWM,LB(1),LB(2),FILBLK(2),FILBLK(3),FILBLK(4)`.
    fn write_mislabel(&mut self, swm: &str, lb: [i32; 2], fm: i32, fn_: i32, form: i32);

    /// `WRITE (NOUT,60,ERR=70) FIAT(INDEX+1),FIAT(INDEX+2),(FILBLK(I),I=2,7)`.
    fn write_diag8(&mut self, name: [i32; 2], trl: [i32; 6]) -> bool;

    /// `WRITE (NOUT,80,ERR=90) (FILBLK(I),I=2,7)`.
    fn write_diag8_short(&mut self, trl: [i32; 6]) -> bool;
}

/// `SUBROUTINE WRTTRL (FILBLK)`.
///
/// `filblk` is the 7-word trailer, taken in and out. The FIAT entry for
/// `filblk[0]` is updated in `common.fiat`, and any equivalenced entry
/// (same unit control block) gets the same trailer.
pub fn wrttrl<C: WrttrlCalls>(calls: &mut C, common: &mut WrttrlCommon, filblk: &mut [i32; 7]) {
    // WRTTRL WILL NOT CHANGE TRAILER FOR 100 SERIES FILES
    if filblk[0] > 100 && filblk[0] < 199 {
        calls.mesage(-40, filblk[0], NAME);
    }

    // ONLY MATGEN, OPTION 10, SENDS FILE 199 OVER HERE
    if filblk[0] == 199 {
        filblk[0] = 101;
    }

    // THIS 'NEXT TO SIGN' MBIT IS SET BY SDCOMP AND SDCMPS
    let mbit = common.mbit();
    let icfiat = common.icfiat();

    // VERIFY SQUARE AND SYMM. MATRICES
    if common.l8 != 0 && common.l15 != 0 && filblk[6] >= mbit {
        if (filblk[3] == 1 || filblk[3] == 6) && filblk[1] != filblk[2] {
            let lb = calls.fname(filblk[0]);
            calls.write_mislabel(&common.swm, lb, filblk[1], filblk[2], filblk[3]);
            let _ = calls.sswtch(1);
        }
    }

    // SEARCH FIST FOR THE FILE
    let n = (common.fist[1] * 2 + 1) as usize;
    let mut index: Option<usize> = None;
    let mut i = 3usize;
    while i <= n {
        if common.fist[i - 1] == filblk[0] {
            index = Some(common.fist[i] as usize);
            break;
        }
        i += 2;
    }
    let index = match index {
        Some(index) => index,
        None => {
            // CALL MESAGE (-11,FILBLK(1),NAME) is fatal: the Fortran never
            // reaches the code below with an undefined INDEX.
            calls.mesage(-11, filblk[0], NAME);
            return;
        }
    };

    // IF (1) BIT 'NEXT TO SIGN BIT' IS ON IN FILBLK(7), (2) FILBLK(2) AND
    // FILBLK(3), WHICH ARE COLUMN AND ROW, ARE NON ZEROS, AND FILBLK(5),
    // WHICH IS TYPE, IS 1,2,3 OR 4, THE INCOMING TRAILER IS A MATRIX
    // TRAILER. IN THIS CASE FILBLK(7) IS CONVERTED TO A DENSITY
    // PERCENTAGE BEFORE STORING IN THE FIAT.
    if filblk[6] >= mbit {
        let count = filblk[6] - mbit;
        let form = filblk[4];
        if filblk[1] != 0 && filblk[2] != 0 && (1..=4).contains(&form) {
            let fn_ = filblk[1];
            let fm = filblk[2];
            let denom = ((fn_ * fm) as f32) * WORDS[(form - 1) as usize];
            let density = (count as f32 / denom) * 1.0e4f32 + 1.0e-3f32;
            filblk[6] = density as i32;
            if filblk[6] == 0 && filblk[5] != 0 {
                filblk[6] = 1;
            }
        }
    }

    if common.l8 != 0 {
        let trl = [
            filblk[1], filblk[2], filblk[3], filblk[4], filblk[5], filblk[6],
        ];
        let name = [common.fiat[index + 1], common.fiat[index + 2]];
        if !calls.write_diag8(name, trl) {
            // 70 CALL SSWTCH (1,N) / IF (N .EQ. 0) GO TO 100
            if calls.sswtch(1) != 0 {
                let _ = calls.write_diag8_short(trl);
            }
        }
    }

    // IF ICFIAT IS 8, PACK THE TRAILER INFORMATION IN THE FIAT.
    // BEFORE PACKING MAKE SURE NUMBERS ARE POSITIVE AND .LE. 16 BITS.
    //
    // IF ICFIAT IS 11, 6 TRAILER WORDS ARE STORED DIRECTLY INTO 4TH,
    // 5TH, 6TH, 9TH, 10TH AND 11TH WORD OF A FIAT ENTRY
    if icfiat == ICFIAT_DIRECT {
        common.fiat[index + 3] = filblk[1];
        common.fiat[index + 4] = filblk[2];
        common.fiat[index + 5] = filblk[3];
        common.fiat[index + 8] = filblk[4];
        common.fiat[index + 9] = filblk[5];
        common.fiat[index + 10] = filblk[6];
    } else {
        for k in 1..7 {
            filblk[k] = andf(MASK, filblk[k].wrapping_abs());
        }
        common.fiat[index + 3] = orf(filblk[2], lshift(filblk[1], 16));
        common.fiat[index + 4] = orf(filblk[4], lshift(filblk[3], 16));
        common.fiat[index + 5] = orf(filblk[6], lshift(filblk[5], 16));
    }

    // FIND EQUIVALENCED FILES IN FIAT AND WRITE TRAILER ON THEM
    if common.fiat[index] < 0 {
        let iucb = andf(common.fiat[index], MASK);
        let iendf = common.fiat[2] * icfiat - 2;
        // The Fortran loop is 1-based: I = 4 is FIAT(4), the first UCB.
        let mut i = 4;
        while i <= iendf {
            let iu = (i - 1) as usize;
            if common.fiat[iu] < 0 {
                let itucb = andf(common.fiat[iu], MASK);
                if itucb == iucb {
                    common.fiat[iu + 3] = common.fiat[index + 3];
                    common.fiat[iu + 4] = common.fiat[index + 4];
                    common.fiat[iu + 5] = common.fiat[index + 5];
                    if icfiat != ICFIAT_PACKED {
                        common.fiat[iu + 8] = common.fiat[index + 8];
                        common.fiat[iu + 9] = common.fiat[index + 9];
                        common.fiat[iu + 10] = common.fiat[index + 10];
                    }
                }
            }
            i += icfiat;
        }
    }

    // SAVE THE TRAILER IN ISAV IF FILE IS SCRATCH 1
    // (SAVED FOR GINOFILE MODULE, SUBROUTINE GINOFL)
    if filblk[0] != SCRATCH1 {
        return;
    }
    common.isav[0] = common.fiat[index + 3];
    common.isav[1] = common.fiat[index + 4];
    common.isav[2] = common.fiat[index + 5];
    if icfiat != ICFIAT_PACKED {
        common.isav[3] = common.fiat[index + 8];
        common.isav[4] = common.fiat[index + 9];
        common.isav[5] = common.fiat[index + 10];
    }
}

/// `ENTRY RDTRL (FILBK)`.
///
/// Unpacks the three (or six) trailer words stored in the FIAT back into
/// the six trailer words `filbk[1..=6]`. A file that is not in the FIST
/// gets `filbk[0]` negated and nothing else touched — `RDTRL` does not
/// call `MESAGE` for a missing file.
pub fn rdtrl<C: WrttrlCalls>(_calls: &mut C, common: &mut WrttrlCommon, filbk: &mut [i32; 7]) {
    // SEARCH THE FIST FOR THE FILE
    let n = (common.fist[1] * 2 + 1) as usize;
    let mut index: Option<usize> = None;
    let mut i = 3usize;
    while i <= n {
        if common.fist[i - 1] == filbk[0] {
            index = Some(common.fist[i] as usize);
            break;
        }
        i += 2;
    }
    let index = match index {
        Some(index) => index,
        None => {
            // FILE WAS NOT FOUND, SET THE FILE NAME NEGATIVE
            filbk[0] = -filbk[0].wrapping_abs();
            return;
        }
    };

    // CHECK FIAT ENTRY 8 OR 11 WORDS PER ENTRY
    if common.icfiat() == ICFIAT_DIRECT {
        // 11 WORD ENTRY, TRAILER NOT PACKED
        filbk[1] = common.fiat[index + 3];
        filbk[2] = common.fiat[index + 4];
        filbk[3] = common.fiat[index + 5];
        filbk[4] = common.fiat[index + 8];
        filbk[5] = common.fiat[index + 9];
        filbk[6] = common.fiat[index + 10];
    } else {
        // 8 WORD ENTRY, UNPACK THE TRAILER INFORMATION
        filbk[1] = rshift(common.fiat[index + 3], 16);
        filbk[2] = andf(common.fiat[index + 3], MASK);
        filbk[3] = rshift(common.fiat[index + 4], 16);
        filbk[4] = andf(common.fiat[index + 4], MASK);
        filbk[5] = rshift(common.fiat[index + 5], 16);
        filbk[6] = andf(common.fiat[index + 5], MASK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render a BCD word as the four characters `Aw` would print.
    fn a4(w: i32) -> String {
        let b = w.to_le_bytes();
        b.iter().map(|&c| c as char).collect()
    }

    /// The driver's host: reproduces `parity/drivers/wrttrl.f` byte for byte.
    struct Host {
        out: String,
        fist: Vec<i32>,
        fiat: Vec<i32>,
        /// Force the `ERR=` branch of the DIAG-8 `WRITE`.
        diag8_fail: bool,
        /// What `SSWTCH(1,N)` returns on the `ERR=` path.
        sswtch1: i32,
    }

    impl Host {
        fn new() -> Self {
            Host {
                out: String::new(),
                fist: vec![0; 200],
                fiat: vec![0; 200],
                diag8_fail: false,
                sswtch1: 0,
            }
        }
    }

    impl WrttrlCalls for Host {
        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) {
            self.out.push_str(&format!(
                "  MESAGE NO={:>5} PARM={:>6} NAME={:08X} {:08X}\n",
                no, parm, name[0] as u32, name[1] as u32
            ));
        }

        fn fname(&mut self, file: i32) -> [i32; 2] {
            let mut name = [0i32; 2];
            crate::mis::fname::fname(file, &mut name, &self.fist, &self.fiat);
            name
        }

        fn sswtch(&mut self, nbit: i32) -> i32 {
            assert_eq!(nbit, 1, "WRTTRL only asks for DIAG 1");
            self.sswtch1
        }

        fn write_mislabel(&mut self, swm: &str, lb: [i32; 2], fm: i32, fn_: i32, form: i32) {
            self.out.push_str(&format!(
                "{:27}, DATA BLOCK {}{},{:>9} BY{:>8}, IS MIS-LABLED SQUARE OR SYMM.  (FORM={:>3})\n",
                swm,
                a4(lb[0]),
                a4(lb[1]),
                fm,
                fn_,
                form
            ));
            self.out.push_str(
                "     TURN DIAGS 1, 8 AND 15 ON FOR ERROR TRACEBACK\n",
            );
        }

        fn write_diag8(&mut self, name: [i32; 2], trl: [i32; 6]) -> bool {
            if self.diag8_fail {
                return false;
            }
            self.out.push_str(&format!(
                " *** DIAG 8, MESSAGE -- TRAILER FOR DATA BLOCK {}{} =",
                a4(name[0]),
                a4(name[1])
            ));
            for v in trl {
                self.out.push_str(&format!("{:>10}", v));
            }
            self.out.push('\n');
            true
        }

        fn write_diag8_short(&mut self, trl: [i32; 6]) -> bool {
            self.out.push_str("  (");
            for v in trl {
                self.out.push_str(&format!("{:>8}", v));
            }
            self.out.push_str(")\n");
            true
        }
    }

    /// `SUBROUTINE SETUP ( ICF )` from the driver.
    fn setup(common: &mut WrttrlCommon, icf: i32) {
        common.system[23] = icf;
        for k in 0..200 {
            common.fist[k] = 0;
            common.fiat[k] = 0;
        }
        common.fist[1] = 3;
        common.fist[2] = 101;
        common.fist[3] = 3;
        common.fist[4] = 301;
        common.fist[5] = 3 + icf;
        common.fist[6] = 150;
        common.fist[7] = 3 + 2 * icf;
        common.fiat[2] = 3;
        // entry 1: UCB, name
        common.fiat[3] = -5;
        common.fiat[4] = 0x4341_5345; // 'CASE'
        common.fiat[5] = 0x2020_2020;
        // entry 2
        let b = 3 + icf as usize;
        common.fiat[b] = 7;
        common.fiat[b + 1] = 0x3152_4353; // 'SCR1'
        common.fiat[b + 2] = 0x2020_2020;
        // entry 3
        let b = 3 + 2 * icf as usize;
        common.fiat[b] = -5;
        common.fiat[b + 1] = 0x314D_4154; // 'MAT1'
        common.fiat[b + 2] = 0x2020_2020;
    }

    /// `SUBROUTINE CASE ( N,IFIL,A2..A7,ICF )` from the driver.
    fn case(
        host: &mut Host,
        common: &mut WrttrlCommon,
        n: i32,
        ifil: i32,
        a: [i32; 6],
        icf: i32,
    ) {
        let mut filblk = [ifil, a[0], a[1], a[2], a[3], a[4], a[5]];
        host.fist.clone_from(&common.fist);
        host.fiat.clone_from(&common.fiat);
        wrttrl(host, common, &mut filblk);
        host.out.push_str(&format!("CASE {} IN={:>5} OUT=", n, ifil));
        for v in filblk {
            host.out.push_str(&format!("{:>11}", v));
        }
        host.out.push('\n');
        if ifil == 999 {
            return;
        }
        let j = match ifil {
            301 => 2,
            150 => 3,
            _ => 1,
        };
        let b = 3 + (j - 1) * icf as usize;
        host.out.push_str("  FIAT=");
        for k in b..b + icf as usize {
            host.out.push_str(&format!("{:>11}", common.fiat[k]));
        }
        host.out.push('\n');
    }

    fn driver_output() -> String {
        let mut host = Host::new();
        let mut common = WrttrlCommon {
            fist: vec![0; 200],
            fiat: vec![0; 200],
            isav: [0; 6],
            l15: 0,
            l8: 0,
            system: vec![0; 175],
            lout: 6,
            mach: 1,
            swm: "MIS-LABELLED MATRIX WARNING".to_string(),
        };
        common.system[1] = 6;
        common.system[39] = 32;

        // ---- pass 1: ICFIAT = 8, DIAG 8 and 15 off ----
        let icf = 8;
        setup(&mut common, icf);
        common.l8 = 0;
        common.l15 = 0;
        case(&mut host, &mut common, 1, 101, [10, 20, 1, 5, 0, 0], icf);
        case(&mut host, &mut common, 2, 301, [10, 20, 1, 5, 0, 1_073_742_824], icf);
        case(&mut host, &mut common, 3, 199, [3, 4, 2, 1, 0, 0], icf);
        case(&mut host, &mut common, 4, 150, [1, 2, 3, 4, 5, 6], icf);
        case(&mut host, &mut common, 5, 999, [1, 2, 3, 4, 5, 6], icf);

        // ---- pass 2: ICFIAT = 11, DIAG 8 and 15 on ----
        let icf = 11;
        setup(&mut common, icf);
        common.l8 = 1;
        common.l15 = 1;
        case(&mut host, &mut common, 6, 101, [10, 20, 1, 5, 0, 0], icf);
        case(&mut host, &mut common, 7, 101, [10, 20, 1, 1, 0, 1_073_742_824], icf);
        case(&mut host, &mut common, 8, 301, [7, 8, 6, 9, 0, 0], icf);
        // type 5 is outside 1..4, so the density conversion is skipped
        case(&mut host, &mut common, 9, 150, [1, 2, 3, 5, 0, 1_073_742_824], icf);

        // ---- RDTRL round trip ----
        common.l8 = 0;
        common.l15 = 0;
        for k in 0..4 {
            let mut filbk = [0i32; 7];
            filbk[0] = [101, 301, 150, 999][k];
            for j in 1..7 {
                filbk[j] = -777;
            }
            rdtrl(&mut host, &mut common, &mut filbk);
            host.out.push_str(&format!("RDTRL {} FILE={:>5} TRL=", k + 1, filbk[0]));
            for j in 1..7 {
                host.out.push_str(&format!("{:>12}", filbk[j]));
            }
            host.out.push('\n');
        }

        // ---- ISAV after the file-301 save ----
        host.out.push_str("ISAV=");
        for v in common.isav {
            host.out.push_str(&format!("{:>8}", v));
        }
        host.out.push('\n');
        host.out
    }

    #[test]
    fn wrttrl_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("wrttrl_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/wrttrl.txt");
        assert_eq!(got, want, "WRTTRL output differs from Fortran golden");
    }

    /// A minimal common block with one file, for the focused tests.
    fn one_file(icfiat: i32) -> WrttrlCommon {
        let mut common = WrttrlCommon {
            fist: vec![0; 200],
            fiat: vec![0; 200],
            isav: [0; 6],
            l15: 0,
            l8: 0,
            system: vec![0; 175],
            lout: 6,
            mach: 1,
            swm: "MIS-LABELLED MATRIX WARNING".to_string(),
        };
        common.system[1] = 6;
        common.system[23] = icfiat;
        common.system[39] = 32;
        common.fist[1] = 1;
        common.fist[2] = 101;
        common.fist[3] = 3;
        common.fiat[2] = 1;
        common.fiat[3] = 7;
        common.fiat[4] = 0x4341_5345;
        common.fiat[5] = 0x2020_2020;
        common
    }

    #[test]
    fn wrttrl_diag8_err_branch_falls_back_to_the_short_format() {
        let mut common = one_file(ICFIAT_DIRECT);
        common.l8 = 1;
        let mut host = Host::new();
        host.diag8_fail = true;
        host.sswtch1 = 1;
        let mut filblk = [101, 10, 20, 1, 5, 0, 0];
        wrttrl(&mut host, &mut common, &mut filblk);
        assert_eq!(
            host.out,
            "  MESAGE NO=  -40 PARM=   101 NAME=54545257 20204C52\n  (      10      20       1       5       0       0)\n"
        );
    }

    #[test]
    fn wrttrl_diag8_err_branch_is_silent_when_diag1_is_off() {
        let mut common = one_file(ICFIAT_DIRECT);
        common.l8 = 1;
        let mut host = Host::new();
        host.diag8_fail = true;
        host.sswtch1 = 0;
        let mut filblk = [101, 10, 20, 1, 5, 0, 0];
        wrttrl(&mut host, &mut common, &mut filblk);
        assert_eq!(
            host.out,
            "  MESAGE NO=  -40 PARM=   101 NAME=54545257 20204C52\n"
        );
    }

    #[test]
    fn wrttrl_missing_file_is_fatal_and_leaves_the_fiat_alone() {
        let mut common = one_file(ICFIAT_DIRECT);
        let before = common.fiat.clone();
        let mut host = Host::new();
        let mut filblk = [999, 1, 2, 3, 4, 5, 6];
        wrttrl(&mut host, &mut common, &mut filblk);
        assert_eq!(host.out, "  MESAGE NO=  -11 PARM=   999 NAME=54545257 20204C52\n");
        assert_eq!(common.fiat, before);
        // FILBLK is untouched: the fatal call happens before any rewrite.
        assert_eq!(filblk, [999, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn rdtrl_missing_file_negates_the_file_number_only() {
        let mut common = one_file(ICFIAT_DIRECT);
        let mut host = Host::new();
        let mut filbk = [-999, -777, -777, -777, -777, -777, -777];
        rdtrl(&mut host, &mut common, &mut filbk);
        assert_eq!(filbk, [-999, -777, -777, -777, -777, -777, -777]);
        assert_eq!(host.out, "", "RDTRL must not call MESAGE for a miss");

        let mut filbk = [999, -777, -777, -777, -777, -777, -777];
        rdtrl(&mut host, &mut common, &mut filbk);
        assert_eq!(filbk[0], -999);
    }

    #[test]
    fn wrttrl_199_is_rewritten_to_101_without_the_100_series_warning() {
        let mut common = one_file(ICFIAT_DIRECT);
        let mut host = Host::new();
        let mut filblk = [199, 3, 4, 2, 1, 0, 0];
        wrttrl(&mut host, &mut common, &mut filblk);
        assert_eq!(filblk[0], 101);
        assert_eq!(host.out, "", "199 is not in the 101..198 warning range");
    }

    #[test]
    fn wrttrl_density_conversion_truncates_and_keeps_a_nonzero_count() {
        let mut common = one_file(ICFIAT_DIRECT);
        let mut host = Host::new();
        // 1 word of a 10x20 form-1 matrix: 1/(10*20*1.0)*1e4 = 50.0
        let mut filblk = [101, 10, 20, 1, 1, 0, common.mbit() + 1];
        wrttrl(&mut host, &mut common, &mut filblk);
        assert_eq!(filblk[6], 50);

        // A count that rounds to zero is bumped to 1 when FILBLK(6) is set.
        let mut filblk = [101, 10, 20, 1, 1, 7, common.mbit()];
        wrttrl(&mut host, &mut common, &mut filblk);
        assert_eq!(filblk[6], 1);
    }
}
