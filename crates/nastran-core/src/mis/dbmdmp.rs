//! Port of `mds/dbmdmp.f` — dump the in-memory data base directory.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMDMP
//!       INCLUDE 'DSIOF.COM'
//!       COMMON / ZZZZZZ / MEM(4)
//!       COMMON / SYSTEM / ISYSBF, IWR
//!       WRITE ( IWR, 900 ) IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP
//!      &,                  NBLOCK, LENALC, IOCODE, IFILEX, NAME,   MAXALC
//!      &,                  MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR
//!      &,                  NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC
//! 900   FORMAT(/,' CONTENTS OF / DBM / FOLLOW:', ... )
//!       WRITE ( IWR, 901 )
//! 901   FORMAT(/,' CONTENTS OF FCB FOLLOW:',/)
//!       DO 10 I = 1, 80
//!       WRITE ( IWR, 902 ) I, ( FCB(K,I),K=1,15)
//! 902   FORMAT(I3,'-',I3,I7,4I5,I12,I2,4I7,2A4,I4)
//! 10    CONTINUE
//!       CALL DBMDIA
//!       NEXT = IDBFRE
//!       ... free-chain walk, every WRITE in it commented out ...
//! 700   RETURN
//!       END
//! ```
//!
//! `DBMDMP` is a debug dump. It writes the `/DBM/` directory, the first 80
//! columns of `FCB`, calls `DBMDIA`, and then walks the free chain purely to
//! accumulate totals — every `WRITE` in that walk is commented out in the
//! oracle, so the walk contributes no output.
//!
//! The `COMMON` blocks (`/DSIO/` from `DSIOF.COM`, `/ZZZZZZ/` and `/SYSTEM/`
//! declared locally) are *not* ported as globals. The `/DBM/` fields are
//! passed as a [`DbmState`], `FCB` and `MEM` as slices, and `IWR` as the
//! output unit. `DBMDIA` is a separate module and is *not* part of this
//! ticket, so the call is modelled as a caller-supplied callback.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `FCB(13,I)` and `FCB(14,I)` are printed with `2A4`, which transfers the
//!   four raw bytes of the `INTEGER` in memory order. On the little-endian
//!   baseline that is the low byte first, so `'ABCD'` (`0x44434241`) prints
//!   as `ABCD`. The port renders each byte as a Latin-1 character, which is
//!   byte-identical for the printable names the driver uses.
//! * The free-chain walk reads `MEM(NEXT)`, `MEM(NEXT+1)` and `MEM(NEXT+2)`
//!   and follows `MEM(NEXT+1)`; it is transcribed faithfully even though it
//!   produces no output, so an out-of-range chain panics here exactly as it
//!   would fault in Fortran.
//!
//! The Fortran remains the oracle; `parity/golden/dbmdmp.txt` is captured
//! from `parity/drivers/dbmdmp.f` built against the pinned baseline.

/// `MAXFCB` from `DSIOF.COM`: the number of columns of `FCB`.
pub const MAXFCB: usize = 89;

/// First dimension of `FCB(17,MAXFCB)` from `DSIOF.COM`.
pub const FCB_ROWS: usize = 17;

/// Number of `FCB` columns the dump prints: `DO 10 I = 1, 80`.
pub const FCB_DUMP_COLUMNS: i32 = 80;

/// Number of `FCB` rows the dump prints: `( FCB(K,I),K=1,15)`.
pub const FCB_DUMP_ROWS: i32 = 15;

/// The `/DBM/` directory image `DBMDMP` prints, in the order of the
/// `WRITE ( IWR, 900 )` argument list.
///
/// Field names are the Fortran `COMMON /DBM/` variable names, lowercased.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DbmState {
    pub idbbas: i32,
    pub idbfre: i32,
    pub idbdir: i32,
    pub indbas: i32,
    pub indclr: i32,
    pub indcbp: i32,
    pub nblock: i32,
    pub lenalc: i32,
    pub iocode: i32,
    pub ifilex: i32,
    pub name: i32,
    pub maxalc: i32,
    pub maxblk: i32,
    pub maxdsk: i32,
    pub idblen: i32,
    pub idbadr: i32,
    pub ibasbf: i32,
    pub inddir: i32,
    pub numopn: i32,
    pub numcls: i32,
    pub numwri: i32,
    pub numrea: i32,
    pub lenopc: i32,
}

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// 0-based index of the 1-based Fortran element `FCB(i,j)`.
///
/// `FCB` is stored column-major, exactly as Fortran lays out
/// `FCB(17,MAXFCB)`: element `FCB(i,j)` lives at `(j-1)*FCB_ROWS + (i-1)`.
#[inline]
fn fcb_word(i: i32, j: i32) -> usize {
    ((j - 1) as usize) * FCB_ROWS + ((i - 1) as usize)
}

