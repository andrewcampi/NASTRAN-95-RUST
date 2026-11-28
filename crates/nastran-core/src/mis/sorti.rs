//! Port of `mis/sorti.f` — `SUBROUTINE SORTI (INPFL,OUTFL,NWDS,KEYWRD,L,NX)`
//! with `ENTRY SORTI2 (INPFL,OUTFL,NWDS,KEYWRD,L,NX)`.
//!
//! Fortran source (oracle, `vendor/nastran95/mis/sorti.f`), in-core path:
//!
//! ```fortran
//!    10 KEYWD = IABS(KEYWRD)
//!       NNN   = NX
//!       IF (NNN .LT. NWDS) GO TO 350
//!       J = 30
//!       IF (NBPW .GE. 60) J = 62
//!       TWO31 = 2**J
//!       IF (INPFL .EQ. 0) GO TO 30
//!    30 LEN = NNN/NWDS
//!       IF (LEN*NWDS .NE. NNN) GO TO 365
//!       M = LEN
//!       IF (KEYWRD .GE. 0) GO TO 40
//!       IF (LEN.GE.TWO(16) .AND. NBPW.LE.32) GO TO 130
//!       LIMIT = (TWO31-LEN)/LEN
//!       DO 35 I = 1,LEN
//!       J = L(KEYWD,I)
//!       IF (IABS(J) .GT. LIMIT) GO TO 124
//!       J = J*LEN + I
//!       K = -1
//!       IF (J .LT. 0) K = -LEN
//!    35 L(KEYWD,I) = J + K
//!       IF (KEY2 .EQ. 1) GO TO 40
//!       DO 37 I = 1,LEN
//!       J = L(KEYWD+1,I)
//!       IF (IABS(J) .GT. LIMIT) GO TO 120
//!       J = J*LEN + I
//!       K = -1
//!       IF (J .LT. 0) K = -LEN
//!    37 L(KEYWD+1,I) = J + K
//!    40 M = M/2
//!       IF (M .EQ. 0) GO TO 110
//!       J = 1
//!       K = LEN - M
//!    45 I = J
//!    50 N = I + M
//!       IF (L(KEYWD,I)-L(KEYWD,N)) 105, 60,95
//!    60 IF (KEY2 .EQ. 1) GO TO 105
//!       IF (L(KEYWD+1,I)-L(KEYWD+1,N)) 105,105,95
//!    95 DO 100 R = 1,NWDS
//!       TEMP   = L(R,I)
//!       L(R,I) = L(R,N)
//!   100 L(R,N) = TEMP
//!       I = I - M
//!       IF (I .GE. 1) GO TO 50
//!   105 J = J + 1
//!       IF (J-K) 45,45,40
//!   110 IF (KEYWRD .GE. 0) GO TO 160
//!       DO 115 I = 1,LEN
//!       L(KEYWD,I) = L(KEYWD,I)/LEN
//!       IF (KEY2 .EQ. 2) L(KEYWD+1,I) = L(KEYWD+1,I)/LEN
//!   115 CONTINUE
//!       GO TO 160
//!   120 IF (I .LE. 1) GO TO 123
//!       J = I - 1
//!       DO 121 I = 1,J
//!   121 L(KEYWD+1,I) = L(KEYWD+1,I)/LEN
//!   123 I = LEN
//!   124 IF (I .LE. 1) GO TO 130
//!       J = I - 1
//!       DO 125 I = 1,J
//!   125 L(KEYWD,I) = L(KEYWD,I)/LEN
//!   130 DO 155 II = 2,LEN
//!       JJ = II - 1
//!       IF (L(KEYWD,II)-L(KEYWD,JJ)) 135,133,155
//!   133 IF (KEY2 .EQ. 1) GO TO 155
//!       IF (L(KEYWD+1,II) .GE. L(KEYWD+1,JJ)) GO TO 155
//!   135 JJ = JJ - 1
//!       IF (JJ .LE. 0) GO TO 140
//!       IF (L(KEYWD,II)-L(KEYWD,JJ)) 135,137,140
//!   137 IF (KEY2 .EQ. 2) IF (L(KEYWD+1,II)-L(KEYWD+1,JJ)) 135,140,140
//!   140 JJ = JJ + 2
//!       DO 150 I = 1,NWDS
//!       TEMP = L(I,II)
//!       M = II
//!       DO 145 J = JJ,II
//!       L(I,M) = L(I,M-1)
//!   145 M = M - 1
//!   150 L(I,JJ-1) = TEMP
//!   155 CONTINUE
//!   160 IF (INPFL .EQ. 0) GO TO 350
//!   350 RETURN
//!   365 J = -37
//!       GO TO  500
//!   500 CALL MESAGE (J,FILE,SUBR)
//! ```
//!
//! Behaviour, reproduced exactly:
//!   * `L` is a `NWDS`-row table with `LEN = NX/NWDS` entries; the sort is
//!     in place and every row of an entry moves with its key row;
//!   * `KEYWRD >= 0` selects the plain (unstable) modified shell sort on
//!     `L(KEYWD,*)`, with `L(KEYWD+1,*)` as the secondary key when `KEY2 = 2`;
//!   * `KEYWRD < 0` asks for a *stable* integer sort. The original decorates
//!     each key with its entry index (`J*LEN + I`, offset by `-LEN` for
//!     negative keys so that truncating division restores `J`), runs the same
//!     shell sort, and divides the indices out again. If a key would overflow
//!     the decoration, or if `LEN >= TWO(16)` on a 32-bit word machine, it
//!     falls back to the shuttle-exchange insertion sort at label 130, which
//!     is stable by construction;
//!   * the shell-sort pass structure (`M = LEN/2`, `M = M/2`, the `J`/`K`
//!     window and the `I = I - M` back-off) is part of the observable
//!     behaviour: it decides where entries with equal keys end up, so it is
//!     reproduced statement by statement rather than replaced by a library
//!     sort;
//!   * `NX < NWDS` returns immediately without touching `L` (label 350);
//!   * `NX` not a multiple of `NWDS` is error `-37` (label 365) and leaves
//!     `L` untouched.
//!
//! Integration shape: the Fortran reads two machine constants from labelled
//! `COMMON` — `NBPW` from `/SYSTEM/` and `TWO(16)` from `/TWO/`. They are not
//! ported as globals; [`SortiEnv`] carries them, so the caller states the
//! machine it is emulating. `BTSTRP` sets only `TWO(1)`, so in the baseline
//! binary `TWO(16)` is zero and the `LEN.GE.TWO(16)` test is always true on a
//! 32-bit word machine; `parity/drivers/sorti.f` exercises both that
//! environment and the intended `TWO(16) = 65536` one.
//!
//! Not ported: the file-sort path (`INPFL != 0`, labels 20-340). It needs the
//! NASTRAN GINO `OPEN`/`READ`/`WRITE`/`CLOSE` modules, the `/SETUP/` scratch
//! file table and the Fibonacci merge phase, none of which are in this
//! ticket. [`sorti`] and [`sorti2`] return [`SortiError::FileSortNotPorted`]
//! for `INPFL != 0` instead of silently doing something else.
//!
//! Indexing: `L(R,I)` is `l[(r - 1) + (i - 1) * nwds]` (Fortran column-major
//! order), so the flat slice is the same memory the Fortran sees. All
//! arithmetic is `i32` like the Fortran `INTEGER`; the two places where the
//! original can wrap (`J*LEN + I` and the key differences in the arithmetic
//! `IF`s) use wrapping operations, matching the Fortran's silent wrap.

