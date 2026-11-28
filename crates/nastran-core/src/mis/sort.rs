//! Port of `mis/sort.f` — in-core table sort.
//!
//! The Fortran source is a single routine with six entry points:
//!
//! ```text
//!       SUBROUTINE SORT (IDUM,JDUM,NR,KEYWD,Z,NWDS)
//!       ENTRY SORTF (IDUM,JDUM,NR,KEYWD,Z,NWDS)
//!       ENTRY SORTA (IDUM,JDUM,NR,KEYWD,Z,NWDS)
//!       ENTRY SORTA8(IDUM,JDUM,NR,KEYWD,Z,NWDS)
//!       ENTRY SORTA7(IDUM,JDUM,NR,KEYWD,Z,NWDS)
//!       ENTRY SORT2K(IDUM,JDUM,NR,KEYWD,Z,NWDS)
//! ```
//!
//! `Z` is an `NR`-row by `NWDS/NR`-column table stored column-major, and
//! the table is sorted by the `KEYWD`-th row. `SORT` sorts integers,
//! `SORTF` floating point, `SORTA`/`SORTA8`/`SORTA7` BCD words, and
//! `SORT2K` by two integer/real keys. A negative `KEYWD` on `SORT` keeps
//! the original order of duplicate keys by folding the column index into
//! the key before sorting and removing it afterwards.
//!
//! The `COMMON` blocks are not ported as globals: `LQRO`/`NBPW`/`TWO`
//! live in [`SortConfig`], and the error report is delivered through an
//! `emit` callback instead of `WRITE (NOUT,...)`.
//!
//! The Fortran remains the oracle; `parity/golden/sort.txt` is captured
//! from `parity/drivers/sort.f` built against the pinned baseline.

/// `ISORT` selector for the `SORT` entry point (integer keys).
pub const ISORT_INT: i32 = 1;
/// `ISORT` selector for the `SORTF` entry point (floating point keys).
pub const ISORT_FP: i32 = 2;
/// `ISORT` selector for the `SORTA` entry point (4-byte BCD keys).
pub const ISORT_A4: i32 = 3;
/// `ISORT` selector for the `SORTA8` entry point (8-byte BCD keys).
pub const ISORT_A8: i32 = 4;
/// `ISORT` selector for the `SORTA7` entry point (8-byte BCD, skip first).
pub const ISORT_A7: i32 = 5;
/// `ISORT` selector for the `SORT2K` entry point (two keys).
pub const ISORT_2K: i32 = 6;

/// The `COMMON /MACHIN/` and `COMMON /TWO/` words `SORT` reads.
#[derive(Clone, Copy, Debug)]
pub struct SortConfig {
    /// `LQRO` from `COMMON /MACHIN/`; `MOD(LQRO,10) .EQ. 1` selects
    /// reversed BCD byte order.
    pub lqro: i32,
    /// `NBPW` from `COMMON /SYSTEM/`; bits per word.
    pub nbpw: i32,
    /// `TWO(16)` from `COMMON /TWO/`; `TWO(16)` is the overflow guard.
    pub two: [i32; 16],
}

impl Default for SortConfig {
    fn default() -> Self {
        let mut two = [0i32; 16];
        for (i, slot) in two.iter_mut().enumerate() {
            *slot = 1i32 << i;
        }
        SortConfig {
            lqro: 0,
            nbpw: 32,
            two,
        }
    }
}

/// Port of `INTEGER FUNCTION KHRFN1 (WORD1,I,WORD2,J)`.
///
/// Replaces the `I`-th byte of `WORD1` with the `J`-th byte of `WORD2`.
/// Byte 1 is the least significant byte, matching the `CHARACTER*4`
/// equivalence used by the Fortran implementation on a little-endian
/// machine.
pub fn khrfn1(word1: i32, i: i32, word2: i32, j: i32) -> i32 {
    let ii = i.unsigned_abs() as u32;
    let jj = j.unsigned_abs() as u32;
    let shift_i = (ii - 1) * 8;
    let shift_j = (jj - 1) * 8;
    let mask = 0xffu32 << shift_i;
    let src = ((word2 as u32) >> shift_j) & 0xff;
    let dst = (word1 as u32) & !mask;
    (dst | (src << shift_i)) as i32
}