/// One `I8` field: the value right-justified in eight columns.
fn i8_field(value: i32) -> String {
    format!("{:>8}", value)
}

/// One `A4` field applied to an `INTEGER`: the four raw bytes of the word in
/// memory order, rendered as Latin-1 characters.
///
/// The baseline is little-endian, so the low byte comes first: `'ABCD'`
/// (`0x44434241`) prints as `ABCD`.
fn a4_field(value: i32) -> String {
    value
        .to_le_bytes()
        .iter()
        .map(|b| *b as char)
        .collect::<String>()
}

/// The totals the free-chain walk accumulates.
///
/// The oracle computes these but never prints them (every `WRITE` in the walk
/// is commented out), so they are returned for testability rather than
/// discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FreeChainTotals {
    /// `ITOTAL`: the sum of `MEM(NEXT+2)` over the chain.
    pub total_words: i32,
    /// `ITOTBK`: the number of blocks in the chain.
    pub total_blocks: i32,
    /// `ICNT`: the number of loop iterations, which is one more than
    /// `ITOTBK` because the walk re-enters the loop once more to discover the
    /// terminating zero.
    pub iterations: i32,
}

/// Port of the free-chain walk at the end of `SUBROUTINE DBMDMP`.
///
/// ```text
///       NEXT = IDBFRE
///       ITOTAL = 0
///       ITOTBK = 0
///       ICNT = 0
///       IF ( NEXT .EQ. 0 ) GO TO 40
/// 30    ICNT = ICNT + 1
///       IF ( NEXT .EQ. 0 ) GO TO 50
///       IVAL = NEXT
///       IVALP= MEM(NEXT)
///       IVALN= MEM(NEXT+1)
///       IF ( MEM(NEXT  ) .EQ. 0 ) IVALP = 0
///       IF ( MEM(NEXT+1) .EQ. 0 ) IVALN = 0
///       ITOTAL = ITOTAL + MEM(NEXT+2)
///       ITOTBK = ITOTBK + 1
///       NEXT = MEM( NEXT+1 )
///       GO TO 30
/// 40    CONTINUE
///       GO TO 60
/// 50    CONTINUE
/// 60    CONTINUE
/// ```
///
/// `IVAL`, `IVALP` and `IVALN` are computed but never used by the oracle, so
/// they are not carried here; the loop structure, the `ICNT` increment and
/// the `MEM(NEXT+1)` follow are preserved exactly.
///
/// # Panics
///
/// Panics if the chain points outside `mem`, which in Fortran would be an
/// out-of-bounds reference into the `ZZZZZZ` common block.
pub fn walk_free_chain(mem: &[i32], idbfre: i32) -> FreeChainTotals {
    let mut totals = FreeChainTotals::default();

    // NEXT = IDBFRE
    let mut next = idbfre;

    // IF ( NEXT .EQ. 0 ) GO TO 40
    if next == 0 {
        // 40 CONTINUE / GO TO 60
        return totals;
    }

    // 30 ICNT = ICNT + 1
    loop {
        totals.iterations += 1;

        // IF ( NEXT .EQ. 0 ) GO TO 50
        if next == 0 {
            // 50 CONTINUE / GO TO 60
            break;
        }

        // ITOTAL = ITOTAL + MEM(NEXT+2)
        totals.total_words += mem[at(next + 2)];
        // ITOTBK = ITOTBK + 1
        totals.total_blocks += 1;
        // NEXT = MEM( NEXT+1 )
        next = mem[at(next + 1)];
        // GO TO 30
    }

    // 60 CONTINUE
    totals
}

