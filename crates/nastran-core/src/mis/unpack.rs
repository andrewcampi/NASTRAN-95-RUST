//! Port of `mds/unpack.f` — read a packed matrix string into a real array.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE UNPACK ( *, FILE, A )
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         COMMON / UNPAKX / ITYPOT, IROBGN, LASROW, INCR
//!         INTEGER           FILE
//!         REAL              A(4), IBASE
//!         DATA              LARGE / 65536 /
//!         NAME = FILE
//!         NUM    = NWRDEL( IABS( ITYPOT ) )
//!         CALL DSIPK1( IBLKD, ITYPOT )
//!         IF ( IRETRN .EQ. 1 ) GO TO 7700
//!         IF ( IROBGN .LE. 0 .OR. LASROW .LE. 0 ) GO TO 10
//!         IROW   = IROBGN
//!         ILSROW = LASROW
//!         GO TO 20
//! 10      IROBGN = IBLKD( 4 )
//!         IROW   = IROBGN
//!         ILSROW = LARGE
//! 20      CONTINUE
//!         INDEX2 = 1
//!         ITYPE  = IBLKD( 13 )
//!         INDEX1 = ( IBLKD( 5 ) - 1 ) * IBLKD( 14 ) + 1
//!         NUMINC = NUM * INCR
//! 90      IF ( IBLKD( 4 ) .GT. ILSROW ) GO TO 200
//!         IF ( ( IBLKD( 4 ) + IBLKD( 6 ) - 1 ) .LT. IROBGN ) GO TO 145
//! 100     IDIFF = ( IBLKD( 4 ) + IBLKD( 7 ) ) - IROW
//!         IBLKD( 7 ) = IBLKD( 7 ) + 1
//!         IF ( IDIFF .EQ. 0 ) GO TO 140
//!         IF ( IDIFF .LT. 0 ) GO TO 142
//!         DO 130 K = 1, NUM
//!         DO 110   KKK = 1, IDIFF
//!         A( INDEX2 + K - 1 + (KKK-1)*NUMINC ) = 0.
//! 110     CONTINUE
//! 130     CONTINUE
//!         INDEX2 = INDEX2 + IDIFF*NUMINC
//!         IROW   = IROW + IDIFF
//! 140     IF ( IBLKD(2) .NE. ITYPE ) GO TO 1400
//!         DO 141 K = 1, NUM
//!         A( INDEX2 + K - 1 ) = IBASE( INDEX1 + K - 1 )
//! 141     CONTINUE
//!         GO TO 1401
//! 1400    CALL DSUPKC( IBLKD( 2 ), ITYPE, IBASE( INDEX1 ), A( INDEX2 ) )
//! 1401    CONTINUE
//!         IF ( IROW .GE. ILSROW ) GO TO 225
//!         IROW = IROW + 1
//!         INDEX2 = INDEX2 + NUMINC
//! 142     INDEX1 = INDEX1 + IBLKD( 11 )
//!         IF ( IBLKD( 7 ) .NE. IBLKD( 6 ) ) GO TO 100
//! 145     CALL ENDGET( IBLKD )
//!         CALL GETSTR( *200, IBLKD )
//!         INDEX1 = ( IBLKD( 5 ) - 1 ) * IBLKD( 14 ) + 1
//!         IBLKD( 7 ) = 0
//! 150     IF ( IBLKD( 8 ) .LT. 1 ) GO TO 90
//! 200     IF ( ILSROW .EQ. LARGE ) GO TO 230
//!         NUMLEF = LASROW - IROW + 1
//!         IF ( NUMLEF .LE. 0 ) GO TO 225
//!         DO 220 KK = 1, NUM
//!         DO 210 K  = 1, NUMLEF
//!         A( INDEX2 + KK - 1 + (K-1)*NUMINC ) = 0.
//! 210     CONTINUE
//! 220     CONTINUE
//! 225     IF ( IBLKD( 8 ) .GE. 1 ) GO TO 240
//!         CALL DSSKRC
//!         CALL DSSDCB
//!         GO TO 240
//! 230     LASROW = IROW - 1
//! 240     RETURN
//! 7700    RETURN 1
//!         END
//! ```
//!
//! `UNPACK` walks the packed string `IBLKD`, copying `NWRDEL(ITYPOT)` real
//! words per row into `A`, zero-filling rows before `IROBGN`, and stopping
//! at `LASROW`. When the stored type differs from `ITYPE` it converts
//! through `DSUPKC`. At the end of a record it calls `ENDGET`/`GETSTR`;
//! `GETSTR`'s alternate return jumps to the tail.
//!
//! The `COMMON` blocks are not ported as globals: `IBLKD` is an explicit
//! parameter, `IBASE`/`NWRDEL` are explicit slices, the `/UNPAKX/` words
//! live in [`UnpakxState`], and `IRETRN` is an explicit `&mut`. `DSIPK1`,
//! `ENDGET`, `GETSTR`, `DSSKRC`, `DSSDCB` and `DSUPKC` are separate modules
//! and are modelled as caller-supplied callbacks.
//!
//! The Fortran remains the oracle; `parity/golden/unpack.txt` is captured
//! from `parity/drivers/unpack.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `NWRDEL(4)` array.
pub const NWRDEL_LEN: usize = 4;