/// 0-based flat index of the 1-based `Z(row, col)` element of an
/// `NR`-row column-major table.
#[inline]
fn z_at(nr: i32, row: i32, col: i32) -> usize {
    ((col - 1) * nr + (row - 1)) as usize
}

/// The two-character `SUBR(ISORT)` tag used by the error report.
fn subr_name(isort: i32) -> &'static str {
    match isort {
        ISORT_INT => "  ",
        ISORT_FP => "F ",
        ISORT_A4 => "A ",
        ISORT_A8 => "A8",
        ISORT_A7 => "A7",
        ISORT_2K => "2K",
        _ => "  ",
    }
}

/// Port of the `280 WRITE (NOUT,290) SUBR(ISORT),NR,KEY,NWDS,NC` report.
fn report_error(
    isort: i32,
    nr: i32,
    key: i32,
    nwds: i32,
    nc: i32,
    emit: &mut dyn FnMut(&str),
) {
    emit(&format!(
        "0*** ERROR IN SORT{:<2}{:>8}{:>8}{:>8}{:>8}\n",
        subr_name(isort),
        nr,
        key,
        nwds,
        nc
    ));
}

/// Port of the `SORT`/`SORTF`/`SORTA`/`SORTA8`/`SORTA7`/`SORT2K` body.
///
/// `isort` selects the entry point, `z` is the flat column-major table,
/// and `emit` receives the `WRITE (NOUT,...)` error reports.
#[allow(clippy::too_many_arguments)]
pub fn sort_impl(
    isort: i32,
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    // 10 IF (NWDS .EQ. 0) GO TO 330
    if nwds == 0 {
        return;
    }
    // IF (IDUM.NE.0 .OR. JDUM.NE.0) GO TO 300
    if idum != 0 || jdum != 0 {
        emit("0*** CALLING ROUTINE SHOULD CALL SORTI\n");
        return;
    }
    let rvsbcd = cfg.lqro % 10 == 1;
    let key = keywd.abs();
    // IF (KEY .GT. NR) GO TO 280
    if key > nr {
        report_error(isort, nr, key, nwds, 0, emit);
        return;
    }
    let nc = nwds / nr;
    // IF (NC*NR .NE. NWDS) GO TO 280
    if nc * nr != nwds {
        report_error(isort, nr, key, nwds, nc, emit);
        return;
    }
    let mut m = nc;

    // Index-adding block: only for integer sort with a negative KEYWD.
    let mut idx_i = 1;
    if isort == ISORT_INT && keywd < 0 {
        if nc >= cfg.two[15] && cfg.nbpw <= 32 {
            shuttle(isort, nr, key, nc, z, idx_i, emit);
            return;
        }
        let j = if cfg.nbpw >= 60 { 62 } else { 30 };
        let two31: i64 = 1i64 << j;
        let limit = (two31 - nc as i64) / nc as i64;
        let mut overflow = false;
        for i in 1..=nc {
            let mut jj = z[z_at(nr, key, i)] as i64;
            if jj.abs() > limit {
                overflow = true;
                idx_i = i;
                break;
            }
            jj = jj * nc as i64 + i as i64;
            let k = if jj < 0 { -(nc as i64) } else { -1 };
            z[z_at(nr, key, i)] = (jj + k) as i32;
        }
        if overflow {
            shuttle(isort, nr, key, nc, z, idx_i, emit);
            return;
        }
    }

    // Modified shell sort.
    let mut j = 0;
    let mut k = 0;
    let mut i = 0;
    let mut n = 0;
    let mut zi = 0;
    let mut zn = 0;
    let mut kk = 0;
    let mut pc = 30;
    loop {
        match pc {
            30 => {
                // M = M/2
                m /= 2;
                if m == 0 {
                    pc = 180;
                    continue;
                }
                j = 1;
                k = nc - m;
                pc = 40;
            }
            40 => {
                i = j;
                pc = 50;
            }
            50 => {
                n = i + m;
                zi = z[z_at(nr, key, i)];
                zn = z[z_at(nr, key, n)];
                // GO TO (60,80,90,90,90,60), ISORT
                pc = match isort {
                    ISORT_INT | ISORT_2K => 60,
                    ISORT_FP => 80,
                    _ => 90,
                };
            }
            60 => {
                // IF (ZI-ZN) 170,70,150
                if zi < zn {
                    pc = 170;
                } else if zi == zn {
                    pc = 70;
                } else {
                    pc = 150;
                }
            }
            70 => {
                // IF (ISORT .EQ. 1) GO TO 170
                if isort == ISORT_INT {
                    pc = 170;
                } else {
                    // IF (Z(KEY+1,I)-Z(KEY+1,N)) 170,170,150
                    let a = z[z_at(nr, key + 1, i)];
                    let b = z[z_at(nr, key + 1, n)];
                    pc = if a > b { 150 } else { 170 };
                }
            }
            80 => {
                // IF (RI-RN) 170,170,150
                let ri = f32::from_bits(zi as u32);
                let rn = f32::from_bits(zn as u32);
                pc = if ri > rn { 150 } else { 170 };
            }
            90 => {
                kk = 1;
                if isort == ISORT_A7 {
                    pc = 110;
                } else {
                    pc = 100;
                }
            }
            100 => {
                // IF (KHRFN1(ZERO,4,ZI,1) - KHRFN1(ZERO,4,ZN,1)) 170,110,150
                let a = khrfn1(0, 4, zi, 1);
                let b = khrfn1(0, 4, zn, 1);
                pc = if a < b {
                    170
                } else if a == b {
                    110
                } else {
                    150
                };
            }
            110 => {
                // IF (.NOT.RVSBCD) IF (KHRFN1(ZI,1,ZERO,4)-KHRFN1(ZN,1,ZERO,4)) 170,140,150
                if !rvsbcd {
                    let a = khrfn1(zi, 1, 0, 4);
                    let b = khrfn1(zn, 1, 0, 4);
                    if a < b {
                        pc = 170;
                        continue;
                    } else if a > b {
                        pc = 150;
                        continue;
                    }
                }
                // IF (KHRFN1(ZERO,4,ZI,2) - KHRFN1(ZERO,4,ZN,2)) 170,120,150
                let a = khrfn1(0, 4, zi, 2);
                let b = khrfn1(0, 4, zn, 2);
                pc = if a < b {
                    170
                } else if a == b {
                    120
                } else {
                    150
                };
            }
            120 => {
                // IF (KHRFN1(ZERO,4,ZI,3) - KHRFN1(ZERO,4,ZN,3)) 170,130,150
                let a = khrfn1(0, 4, zi, 3);
                let b = khrfn1(0, 4, zn, 3);
                pc = if a < b {
                    170
                } else if a == b {
                    130
                } else {
                    150
                };
            }
            130 => {
                // IF (KHRFN1(ZERO,4,ZI,4) - KHRFN1(ZERO,4,ZN,4)) 170,140,150
                let a = khrfn1(0, 4, zi, 4);
                let b = khrfn1(0, 4, zn, 4);
                pc = if a < b {
                    170
                } else if a == b {
                    140
                } else {
                    150
                };
            }
            140 => {
                // IF (ISORT.LE.3 .OR. KK.EQ.2) GO TO 170
                if isort <= ISORT_A4 || kk == 2 {
                    pc = 170;
                } else {
                    zi = z[z_at(nr, key + 1, i)];
                    zn = z[z_at(nr, key + 1, n)];
                    kk = 2;
                    pc = 100;
                }
            }
            150 => {
                // DO 160 L = 1,NR
                for l in 1..=nr {
                    let a = z_at(nr, l, i);
                    let b = z_at(nr, l, n);
                    z.swap(a, b);
                }
                i -= m;
                pc = if i >= 1 { 50 } else { 170 };
            }
            170 => {
                j += 1;
                // IF (J-K) 40,40,30
                pc = if j <= k { 40 } else { 30 };
            }
            180 => {
                // IF (ISORT.NE.1 .OR. KEYWD.GE.0) GO TO 330
                if isort != ISORT_INT || keywd >= 0 {
                    return;
                }
                for i in 1..=nc {
                    let idx = z_at(nr, key, i);
                    z[idx] /= nc;
                }
                return;
            }
            _ => unreachable!("bad SORT pc {}", pc),
        }
    }
}