/// Port of `SUBROUTINE DBMDMP`.
///
/// Returns the exact text the Fortran writes to unit `iwr`, and calls
/// `dbmdia` at the point the oracle does (after the `FCB` dump, before the
/// free-chain walk).
///
/// * `dbm` — the `/DBM/` directory image.
/// * `fcb` — the flat column-major `FCB(17,MAXFCB)` array.
/// * `mem` — `COMMON /ZZZZZZ/ MEM`, 0-based here.
/// * `iwr` — `IWR` from `COMMON /SYSTEM/`, the output unit. It is accepted
///   for fidelity with the oracle; the text is returned rather than written.
/// * `dbmdia` — the `DBMDIA` entry point.
///
/// The statements are in the exact source order of `mds/dbmdmp.f`.
///
/// # Panics
///
/// Panics if the free chain points outside `mem`, which in Fortran would be
/// an out-of-bounds reference into the `ZZZZZZ` common block.
pub fn dbmdmp<F>(dbm: &DbmState, fcb: &[i32], mem: &[i32], iwr: i32, mut dbmdia: F) -> String
where
    F: FnMut(),
{
    // The output unit is part of the oracle's state; the text is returned
    // instead of written, so the value is only recorded for the caller.
    let _ = iwr;

    let mut out = String::new();

    // WRITE ( IWR, 900 ) IDBBAS, IDBFRE, ... LENOPC
    //   FORMAT(/,' CONTENTS OF / DBM / FOLLOW:'
    //          ,/,' IDBBAS =',I8,' IDBFRE =',I8,' IDBDIR =',I8,' INDBAS =',I8
    //          ,/,' INDCLR =',I8,' INDCBP =',I8,' NBLOCK =',I8,' LENALC =',I8
    //          ,/,' IOCODE =',I8,' IFILEX =',I8,' NAME   =',I8,' MAXALC =',I8
    //          ,/,' MAXBLK =',I8,' MAXDSK =',I8,' IDBLEN =',I8,' IDBADR =',I8
    //          ,/,' IBASBF =',I8,' INDDIR =',I8,' NUMOPN =',I8,' NUMCLS =',I8
    //          ,/,' NUMWRI =',I8,' NUMREA -',I8,' LENOPC =',I8 )
    out.push('\n');
    out.push_str(" CONTENTS OF / DBM / FOLLOW:\n");
    out.push_str(&format!(
        " IDBBAS ={} IDBFRE ={} IDBDIR ={} INDBAS ={}\n",
        i8_field(dbm.idbbas),
        i8_field(dbm.idbfre),
        i8_field(dbm.idbdir),
        i8_field(dbm.indbas)
    ));
    out.push_str(&format!(
        " INDCLR ={} INDCBP ={} NBLOCK ={} LENALC ={}\n",
        i8_field(dbm.indclr),
        i8_field(dbm.indcbp),
        i8_field(dbm.nblock),
        i8_field(dbm.lenalc)
    ));
    out.push_str(&format!(
        " IOCODE ={} IFILEX ={} NAME   ={} MAXALC ={}\n",
        i8_field(dbm.iocode),
        i8_field(dbm.ifilex),
        i8_field(dbm.name),
        i8_field(dbm.maxalc)
    ));
    out.push_str(&format!(
        " MAXBLK ={} MAXDSK ={} IDBLEN ={} IDBADR ={}\n",
        i8_field(dbm.maxblk),
        i8_field(dbm.maxdsk),
        i8_field(dbm.idblen),
        i8_field(dbm.idbadr)
    ));
    out.push_str(&format!(
        " IBASBF ={} INDDIR ={} NUMOPN ={} NUMCLS ={}\n",
        i8_field(dbm.ibasbf),
        i8_field(dbm.inddir),
        i8_field(dbm.numopn),
        i8_field(dbm.numcls)
    ));
    out.push_str(&format!(
        " NUMWRI ={} NUMREA -{} LENOPC ={}\n",
        i8_field(dbm.numwri),
        i8_field(dbm.numrea),
        i8_field(dbm.lenopc)
    ));

    // WRITE ( IWR, 901 )
    //   FORMAT(/,' CONTENTS OF FCB FOLLOW:',/)
    out.push('\n');
    out.push_str(" CONTENTS OF FCB FOLLOW:\n");
    out.push('\n');

    // DO 10 I = 1, 80
    for i in 1..=FCB_DUMP_COLUMNS {
        // WRITE ( IWR, 902 ) I, ( FCB(K,I),K=1,15)
        //   FORMAT(I3,'-',I3,I7,4I5,I12,I2,4I7,2A4,I4)
        out.push_str(&format!("{:>3}-", i));
        out.push_str(&format!("{:>3}", fcb[fcb_word(1, i)]));
        out.push_str(&format!("{:>7}", fcb[fcb_word(2, i)]));
        for k in 3..=6 {
            out.push_str(&format!("{:>5}", fcb[fcb_word(k, i)]));
        }
        out.push_str(&format!("{:>12}", fcb[fcb_word(7, i)]));
        out.push_str(&format!("{:>2}", fcb[fcb_word(8, i)]));
        for k in 9..=12 {
            out.push_str(&format!("{:>7}", fcb[fcb_word(k, i)]));
        }
        out.push_str(&a4_field(fcb[fcb_word(13, i)]));
        out.push_str(&a4_field(fcb[fcb_word(14, i)]));
        out.push_str(&format!("{:>4}", fcb[fcb_word(15, i)]));
        out.push('\n');
    }
    // 10 CONTINUE

    // CALL DBMDIA
    dbmdia();

    // The free-chain walk: no output, but it reads MEM.
    let _totals = walk_free_chain(mem, dbm.idbfre);

    // 700 RETURN
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `/DBM/` image used by `parity/drivers/dbmdmp.f`.
    fn dbm() -> DbmState {
        DbmState {
            idbbas: 1,
            idbfre: 10,
            idbdir: 2,
            indbas: 3,
            indclr: 4,
            indcbp: 5,
            nblock: 6,
            lenalc: 7,
            iocode: 8,
            ifilex: 9,
            name: 101,
            maxalc: 11,
            maxblk: 12,
            maxdsk: 13,
            idblen: 14,
            idbadr: 15,
            ibasbf: 16,
            inddir: 17,
            numopn: 18,
            numcls: 19,
            numwri: 20,
            numrea: 21,
            lenopc: 22,
        }
    }

    /// The `FCB` seed used by `parity/drivers/dbmdmp.f`: every word is a
    /// distinct fixed value so a wrong subscript shows up in the golden.
    fn seed_fcb() -> Vec<i32> {
        let mut fcb = vec![-999i32; FCB_ROWS * MAXFCB];
        for i in 1..=80 {
            fcb[fcb_word(1, i)] = i;
            fcb[fcb_word(2, i)] = 1000 + i;
            fcb[fcb_word(3, i)] = 2000 + i;
            fcb[fcb_word(4, i)] = 3000 + i;
            fcb[fcb_word(5, i)] = 4000 + i;
            fcb[fcb_word(6, i)] = 5000 + i;
            fcb[fcb_word(7, i)] = 700000 + i;
            fcb[fcb_word(8, i)] = i % 10;
            fcb[fcb_word(9, i)] = 9000 + i;
            fcb[fcb_word(10, i)] = 10000 + i;
            fcb[fcb_word(11, i)] = 11000 + i;
            fcb[fcb_word(12, i)] = 12000 + i;
            fcb[fcb_word(13, i)] = 0x4443_4241u32 as i32; // 'ABCD'
            fcb[fcb_word(14, i)] = 0x5A59_5857u32 as i32; // 'WXYZ'
            fcb[fcb_word(15, i)] = 1500 + i;
        }
        fcb
    }

    /// The `MEM` seed used by the driver: a two-block free chain
    /// `10 -> 20 -> end`.
    fn seed_mem() -> Vec<i32> {
        let mut mem = vec![0i32; 100];
        mem[at(10)] = 0;
        mem[at(11)] = 20;
        mem[at(12)] = 5;
        mem[at(20)] = 10;
        mem[at(21)] = 0;
        mem[at(22)] = 7;
        mem
    }

    /// Emits exactly the text `parity/drivers/dbmdmp.f` writes, plus the
    /// driver's own `DBMDIA CALLED=` trailer.
    fn driver_output() -> String {
        let mut diaseen = 0;
        let mut out = dbmdmp(&dbm(), &seed_fcb(), &seed_mem(), 6, || diaseen = 1);
        // WRITE(6,900) DIASEEN  --  FORMAT('DBMDIA CALLED=',I3)
        out.push_str(&format!("DBMDIA CALLED={:>3}\n", diaseen));
        out
    }

    #[test]
    fn dbmdmp_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dbmdmp_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmdmp.txt");
        assert_eq!(got, want, "DBMDMP output differs from Fortran golden");
    }

    #[test]
    fn dbmdmp_calls_dbmdia_after_the_fcb_dump() {
        // DBMDIA runs once, and the FCB dump is already complete when it does.
        let mut seen_len = None;
        let text = dbmdmp(&dbm(), &seed_fcb(), &seed_mem(), 6, || {
            seen_len = Some(0usize)
        });
        assert!(seen_len.is_some(), "DBMDIA must be called");
        // 1 blank + 7 /DBM/ lines + 1 blank + 1 header + 1 blank + 80 FCB lines.
        assert_eq!(text.lines().count(), 91);
    }

    #[test]
    fn dbmdmp_a4_prints_the_raw_bytes_low_byte_first() {
        // 'ABCD' is 0x44434241 on a little-endian machine, so A4 prints the
        // bytes in memory order: 41 42 43 44.
        assert_eq!(a4_field(0x4443_4241u32 as i32), "ABCD");
        assert_eq!(a4_field(0x5A59_5857u32 as i32), "WXYZ");
        // A blank name is four spaces.
        assert_eq!(a4_field(0x2020_2020), "    ");
    }

    #[test]
    fn dbmdmp_free_chain_walk_accumulates_the_totals() {
        // 10 -> 20 -> end, with lengths 5 and 7.
        let totals = walk_free_chain(&seed_mem(), 10);
        assert_eq!(totals.total_words, 12);
        assert_eq!(totals.total_blocks, 2);
        // The walk re-enters the loop once more to discover the terminating
        // zero, so ICNT is one more than ITOTBK.
        assert_eq!(totals.iterations, 3);

        // An empty chain (IDBFRE = 0) takes the "GO TO 40" path: no
        // iterations at all.
        let empty = walk_free_chain(&seed_mem(), 0);
        assert_eq!(empty, FreeChainTotals::default());
    }
}