/// The machine constants `SORTI` reads from labelled `COMMON`.
///
/// * `nbpw` is `NBPW` from `COMMON /SYSTEM/` — bits per word. It selects
///   `TWO31 = 2**30` (`nbpw < 60`) or `2**62` (`nbpw >= 60`) and, together
///   with `two16`, decides whether a negative `KEYWRD` can decorate keys.
/// * `two16` is `TWO(16)` from `COMMON /TWO/` — nominally `2**16`. The
///   baseline binary never sets it (only `TWO(1)` is set by `BTSTRP`), so it
///   is zero there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortiEnv {
    /// `NBPW` — bits per word.
    pub nbpw: i32,
    /// `TWO(16)` — nominally `2**16`.
    pub two16: i32,
}

impl SortiEnv {
    /// The environment of the pinned baseline binary: `MACH = 7` (SUN
    /// SOLARIS) gives `NBPW = 32`, and `TWO(16)` is never assigned, so it is
    /// zero.
    pub const BASELINE: SortiEnv = SortiEnv { nbpw: 32, two16: 0 };

    /// The same 32-bit word machine with the intended `TWO(16) = 2**16`,
    /// which lets a negative `KEYWRD` take the index-decoration path.
    pub const TWO16_SET: SortiEnv = SortiEnv {
        nbpw: 32,
        two16: 65536,
    };
}