/// `LARGE` from the `DATA` statement.
pub const LARGE: i32 = 65536;

/// The `COMMON /UNPAKX/` words that `UNPACK` reads and writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnpakxState {
    /// `ITYPOT` — the requested output data type.
    pub itypot: i32,
    /// `IROBGN` — the first row to read; set from `IBLKD(4)` when <= 0.
    pub irobgn: i32,
    /// `LASROW` — the last row to read; set to `IROW - 1` on the tail path.
    pub lasrow: i32,
    /// `INCR` — the row increment.
    pub incr: i32,
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}
/// Port of `SUBROUTINE UNPACK ( *, FILE, A )`.
///
/// * `file` — the `FILE` argument; stored in `NAME` and passed to `DSIPK1`.
/// * `iblkd` — `IBLKD(15)` from `COMMON /PAKBLK/`.
/// * `ibase` — `IBASE(700000)` from `COMMON /ZZZZZZ/`, re-typed `REAL`.
/// * `nwrdel` — `NWRDEL(4)` from `COMMON /DSIO/`.
/// * `unpakx` — the `COMMON /UNPAKX/` words.
/// * `a` — the `REAL A(4)` output array (0-based here).
/// * `iret` — `IRETRN` from `COMMON /DSIO/`; set to 1 on the alternate return.
/// * `dsipk1` — the `DSIPK1` entry point; returns `IRETRN`.
/// * `endget` — the `ENDGET` entry point, called with `IBLKD`.
/// * `getstr` — the `GETSTR` entry point; returns `true` on the `*200` return.
/// * `dsskrc` — the `DSSKRC` entry point.
/// * `dssdcb` — the `DSSDCB` entry point.
/// * `dsupkc` — the `DSUPKC` entry point, called with
///   `(IBLKD(2), ITYPE, IBASE(INDEX1), A(INDEX2))`.
///
/// Returns `1` when the Fortran takes the alternate return (`IRETRN .EQ. 1`),
/// otherwise `0`.
#[allow(clippy::too_many_arguments)]
pub fn unpack<F, G, H, I, J, K>(
    file: i32,
    iblkd: &mut [i32; BLOCK_LEN],
    ibase: &[f32],
    nwrdel: &[i32; NWRDEL_LEN],
    unpakx: &mut UnpakxState,
    a: &mut [f32],
    iret: &mut i32,
    mut dsipk1: F,
    mut endget: G,
    mut getstr: H,
    mut dsskrc: I,
    mut dssdcb: J,
    mut dsupkc: K,
) -> i32
where
    F: FnMut(&mut [i32; BLOCK_LEN], i32, i32) -> i32,
    G: FnMut(&mut [i32; BLOCK_LEN]),
    H: FnMut(&mut [i32; BLOCK_LEN], &mut i32) -> bool,
    I: FnMut(),
    J: FnMut(),
    K: FnMut(i32, i32, f32, &mut [f32]),
{
    // NAME = FILE
    let name = file;

    // NUM = NWRDEL( IABS( ITYPOT ) )
    let num = nwrdel[at(unpakx.itypot.abs())];

    // CALL DSIPK1( IBLKD, ITYPOT )
    let iret_val = dsipk1(iblkd, unpakx.itypot, name);

    // IF ( IRETRN .EQ. 1 ) GO TO 7700
    if iret_val == 1 {
        *iret = 1;
        return 1;
    }

    // IF ( IROBGN .LE. 0 .OR. LASROW .LE. 0 ) GO TO 10
    let (mut irow, ilsrow);
    if unpakx.irobgn <= 0 || unpakx.lasrow <= 0 {
        // 10 IROBGN = IBLKD( 4 )
        unpakx.irobgn = iblkd[at(4)];
        // IROW = IROBGN
        irow = unpakx.irobgn;
        // ILSROW = LARGE
        ilsrow = LARGE;
    } else {
        // IROW = IROBGN
        irow = unpakx.irobgn;
        // ILSROW = LASROW
        ilsrow = unpakx.lasrow;
    }

    // 20 CONTINUE
    // INDEX2 = 1
    let mut index2 = 1;
    // ITYPE = IBLKD( 13 )
    let itype = iblkd[at(13)];
    // INDEX1 = ( IBLKD( 5 ) - 1 ) * IBLKD( 14 ) + 1
    let mut index1 = (iblkd[at(5)] - 1) * iblkd[at(14)] + 1;
    // NUMINC = NUM * INCR
    let numinc = num * unpakx.incr;

    let mut pc = 90;
    loop {
        match pc {
            90 => {
                // IF ( IBLKD( 4 ) .GT. ILSROW ) GO TO 200
                if iblkd[at(4)] > ilsrow {
                    pc = 200;
                    continue;
                }
                // IF ( ( IBLKD( 4 ) + IBLKD( 6 ) - 1 ) .LT. IROBGN ) GO TO 145
                if iblkd[at(4)] + iblkd[at(6)] - 1 < unpakx.irobgn {
                    pc = 145;
                    continue;
                }
                pc = 100;
            }
            100 => {
                // IDIFF = ( IBLKD( 4 ) + IBLKD( 7 ) ) - IROW
                let idiff = (iblkd[at(4)] + iblkd[at(7)]) - irow;
                // IBLKD( 7 ) = IBLKD( 7 ) + 1
                iblkd[at(7)] += 1;
                // IF ( IDIFF .EQ. 0 ) GO TO 140
                if idiff == 0 {
                    pc = 140;
                    continue;
                }
                // IF ( IDIFF .LT. 0 ) GO TO 142
                if idiff < 0 {
                    pc = 142;
                    continue;
                }
                // DO 130 K = 1, NUM
                // DO 110 KKK = 1, IDIFF
                // A( INDEX2 + K - 1 + (KKK-1)*NUMINC ) = 0.
                for k in 1..=num {
                    for kkk in 1..=idiff {
                        a[at(index2 + k - 1 + (kkk - 1) * numinc)] = 0.0;
                    }
                }
                // INDEX2 = INDEX2 + IDIFF*NUMINC
                index2 += idiff * numinc;
                // IROW = IROW + IDIFF
                irow += idiff;
                pc = 140;
            }
            140 => {
                // IF ( IBLKD(2) .NE. ITYPE ) GO TO 1400
                if iblkd[at(2)] != itype {
                    // 1400 CALL DSUPKC( IBLKD( 2 ), ITYPE, IBASE( INDEX1 ), A( INDEX2 ) )
                    let in_val = ibase[at(index1)];
                    dsupkc(iblkd[at(2)], itype, in_val, &mut a[at(index2)..]);
                } else {
                    // DO 141 K = 1, NUM
                    // A( INDEX2 + K - 1 ) = IBASE( INDEX1 + K - 1 )
                    for k in 1..=num {
                        a[at(index2 + k - 1)] = ibase[at(index1 + k - 1)];
                    }
                }
                // 1401 CONTINUE
                // IF ( IROW .GE. ILSROW ) GO TO 225
                if irow >= ilsrow {
                    pc = 225;
                    continue;
                }
                // IROW = IROW + 1
                irow += 1;
                // INDEX2 = INDEX2 + NUMINC
                index2 += numinc;
                pc = 142;
            }
            142 => {
                // INDEX1 = INDEX1 + IBLKD( 11 )
                index1 += iblkd[at(11)];
                // IF ( IBLKD( 7 ) .NE. IBLKD( 6 ) ) GO TO 100
                if iblkd[at(7)] != iblkd[at(6)] {
                    pc = 100;
                    continue;
                }
                pc = 145;
            }
            145 => {
                // CALL ENDGET( IBLKD )
                endget(iblkd);
                // CALL GETSTR( *200, IBLKD )
                let alt = getstr(iblkd, iret);
                if alt {
                    pc = 200;
                    continue;
                }
                // INDEX1 = ( IBLKD( 5 ) - 1 ) * IBLKD( 14 ) + 1
                index1 = (iblkd[at(5)] - 1) * iblkd[at(14)] + 1;
                // IBLKD( 7 ) = 0
                iblkd[at(7)] = 0;
                // 150 IF ( IBLKD( 8 ) .LT. 1 ) GO TO 90
                if iblkd[at(8)] < 1 {
                    pc = 90;
                    continue;
                }
                pc = 200;
            }
            200 => {
                // IF ( ILSROW .EQ. LARGE ) GO TO 230
                if ilsrow == LARGE {
                    pc = 230;
                    continue;
                }
                // NUMLEF = LASROW - IROW + 1
                let numlef = unpakx.lasrow - irow + 1;
                // IF ( NUMLEF .LE. 0 ) GO TO 225
                if numlef <= 0 {
                    pc = 225;
                    continue;
                }
                // DO 220 KK = 1, NUM
                // DO 210 K = 1, NUMLEF
                // A( INDEX2 + KK - 1 + (K-1)*NUMINC ) = 0.
                for kk in 1..=num {
                    for k in 1..=numlef {
                        a[at(index2 + kk - 1 + (k - 1) * numinc)] = 0.0;
                    }
                }
                pc = 225;
            }
            225 => {
                // IF ( IBLKD( 8 ) .GE. 1 ) GO TO 240
                if iblkd[at(8)] >= 1 {
                    pc = 240;
                    continue;
                }
                // CALL DSSKRC
                dsskrc();
                // CALL DSSDCB
                dssdcb();
                pc = 240;
            }
            230 => {
                // LASROW = IROW - 1
                unpakx.lasrow = irow - 1;
                pc = 240;
            }
            240 => {
                // RETURN
                return 0;
            }
            _ => unreachable!("bad UNPACK pc {}", pc),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Emits exactly the text `parity/drivers/unpack.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=4 {
            let mut iblkd = [0i32; BLOCK_LEN];
            let mut ibase = [0.0f32; 4];
            ibase[0] = 10.0;
            ibase[1] = 20.0;
            ibase[2] = 30.0;
            ibase[3] = 40.0;
            let nwrdel = [1i32, 2, 2, 4];
            let mut unpakx = UnpakxState {
                itypot: 1,
                irobgn: 1,
                lasrow: 3,
                incr: 1,
            };
            let mut a = [-999.0f32; 4];
            let mut iret = 0;

            let ret = unpack(
                101,
                &mut iblkd,
                &ibase,
                &nwrdel,
                &mut unpakx,
                &mut a,
                &mut iret,
                |b, _itypot, _name| {
                    if case == 4 {
                        return 1;
                    }
                    b[at(2)] = 1;
                    b[at(4)] = 1;
                    b[at(5)] = 1;
                    b[at(6)] = 3;
                    b[at(7)] = 0;
                    b[at(8)] = 0;
                    b[at(11)] = 1;
                    b[at(13)] = 1;
                    b[at(14)] = 1;
                    if case == 2 {
                        b[at(4)] = 2;
                    }
                    if case == 3 {
                        b[at(2)] = 2;
                    }
                    0
                },
                |_b| {},
                |_b, _iret| false,
                || {},
                || {},
                |_itypin, _itypot, in_val, a| {
                    a[0] = in_val * 10.0;
                },
            );
            let _ = ret;
            out.push_str(&format!(
                "CASE {} A1={:>8.1} A2={:>8.1} A3={:>8.1} IRETRN={:>2}\n",
                case, a[0], a[1], a[2], iret
            ));
        }
        out
    }

    #[test]
    fn unpack_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("unpack_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/unpack.txt");
        assert_eq!(got, want, "UNPACK output differs from Fortran golden");
    }
}