/// Port of the `200`-`270` shuttle-exchange fallback used when the
/// index-adding integer sort would overflow.
fn shuttle(
    _isort: i32,
    nr: i32,
    key: i32,
    nc: i32,
    z: &mut [i32],
    idx_i: i32,
    _emit: &mut dyn FnMut(&str),
) {
    // 200 IF (I .LE. 1) GO TO 220
    if idx_i > 1 {
        let j = idx_i - 1;
        for i in 1..=j {
            let idx = z_at(nr, key, i);
            z[idx] /= nc;
        }
    }
    // 220 DO 270 II = 2,NC
    for ii in 2..=nc {
        let zi = z[z_at(nr, key, ii)];
        let mut jj = ii - 1;
        // IF (ZI .GE. Z(KEY,JJ)) GO TO 270
        if zi >= z[z_at(nr, key, jj)] {
            continue;
        }
        // 230 JJ = JJ - 1
        loop {
            jj -= 1;
            if jj > 0 {
                let v = z[z_at(nr, key, jj)];
                if zi < v {
                    continue;
                }
            }
            break;
        }
        // 240 JJ = JJ + 2
        jj += 2;
        // DO 260 I = 1,NR
        for i in 1..=nr {
            let temp = z[z_at(nr, i, ii)];
            let mut m = ii;
            // DO 250 J = JJ,II
            for _j in jj..=ii {
                let dst = z_at(nr, i, m);
                let src = z_at(nr, i, m - 1);
                z[dst] = z[src];
                m -= 1;
            }
            z[z_at(nr, i, jj - 1)] = temp;
        }
    }
}