/// The `MESAGE` codes `SORTI` can raise on the in-core path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortiError {
    /// `J = -8` (label 360): not enough core for the file-sort buffers.
    /// Unreachable from the in-core path, kept for completeness.
    NotEnoughCore,
    /// `J = -37` (label 365): `NX` is not a multiple of `NWDS`.
    NotMultipleOfNwds,
    /// `INPFL != 0`: the file-sort path is not ported (see the module docs).
    FileSortNotPorted,
}

impl SortiError {
    /// The `J` value the Fortran passes to `MESAGE`.
    pub fn mesage_code(self) -> i32 {
        match self {
            SortiError::NotEnoughCore => -8,
            SortiError::NotMultipleOfNwds => -37,
            // No Fortran counterpart: the file path is simply not ported.
            SortiError::FileSortNotPorted => 0,
        }
    }
}
/// `L(R,I)` of the Fortran `L(NWDS,2)` dummy, in the flat column-major
/// slice: row `r` (1-based) of entry `i` (1-based).
#[inline]
fn at(nwds: i32, r: i32, i: i32) -> usize {
    ((r - 1) + (i - 1) * nwds) as usize
}

/// Port of `SUBROUTINE SORTI (INPFL,OUTFL,NWDS,KEYWRD,L,NX)` — single-key
/// sort (`KEY2 = 1`).
///
/// `l` is the flat `L(NWDS,2)` table in Fortran column-major order, i.e.
/// `L(r,i) == l[(r - 1) + (i - 1) * nwds]`, with `1 <= r <= nwds` and
/// `1 <= i <= nx / nwds`. It is sorted in place.
///
/// `outfl` is only read by the file-sort copy phase (label 320) and is
/// therefore unused here; it is kept in the signature so the call sites read
/// like the Fortran.
///
/// # Errors
///
/// * [`SortiError::NotMultipleOfNwds`] if `nx` is not a multiple of `nwds`
///   (Fortran `J = -37`); `l` is left untouched.
/// * [`SortiError::FileSortNotPorted`] if `inpfl != 0`.
///
/// # Panics
///
/// Panics if `l` is shorter than `nx` words, or if `keywrd.abs() + 1` exceeds
/// `nwds` for a two-key sort (the Fortran would read/write out of bounds).
pub fn sorti(
    inpfl: i32,
    outfl: i32,
    nwds: i32,
    keywrd: i32,
    l: &mut [i32],
    nx: i32,
    env: &SortiEnv,
) -> Result<(), SortiError> {
    // OUTFL is only used by the file-sort copy phase at label 320.
    let _ = outfl;
    sort(inpfl, 1, nwds, keywrd, l, nx, env)
}

/// Port of `ENTRY SORTI2 (INPFL,OUTFL,NWDS,KEYWRD,L,NX)` — two-key sort
/// (`KEY2 = 2`). Same arguments and errors as [`sorti`]; the secondary key is
/// row `keywrd.abs() + 1`.
pub fn sorti2(
    inpfl: i32,
    outfl: i32,
    nwds: i32,
    keywrd: i32,
    l: &mut [i32],
    nx: i32,
    env: &SortiEnv,
) -> Result<(), SortiError> {
    let _ = outfl;
    sort(inpfl, 2, nwds, keywrd, l, nx, env)
}
/// Where the shuttle-exchange sort at label 130 is entered from.
///
/// The three entries differ only in how much of the index decoration has to
/// be divided out again before the sort starts.
#[derive(Debug, Clone, Copy)]
enum ShuttleEntry {
    /// `GO TO 120` from the secondary-key decoration loop: undo the
    /// secondary-key decoration for `1..i-1`, then the primary-key
    /// decoration for `1..len`.
    From120 { i: i32 },
    /// `GO TO 124` from the primary-key decoration loop: undo the
    /// primary-key decoration for `1..i-1`.
    From124 { i: i32 },
    /// `GO TO 130` directly: nothing to undo.
    From130,
}

