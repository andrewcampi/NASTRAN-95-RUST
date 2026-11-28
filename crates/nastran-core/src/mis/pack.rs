//! Port of `mds/pack.f` — write a real array into a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE PACK ( A, FILE, MCB )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         COMMON / PACKX  / ITYPIN, ITYPOT, IROBGN, LASROW, INCR
//!         COMMON / DDIOSV / IFLPOS( 2,80 )
//!         INTEGER           FILE,   MCB(7)
//!         INTEGER           A(4)
//!         NAME       = FILE
//!         IBLKC( 1 ) = NAME
//!         IBLKC( 2 ) = ITYPOT
//!         IBLKC( 3 ) = 0
//!         IBLKC( 4 ) = 0
//!         IBLKC( 7 ) = 0
//!         IBLKC( 8 ) = -1
//!         IBLKC( 9 ) = ITYPIN
//!         IBLKC(10 ) = 0
//!         IF ( ITYPIN .LE. 0 .OR. ITYPIN .GT. 4 ) GO TO 10
//!         IF ( ITYPOT .LE. 0 .OR. ITYPOT .GT. 4 ) GO TO 10
//!         GO TO 20
//! 10      CALL DSMSG1( IBLKC )
//!         CALL DSMSG( 118 )
//! 20      NWDIN      = NWRDEL( ITYPIN )
//!         IBLKC( 12) = MCB( 2 ) + 1
//!         CALL DSGEFL
//!         IFLPOS( 1,IFILEX ) = FCB( 3, IFILEX )
//!         IFLPOS( 2,IFILEX ) = FCB( 4, IFILEX )
//!         CALL PUTSTR( IBLKC )
//!         IEOR       = 0
//!         INDEXA     = 0
//!         IROW       = IROBGN
//!         INDEXB     = ( IBLKC( 5 ) - 1 ) * IBLKC( 14 ) + 1
//! 100     DO 110 K = 1, NWDIN
//!         IF ( A( INDEXA+K ) .NE. 0 ) GO TO 120
//! 110     CONTINUE
//!         LASIND = (LASROW-IROW+1)*INCR*NWDIN
//!         KLIM   = LASIND + INCR
//!         KLAST  = KLIM
//!         INCRR = INCR*NWDIN
//!         DO 116 KK = 1, NWDIN
//!         INDEA1 = INDEXA - 1 + KK
//!         DO 115 K  = 1, LASIND, INCRR
//!         IF ( A(INDEA1 + K) .EQ. 0 ) GO TO 115
//!         IF ( K .LT. KLAST ) KLAST = K
//!         GO TO 116
//! 115     CONTINUE
//! 116     CONTINUE
//!         NCNT = (( KLAST-1 ) / INCRR) - 1
//!         IF ( KLAST .EQ. KLIM ) NCNT = LASROW - IROW
//!         IROW = IROW + NCNT
//!         INDEXA= INDEXA + NCNT*(NWDIN*INCR)
//!         IEOR       = 1
//!         GO TO 150
//! 120     IF ( IBLKC( 7 ) .EQ. 0 ) GO TO 130
//!         IF ( IEOR .EQ. 0 ) GO TO 140
//!         CALL ENDPUT( IBLKC )
//!         CALL PUTSTR( IBLKC )
//!         IBLKC( 7 ) = 0
//!         INDEXB     = ( IBLKC( 5 ) - 1 ) * IBLKC( 14 ) + 1
//! 130     IBLKC( 4 ) = IROW
//! 140     IF ( ITYPIN .NE. ITYPOT ) GO TO 1400
//!         DO 141 K = 1, NWDIN
//!         IBASE( INDEXB + K - 1 ) = A( INDEXA + K )
//! 141     CONTINUE
//!         GO TO 1401
//! 1400    CALL DSUPKC( ITYPIN, ITYPOT, A( INDEXA+1 ), IBASE( INDEXB ) )
//! 1401    CONTINUE
//!         IEOR       = 0
//!         INDEXB     = INDEXB + IBLKC( 11 )
//!         IBLKC( 7 ) = IBLKC( 7 ) + 1
//!         IBLKC(10 ) = IBLKC( 10 ) + IBLKC( 11 )
//!         IF ( IBLKC( 7 ) .LT. IBLKC( 6 ) ) GO TO 150
//!         CALL ENDPUT( IBLKC )
//!         CALL PUTSTR( IBLKC )
//!         IBLKC( 7 ) = 0
//!         INDEXB = ( IBLKC( 5 ) - 1 ) * IBLKC( 14 ) + 1
//! 150     INDEXA = INDEXA + ( INCR*NWDIN )
//!         IROW   = IROW + 1
//!         IF ( IROW .LE. LASROW ) GO TO 100
//!         CALL DSBPNK( IBLKC, MCB )
//!         RETURN
//!         END
//! ```
//!
//! `PACK` is the inverse of `UNPACK`: it walks `A` row by row, skips
//! all-zero rows, converts through `DSUPKC` when `ITYPIN != ITYPOT`, and
//! flushes the packed string through `ENDPUT`/`PUTSTR` at record
//! boundaries. `DSBPNK` closes the packed string.
//!
//! The `COMMON` blocks are not ported as globals: `IBLKC` is an explicit
//! parameter, `IBASE`/`NWRDEL` are explicit slices, the `/PACKX/` words
//! live in [`PackxState`], `IFLPOS` is an explicit slice, and `IEOR` is a
//! local. `DSMSG1`, `DSMSG`, `DSGEFL`, `PUTSTR`, `ENDPUT`, `DSUPKC` and
//! `DSBPNK` are separate modules and are modelled as caller-supplied
//! callbacks.
//!
//! The Fortran remains the oracle; `parity/golden/pack.txt` is captured
//! from `parity/drivers/pack.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `IBLKC(15)` array.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `NWRDEL(4)` array.
pub const NWRDEL_LEN: usize = 4;