/// `SORT` — table sort by integer.
pub fn sort(
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    sort_impl(ISORT_INT, idum, jdum, nr, keywd, z, nwds, cfg, emit);
}

/// `SORTF` — table sort by floating point number.
pub fn sortf(
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    sort_impl(ISORT_FP, idum, jdum, nr, keywd, z, nwds, cfg, emit);
}

/// `SORTA` — table sort by 4-byte BCD words.
pub fn sorta(
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    sort_impl(ISORT_A4, idum, jdum, nr, keywd, z, nwds, cfg, emit);
}

/// `SORTA8` — table sort by 8-byte BCD words.
pub fn sorta8(
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    sort_impl(ISORT_A8, idum, jdum, nr, keywd, z, nwds, cfg, emit);
}

/// `SORTA7` — like `SORTA8` but the leading character is ignored.
pub fn sorta7(
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    sort_impl(ISORT_A7, idum, jdum, nr, keywd, z, nwds, cfg, emit);
}

/// `SORT2K` — two-keyword sort by integer or real keys.
pub fn sort2k(
    idum: i32,
    jdum: i32,
    nr: i32,
    keywd: i32,
    z: &mut [i32],
    nwds: i32,
    cfg: &SortConfig,
    emit: &mut dyn FnMut(&str),
) {
    sort_impl(ISORT_2K, idum, jdum, nr, keywd, z, nwds, cfg, emit);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Emits exactly the text `parity/drivers/sort.f` writes.
    fn driver_output() -> String {
        let cfg = SortConfig::default();
        let mut out = String::new();
        let mut z = [0i32; 64];
        let mut emit = |_s: &str| {};

        // CASE 1: 3 rows x 3 columns, sort by row 1.
        let (nr, nwds, keywd) = (3, 9, 1);
        z[0] = 3;
        z[1] = 30;
        z[2] = 300;
        z[3] = 1;
        z[4] = 10;
        z[5] = 100;
        z[6] = 2;
        z[7] = 20;
        z[8] = 200;
        sort(0, 0, nr, keywd, &mut z, nwds, &cfg, &mut emit);
        out.push_str(&format!("CASE 1 NR={:>3} NWDS={:>3} KEYWD={:>3}\n", nr, nwds, keywd));
        out.push_str(&format_z(&z, nwds));

        // CASE 2: 2 rows x 3 columns, sort by row 2.
        let (nr, nwds, keywd) = (2, 6, 2);
        z[0] = 5;
        z[1] = 50;
        z[2] = 4;
        z[3] = 40;
        z[4] = 6;
        z[5] = 60;
        sort(0, 0, nr, keywd, &mut z, nwds, &cfg, &mut emit);
        out.push_str(&format!("CASE 2 NR={:>3} NWDS={:>3} KEYWD={:>3}\n", nr, nwds, keywd));
        out.push_str(&format_z(&z, nwds));

        // CASE 3: NWDS = 0 -> immediate return.
        let (nr, nwds, keywd) = (3, 0, 1);
        sort(0, 0, nr, keywd, &mut z, nwds, &cfg, &mut emit);
        out.push_str(&format!("CASE 3 NR={:>3} NWDS={:>3} KEYWD={:>3}\n", nr, nwds, keywd));
        out.push_str(&format_z(&z, 3));

        // CASE 4: 4 rows x 2 columns, sort by row 1, duplicates.
        let (nr, nwds, keywd) = (4, 8, 1);
        z[0] = 2;
        z[1] = 20;
        z[2] = 21;
        z[3] = 11;
        z[4] = 1;
        z[5] = 10;
        z[6] = 12;
        z[7] = 13;
        sort(0, 0, nr, keywd, &mut z, nwds, &cfg, &mut emit);
        out.push_str(&format!("CASE 4 NR={:>3} NWDS={:>3} KEYWD={:>3}\n", nr, nwds, keywd));
        out.push_str(&format_z(&z, nwds));

        out
    }

    /// `'Z ',8I6` with a newline every 8 values.
    fn format_z(z: &[i32], nwds: i32) -> String {
        let mut s = String::new();
        let n = nwds as usize;
        let mut i = 0;
        while i < n {
            s.push_str("Z ");
            let end = (i + 8).min(n);
            for v in &z[i..end] {
                s.push_str(&format!("{:>6}", v));
            }
            s.push('\n');
            i = end;
        }
        s
    }

    #[test]
    fn sort_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("sort_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/sort.txt");
        assert_eq!(got, want, "SORT output differs from Fortran golden");
    }

    #[test]
    fn khrfn1_replaces_byte() {
        // KHRFN1(0x11223344, 3, 0xAABBCCDD, 2) -> byte 3 of word1
        // becomes byte 2 of word2 (0xCC).
        let got = khrfn1(0x1122_3344, 3, 0xAABB_CCDDu32 as i32, 2);
        assert_eq!(got, 0x11CC_3344);
    }

    #[test]
    fn sort_rejects_nonzero_idum() {
        let cfg = SortConfig::default();
        let mut z = [0i32; 4];
        let mut msgs = String::new();
        let mut emit = |s: &str| msgs.push_str(s);
        sort(1, 0, 2, 1, &mut z, 4, &cfg, &mut emit);
        assert_eq!(msgs, "0*** CALLING ROUTINE SHOULD CALL SORTI\n");
    }

    #[test]
    fn sort_reports_bad_keywd() {
        let cfg = SortConfig::default();
        let mut z = [0i32; 4];
        let mut msgs = String::new();
        let mut emit = |s: &str| msgs.push_str(s);
        sort(0, 0, 2, 5, &mut z, 4, &cfg, &mut emit);
        assert_eq!(msgs, "0*** ERROR IN SORT         2       5       4       0\n");
    }
}