/// The in-core body shared by [`sorti`] and [`sorti2`].
///
/// `key2` is the Fortran `KEY2` (1 for `SORTI`, 2 for `SORTI2`).
fn sort(
    inpfl: i32,
    key2: i32,
    nwds: i32,
    keywrd: i32,
    l: &mut [i32],
    nx: i32,
    env: &SortiEnv,
) -> Result<(), SortiError> {
    // 10 KEYWD = IABS(KEYWRD)
    let keywd = keywrd.abs();
    // NNN = NX
    let nnn = nx;
    // IF (NNN .LT. NWDS) GO TO 350
    if nnn < nwds {
        return Ok(());
    }
    // J = 30 / IF (NBPW .GE. 60) J = 62 / TWO31 = 2**J
    //
    // On a 60-bit word machine TWO31 is 2**62, which does not fit in the
    // Fortran INTEGER; it is carried in i64 so the LIMIT comparison below is
    // well defined there too. On the 32-bit baseline it is 2**30.
    let two31: i64 = if env.nbpw >= 60 {
        1i64 << 62
    } else {
        1i64 << 30
    };
    // IF (INPFL .EQ. 0) GO TO 30
    if inpfl != 0 {
        return Err(SortiError::FileSortNotPorted);
    }
    // 30 LEN = NNN/NWDS
    let len = nnn / nwds;
    // IF (LEN*NWDS .NE. NNN) GO TO 365
    if len * nwds != nnn {
        return Err(SortiError::NotMultipleOfNwds);
    }
    let mut m = len;
    // IF (KEYWRD .GE. 0) GO TO 40
    if keywrd < 0 {
        // IF (LEN.GE.TWO(16) .AND. NBPW.LE.32) GO TO 130
        //
        // A table too long to decorate goes straight to the shuttle
        // exchange, which is stable without any index decoration.
        if len >= env.two16 && env.nbpw <= 32 {
            return shuttle(l, nwds, keywd, key2, len, ShuttleEntry::From130);
        }
        {
            // LIMIT = (TWO31-LEN)/LEN
            let limit = (two31 - len as i64) / len as i64;
            // DO 35 I = 1,LEN
            let mut i = 1;
            while i <= len {
                // J = L(KEYWD,I)
                let j = l[at(nwds, keywd, i)];
                // IF (IABS(J) .GT. LIMIT) GO TO 124
                if (j as i64).abs() > limit {
                    return shuttle(l, nwds, keywd, key2, len, ShuttleEntry::From124 { i });
                }
                // J = J*LEN + I / K = -1 / IF (J .LT. 0) K = -LEN
                let j = j.wrapping_mul(len).wrapping_add(i);
                let k = if j < 0 { -len } else { -1 };
                // 35 L(KEYWD,I) = J + K
                l[at(nwds, keywd, i)] = j.wrapping_add(k);
                i += 1;
            }
            // IF (KEY2 .EQ. 1) GO TO 40
            if key2 != 1 {
                // DO 37 I = 1,LEN
                let mut i = 1;
                while i <= len {
                    // J = L(KEYWD+1,I)
                    let j = l[at(nwds, keywd + 1, i)];
                    // IF (IABS(J) .GT. LIMIT) GO TO 120
                    if (j as i64).abs() > limit {
                        return shuttle(l, nwds, keywd, key2, len, ShuttleEntry::From120 { i });
                    }
                    // J = J*LEN + I / K = -1 / IF (J .LT. 0) K = -LEN
                    let j = j.wrapping_mul(len).wrapping_add(i);
                    let k = if j < 0 { -len } else { -1 };
                    // 37 L(KEYWD+1,I) = J + K
                    l[at(nwds, keywd + 1, i)] = j.wrapping_add(k);
                    i += 1;
                }
            }
        }
    }

    // 40 M = M/2
    loop {
        m /= 2;
        // IF (M .EQ. 0) GO TO 110
        if m == 0 {
            break;
        }
        // J = 1 / K = LEN - M
        let mut j = 1;
        let k = len - m;
        loop {
            // 45 I = J
            let mut i = j;
            loop {
                // 50 N = I + M
                let n = i + m;
                // IF (L(KEYWD,I)-L(KEYWD,N)) 105, 60,95
                let d = l[at(nwds, keywd, i)].wrapping_sub(l[at(nwds, keywd, n)]);
                let swap = if d < 0 {
                    // -> 105
                    false
                } else if d == 0 {
                    // 60 IF (KEY2 .EQ. 1) GO TO 105
                    if key2 == 1 {
                        false
                    } else {
                        // IF (L(KEYWD+1,I)-L(KEYWD+1,N)) 105,105,95
                        let d2 = l[at(nwds, keywd + 1, i)].wrapping_sub(l[at(nwds, keywd + 1, n)]);
                        d2 > 0
                    }
                } else {
                    // -> 95
                    true
                };
                // 105
                if !swap {
                    break;
                }
                // 95 DO 100 R = 1,NWDS / TEMP = L(R,I) / L(R,I) = L(R,N) /
                // 100 L(R,N) = TEMP
                for r in 1..=nwds {
                    let temp = l[at(nwds, r, i)];
                    l[at(nwds, r, i)] = l[at(nwds, r, n)];
                    l[at(nwds, r, n)] = temp;
                }
                // I = I - M / IF (I .GE. 1) GO TO 50
                i -= m;
                if i < 1 {
                    break;
                }
            }
            // 105 J = J + 1 / IF (J-K) 45,45,40
            j += 1;
            if j - k > 0 {
                // -> 40, next pass
                break;
            }
        }
    }

    // 110 IF (KEYWRD .GE. 0) GO TO 160
    if keywrd < 0 {
        // DO 115 I = 1,LEN / L(KEYWD,I) = L(KEYWD,I)/LEN /
        // IF (KEY2 .EQ. 2) L(KEYWD+1,I) = L(KEYWD+1,I)/LEN
        for i in 1..=len {
            l[at(nwds, keywd, i)] /= len;
            if key2 == 2 {
                l[at(nwds, keywd + 1, i)] /= len;
            }
        }
    }
    // 160 IF (INPFL .EQ. 0) GO TO 350 / 350 RETURN
    Ok(())
}
/// The shuttle-exchange insertion sort at label 130, entered from one of the
/// three places the decoration loop can give up on.
///
/// This is the original NASTRAN sorter: stable by construction, because an
/// entry is only moved past another when its key is strictly smaller.
fn shuttle(
    l: &mut [i32],
    nwds: i32,
    keywd: i32,
    key2: i32,
    len: i32,
    entry: ShuttleEntry,
) -> Result<(), SortiError> {
    match entry {
        // 120 IF (I .LE. 1) GO TO 123 / J = I - 1 / DO 121 I = 1,J /
        // 121 L(KEYWD+1,I) = L(KEYWD+1,I)/LEN
        ShuttleEntry::From120 { i } => {
            if i > 1 {
                let j = i - 1;
                for ii in 1..=j {
                    l[at(nwds, keywd + 1, ii)] /= len;
                }
            }
            // 123 I = LEN / 124 IF (I .LE. 1) GO TO 130 / J = I - 1 /
            // DO 125 I = 1,J / 125 L(KEYWD,I) = L(KEYWD,I)/LEN
            if len > 1 {
                let j = len - 1;
                for ii in 1..=j {
                    l[at(nwds, keywd, ii)] /= len;
                }
            }
        }
        // 124 IF (I .LE. 1) GO TO 130 / J = I - 1 / DO 125 I = 1,J /
        // 125 L(KEYWD,I) = L(KEYWD,I)/LEN
        ShuttleEntry::From124 { i } => {
            if i > 1 {
                let j = i - 1;
                for ii in 1..=j {
                    l[at(nwds, keywd, ii)] /= len;
                }
            }
        }
        // 130
        ShuttleEntry::From130 => {}
    }

    // 130 DO 155 II = 2,LEN
    for ii in 2..=len {
        // JJ = II - 1
        let mut jj = ii - 1;
        // IF (L(KEYWD,II)-L(KEYWD,JJ)) 135,133,155
        let d = l[at(nwds, keywd, ii)].wrapping_sub(l[at(nwds, keywd, jj)]);
        if d > 0 {
            // -> 155
            continue;
        }
        if d == 0 {
            // 133 IF (KEY2 .EQ. 1) GO TO 155
            if key2 == 1 {
                continue;
            }
            // IF (L(KEYWD+1,II) .GE. L(KEYWD+1,JJ)) GO TO 155
            if l[at(nwds, keywd + 1, ii)] >= l[at(nwds, keywd + 1, jj)] {
                continue;
            }
        }
        // 135 JJ = JJ - 1 / IF (JJ .LE. 0) GO TO 140 /
        // IF (L(KEYWD,II)-L(KEYWD,JJ)) 135,137,140
        loop {
            jj -= 1;
            if jj <= 0 {
                break;
            }
            let d = l[at(nwds, keywd, ii)].wrapping_sub(l[at(nwds, keywd, jj)]);
            if d < 0 {
                // -> 135
                continue;
            }
            if d > 0 {
                // -> 140
                break;
            }
            // 137 IF (KEY2 .EQ. 2) IF (L(KEYWD+1,II)-L(KEYWD+1,JJ)) 135,140,140
            if key2 == 2 {
                let d2 = l[at(nwds, keywd + 1, ii)].wrapping_sub(l[at(nwds, keywd + 1, jj)]);
                if d2 < 0 {
                    // -> 135
                    continue;
                }
            }
            // -> 140
            break;
        }
        // 140 JJ = JJ + 2
        jj += 2;
        // DO 150 I = 1,NWDS / TEMP = L(I,II) / M = II /
        // DO 145 J = JJ,II / L(I,M) = L(I,M-1) / 145 M = M - 1 /
        // 150 L(I,JJ-1) = TEMP
        for r in 1..=nwds {
            let temp = l[at(nwds, r, ii)];
            let mut m = ii;
            for _j in jj..=ii {
                l[at(nwds, r, m)] = l[at(nwds, r, m - 1)];
                m -= 1;
            }
            l[at(nwds, r, jj - 1)] = temp;
        }
    }
    // 160 IF (INPFL .EQ. 0) GO TO 350 / 350 RETURN
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Formats one driver record exactly like the Fortran `FORMAT(A6,21I12)`:
    /// the tag right-justified in 6 columns (the `A` edit descriptor
    /// right-justifies character data), then each value right-justified in a
    /// 12-column `I12` field.
    fn line(tag: &str, values: &[i32]) -> String {
        let mut s = format!("{:>6}", tag);
        for v in values {
            s.push_str(&format!("{:>12}", v));
        }
        s
    }

    /// The fixed key table of `parity/drivers/sorti.f` (`DATA KEYS`).
    const KEYS: [i32; 12] = [5, 3, 9, 1, 7, 3, 8, 1, 6, 2, 4, 0];

    /// Port of the driver's `SUBROUTINE FILL`: zero the table, put `KEYS` in
    /// row `key`, and `r*1000 + i` in every other row so a wrong row or a
    /// wrong entry shows up in the golden.
    fn fill(nwds: i32, nx: i32, key: i32) -> Vec<i32> {
        let len = nx / nwds;
        let mut l = vec![0i32; (nwds * 20) as usize];
        for i in 1..=len {
            l[at(nwds, key, i)] = KEYS[(i - 1) as usize];
        }
        for r in 1..=nwds {
            if r == key {
                continue;
            }
            for i in 1..=len {
                l[at(nwds, r, i)] = r * 1000 + i;
            }
        }
        l
    }

    /// Emits the same fixed-format text as `parity/drivers/sorti.f`.
    fn driver_output() -> String {
        let mut out = String::new();

        // CASE 1: SORTI, KEYWRD = 1, NWDS = 2, NX = 20, duplicate keys.
        let mut la = fill(2, 20, 1);
        sorti(0, 0, 2, 1, &mut la, 20, &SortiEnv::BASELINE).unwrap();
        out.push_str(&line("CASE1", &la[..20]));
        out.push('\n');

        // CASE 2: SORTI, KEYWRD = 2, NWDS = 3, NX = 18, key in row 2.
        let mut lb = fill(3, 18, 2);
        sorti(0, 0, 3, 2, &mut lb, 18, &SortiEnv::BASELINE).unwrap();
        out.push_str(&line("CASE2", &lb[..18]));
        out.push('\n');

        // CASE 3: SORTI2, KEYWRD = 1, NWDS = 3, NX = 18, duplicate first keys.
        let mut lb = fill(3, 18, 1);
        sorti2(0, 0, 3, 1, &mut lb, 18, &SortiEnv::BASELINE).unwrap();
        out.push_str(&line("CASE3", &lb[..18]));
        out.push('\n');

        // CASE 4: SORTI, KEYWRD = -1, NWDS = 2, NX = 20, ENV A -- TWO(16) = 0
        // sends it to the shuttle exchange (label 130).
        let mut la = fill(2, 20, 1);
        sorti(0, 0, 2, -1, &mut la, 20, &SortiEnv::BASELINE).unwrap();
        out.push_str(&line("CASE4", &la[..20]));
        out.push('\n');

        // CASE 5: SORTI, KEYWRD = -1, NWDS = 2, NX = 20, ENV B -- TWO(16) =
        // 65536, so the keys are decorated, shell sorted and undecorated.
        let mut la = fill(2, 20, 1);
        sorti(0, 0, 2, -1, &mut la, 20, &SortiEnv::TWO16_SET).unwrap();
        out.push_str(&line("CASE5", &la[..20]));
        out.push('\n');

        // CASE 6: SORTI2, KEYWRD = -1, NWDS = 3, NX = 18, ENV B -- both key
        // rows decorated.
        let mut lb = fill(3, 18, 1);
        sorti2(0, 0, 3, -1, &mut lb, 18, &SortiEnv::TWO16_SET).unwrap();
        out.push_str(&line("CASE6", &lb[..18]));
        out.push('\n');

        // CASE 7: NX = 1 < NWDS = 2 -- immediate return, L untouched.
        let mut la = fill(2, 20, 1);
        sorti(0, 0, 2, 1, &mut la, 1, &SortiEnv::BASELINE).unwrap();
        out.push_str(&line("CASE7", &la[..6]));
        out.push('\n');

        // CASE 8: NX = 11 is not a multiple of NWDS = 2 -- error -37, L
        // untouched.
        let mut la = fill(2, 20, 1);
        let err = sorti(0, 0, 2, 1, &mut la, 11, &SortiEnv::BASELINE).unwrap_err();
        out.push_str(&line("MESAGE", &[err.mesage_code()]));
        out.push('\n');
        out.push_str(&line("CASE8", &la[..6]));
        out.push('\n');

        // CASE 9: KEYWRD = -1, ENV B, but one key is too large to decorate
        // (|J| > LIMIT = (2**30-LEN)/LEN), so the primary-key decoration loop
        // gives up at label 124: it divides out the indices it already added
        // and falls into the shuttle exchange.
        let mut la = fill(2, 20, 1);
        la[at(2, 1, 3)] = 200_000_000;
        sorti(0, 0, 2, -1, &mut la, 20, &SortiEnv::TWO16_SET).unwrap();
        out.push_str(&line("CASE9", &la[..20]));
        out.push('\n');

        // CASE 10: SORTI2, KEYWRD = -1, ENV B, with an oversized secondary
        // key, so the secondary-key decoration loop gives up at label 120: it
        // divides out the secondary indices, then the primary ones, then
        // shuttles. Note that label 124 divides out `1..LEN-1` only, so the
        // last primary key stays decorated -- the golden pins that quirk.
        let mut lb = fill(3, 18, 1);
        lb[at(3, 2, 4)] = 200_000_000;
        sorti2(0, 0, 3, -1, &mut lb, 18, &SortiEnv::TWO16_SET).unwrap();
        out.push_str(&line("CASE10", &lb[..18]));
        out.push('\n');

        out
    }

    /// The Rust port must reproduce the Fortran golden byte for byte.
    #[test]
    fn sorti_matches_fortran_golden() {
        let got = driver_output();
        let want = include_str!("../../../../parity/golden/sorti.txt");
        assert_eq!(got, want, "SORTI output diverges from Fortran golden");
    }

    /// `NX < NWDS` returns before touching `L` (label 350).
    #[test]
    fn nx_below_nwds_is_a_noop() {
        let mut l = fill(2, 20, 1);
        let before = l.clone();
        sorti(0, 0, 2, 1, &mut l, 1, &SortiEnv::BASELINE).unwrap();
        assert_eq!(l, before);
    }

    /// `NX` not a multiple of `NWDS` is `MESAGE -37` and leaves `L` alone.
    #[test]
    fn nx_not_multiple_of_nwds_is_minus_37() {
        let mut l = fill(2, 20, 1);
        let before = l.clone();
        let err = sorti(0, 0, 2, 1, &mut l, 11, &SortiEnv::BASELINE).unwrap_err();
        assert_eq!(err, SortiError::NotMultipleOfNwds);
        assert_eq!(err.mesage_code(), -37);
        assert_eq!(l, before);
    }

    /// The file-sort path is not ported and says so instead of pretending.
    #[test]
    fn file_sort_path_is_reported() {
        let mut l = fill(2, 20, 1);
        let err = sorti(1, 0, 2, 1, &mut l, 20, &SortiEnv::BASELINE).unwrap_err();
        assert_eq!(err, SortiError::FileSortNotPorted);
    }

    /// A negative `KEYWRD` is a stable sort: entries with equal keys keep
    /// their input order, on both the shuttle path and the decorated path.
    #[test]
    fn negative_keywrd_is_stable() {
        for env in [SortiEnv::BASELINE, SortiEnv::TWO16_SET] {
            let mut l = fill(2, 20, 1);
            sorti(0, 0, 2, -1, &mut l, 20, &env).unwrap();
            // Row 2 holds the original entry index (2000 + i), so it must be
            // non-decreasing within each run of equal keys.
            let mut prev_key = i32::MIN;
            let mut prev_idx = i32::MIN;
            for i in 1..=10 {
                let key = l[at(2, 1, i)];
                let idx = l[at(2, 2, i)];
                if key == prev_key {
                    assert!(idx > prev_idx, "equal keys reordered: {l:?}");
                }
                prev_key = key;
                prev_idx = idx;
            }
        }
    }

    /// The plain (positive `KEYWRD`) sort is the unstable shell sort: the
    /// golden pins that the two `1` keys come out as 2008 then 2004, i.e.
    /// swapped relative to the input. A stable sort would be a divergence.
    #[test]
    fn positive_keywrd_keeps_the_unstable_shell_order() {
        let mut l = fill(2, 20, 1);
        sorti(0, 0, 2, 1, &mut l, 20, &SortiEnv::BASELINE).unwrap();
        assert_eq!(l[at(2, 1, 1)], 1);
        assert_eq!(l[at(2, 2, 1)], 2008);
        assert_eq!(l[at(2, 1, 2)], 1);
        assert_eq!(l[at(2, 2, 2)], 2004);
    }

    /// Every row of an entry moves with its key row: the payload rows are a
    /// permutation of the input payloads, never duplicated or lost.
    #[test]
    fn payload_rows_move_with_the_key_row() {
        let mut l = fill(3, 18, 1);
        sorti2(0, 0, 3, 1, &mut l, 18, &SortiEnv::BASELINE).unwrap();
        let mut payload: Vec<i32> = (1..=6).map(|i| l[at(3, 2, i)]).collect();
        payload.sort_unstable();
        assert_eq!(payload, (2001..=2006).collect::<Vec<_>>());
        let mut third: Vec<i32> = (1..=6).map(|i| l[at(3, 3, i)]).collect();
        third.sort_unstable();
        assert_eq!(third, (3001..=3006).collect::<Vec<_>>());
    }
}