/// Number of `INTEGER` words in the Fortran `MCB(7)` array.
pub const MCB_LEN: usize = 7;

/// Number of `INTEGER` words in the Fortran `IFLPOS(2,80)` array.
pub const IFLPOS_LEN: usize = 80;

/// The `COMMON /PACKX/` words that `PACK` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackxState {
    /// `ITYPIN` — the input data type.
    pub itypin: i32,
    /// `ITYPOT` — the output data type.
    pub itypot: i32,
    /// `IROBGN` — the first row to write.
    pub irobgn: i32,
    /// `LASROW` — the last row to write.
    pub lasrow: i32,
    /// `INCR` — the row increment.
    pub incr: i32,
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}
/// Port of `SUBROUTINE PACK ( A, FILE, MCB )`.
///
/// * `a` — the `INTEGER A(4)` input array (1-based in Fortran, 0-based here).
/// * `file` — the `FILE` argument.
/// * `mcb` — the `INTEGER MCB(7)` array.
/// * `iblkc` — the `COMMON /PAKBLK/ IBLKC(15)` words.
/// * `ibase` — the `COMMON /ZZZZZZ/ IBASE` words.
/// * `nwrdel` — the `COMMON /DSIO/ NWRDEL(4)` words.
/// * `packx` — the `COMMON /PACKX/` words.
/// * `iflpos` — the `COMMON /DDIOSV/ IFLPOS(2,80)` words.
/// * `ifilex` — the `COMMON /DBM/ IFILEX` word.
/// * `dsmsg1` — `CALL DSMSG1( IBLKC )`.
/// * `dsmsg` — `CALL DSMSG( 118 )`.
/// * `dsgefl` — `CALL DSGEFL`, returns `(FCB(3,IFILEX), FCB(4,IFILEX))`.
/// * `putstr` — `CALL PUTSTR( IBLKC )`.
/// * `endput` — `CALL ENDPUT( IBLKC )`.
/// * `dsupkc` — `CALL DSUPKC( ITYPIN, ITYPOT, A(INDEXA+1), IBASE(INDEXB) )`.
/// * `dsbpnk` — `CALL DSBPNK( IBLKC, MCB )`.
#[allow(clippy::too_many_arguments)]
pub fn pack<F, G, H, I, J, K, L>(
    a: &[i32],
    file: i32,
    mcb: &mut [i32; MCB_LEN],
    iblkc: &mut [i32; BLOCK_LEN],
    ibase: &mut [i32],
    nwrdel: &[i32; NWRDEL_LEN],
    packx: &mut PackxState,
    iflpos: &mut [[i32; 2]; IFLPOS_LEN],
    ifilex: i32,
    mut dsmsg1: F,
    mut dsmsg: G,
    mut dsgefl: H,
    mut putstr: I,
    mut endput: J,
    mut dsupkc: K,
    mut dsbpnk: L,
) where
    F: FnMut(&[i32; BLOCK_LEN]),
    G: FnMut(i32),
    H: FnMut() -> (i32, i32),
    I: FnMut(&mut [i32; BLOCK_LEN]),
    J: FnMut(&[i32; BLOCK_LEN]),
    K: FnMut(i32, i32, i32, &mut [i32]),
    L: FnMut(&[i32; BLOCK_LEN], &[i32; MCB_LEN]),
{
    let name = file;
    iblkc[at(1)] = name;
    iblkc[at(2)] = packx.itypot;
    iblkc[at(3)] = 0;
    iblkc[at(4)] = 0;
    iblkc[at(7)] = 0;
    iblkc[at(8)] = -1;
    iblkc[at(9)] = packx.itypin;
    iblkc[at(10)] = 0;
    if packx.itypin <= 0 || packx.itypin > 4 {
        dsmsg1(iblkc);
        dsmsg(118);
    } else if packx.itypot <= 0 || packx.itypot > 4 {
        dsmsg1(iblkc);
        dsmsg(118);
    }
    let nwdin = nwrdel[at(packx.itypin)];
    iblkc[at(12)] = mcb[at(2)] + 1;
    let (fcb3, fcb4) = dsgefl();
    iflpos[at(ifilex)][0] = fcb3;
    iflpos[at(ifilex)][1] = fcb4;
    putstr(iblkc);
    let mut ieor = 0i32;
    let mut indexa = 0i32;
    let mut irow = packx.irobgn;
    let mut indexb = (iblkc[at(5)] - 1) * iblkc[at(14)] + 1;

    'outer: loop {
        // 100: is the current row all zero?
        let mut all_zero = true;
        for k in 1..=nwdin {
            if a[at(indexa + k)] != 0 {
                all_zero = false;
                break;
            }
        }
        if all_zero {
            // 110: skip ahead to the next non-zero row.
            let lasind = (packx.lasrow - irow + 1) * packx.incr * nwdin;
            let klim = lasind + packx.incr;
            let mut klast = klim;
            let incrr = packx.incr * nwdin;
            'kk: for kk in 1..=nwdin {
                let indea1 = indexa - 1 + kk;
                let mut k = 1;
                while k <= lasind {
                    if a[at(indea1 + k)] != 0 {
                        if k < klast {
                            klast = k;
                        }
                        continue 'kk;
                    }
                    k += incrr;
                }
            }
            let mut ncnt = ((klast - 1) / incrr) - 1;
            if klast == klim {
                ncnt = packx.lasrow - irow;
            }
            irow += ncnt;
            indexa += ncnt * (nwdin * packx.incr);
            ieor = 1;
        } else {
            // 120: flush the previous record if needed.
            if iblkc[at(7)] != 0 && ieor != 0 {
                endput(iblkc);
                putstr(iblkc);
                iblkc[at(7)] = 0;
                indexb = (iblkc[at(5)] - 1) * iblkc[at(14)] + 1;
            }
            // 130
            if iblkc[at(7)] == 0 {
                iblkc[at(4)] = irow;
            }
            // 140
            copy_row(
                a, indexa, nwdin, ibase, indexb, packx.itypin, packx.itypot, &mut dsupkc,
            );
            // 1401
            ieor = 0;
            indexb += iblkc[at(11)];
            iblkc[at(7)] += 1;
            iblkc[at(10)] += iblkc[at(11)];
            if iblkc[at(7)] >= iblkc[at(6)] {
                endput(iblkc);
                putstr(iblkc);
                iblkc[at(7)] = 0;
                indexb = (iblkc[at(5)] - 1) * iblkc[at(14)] + 1;
            }
        }
        // 150
        indexa += packx.incr * nwdin;
        irow += 1;
        if irow <= packx.lasrow {
            continue 'outer;
        }
        dsbpnk(iblkc, mcb);
        return;
    }
}

/// The `140`/`1400` copy-or-convert step.
#[allow(clippy::too_many_arguments)]
fn copy_row<K>(
    a: &[i32],
    indexa: i32,
    nwdin: i32,
    ibase: &mut [i32],
    indexb: i32,
    itypin: i32,
    itypot: i32,
    dsupkc: &mut K,
) where
    K: FnMut(i32, i32, i32, &mut [i32]),
{
    if itypin != itypot {
        let start = at(indexb);
        dsupkc(itypin, itypot, a[at(indexa + 1)], &mut ibase[start..]);
        return;
    }
    for k in 1..=nwdin {
        ibase[at(indexb + k - 1)] = a[at(indexa + k)];
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// Emits exactly the text `parity/drivers/pack.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=4 {
            let mut iblkc = [0i32; BLOCK_LEN];
            let mut mcb = [0i32; MCB_LEN];
            let mut ibase = [-999i32; 20];
            let mut a = [0i32; 4];
            let nwrdel = [1i32, 2, 2, 4];
            let mut packx = PackxState {
                itypin: 1,
                itypot: 1,
                irobgn: 1,
                lasrow: 3,
                incr: 1,
            };
            let mut iflpos = [[0i32; 2]; IFLPOS_LEN];
            a[0] = 10;
            a[1] = 20;
            a[2] = 30;
            a[3] = 40;
            if case == 2 {
                packx.itypot = 2;
            }
            if case == 3 {
                a[0] = 0;
                a[1] = 0;
                a[2] = 30;
                a[3] = 40;
            }
            if case == 4 {
                iblkc[at(6)] = 2;
            }
            iblkc[at(5)] = 0;
            iblkc[at(6)] = if case == 4 { 2 } else { 10 };
            iblkc[at(11)] = 1;
            iblkc[at(14)] = 10;
            let mut nput = 0;
            let mut nend = 0;
            let mut nbpnk = 0;
            let mut nmsg1 = 0;
            let mut nmsg = 0;
            pack(
                &a,
                101,
                &mut mcb,
                &mut iblkc,
                &mut ibase,
                &nwrdel,
                &mut packx,
                &mut iflpos,
                1,
                |_b| nmsg1 += 1,
                |_m| nmsg += 1,
                || (0, 0),
                |b| {
                    nput += 1;
                    b[at(5)] += 1;
                },
                |_b| nend += 1,
                |_itypin, _itypot, in_val, a| {
                    a[0] = in_val * 10;
                },
                |_b, _m| nbpnk += 1,
            );
            out.push_str(&format!(
                "CASE {} IBASE={:>6}{:>6}{:>6}{:>6}{:>6}{:>6}\n",
                case, ibase[0], ibase[1], ibase[2], ibase[3], ibase[4], ibase[5]
            ));
            out.push_str(&format!(
                "     IBLKC4={:>3} IBLKC7={:>3} IBLKC10={:>3} NPUT={:>2} NEND={:>2} NBPNK={:>2} NMSG1={:>2} NMSG={:>2}\n",
                iblkc[at(4)], iblkc[at(7)], iblkc[at(10)], nput, nend, nbpnk, nmsg1, nmsg
            ));
        }
        out
    }

    #[test]
    fn pack_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("pack_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/pack.txt");
        assert_eq!(got, want, "PACK output differs from Fortran golden");
    }
}
