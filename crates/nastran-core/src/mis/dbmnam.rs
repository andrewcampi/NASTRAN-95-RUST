//! Port of `mds/dbmnam.f` — DMAP name and trailer for a GINO file.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DBMNAM ( IGNAME, NAME, IFILEX )
//!       INTEGER FIST(100), FIAT(100), NAME(2)
//!       INTEGER BLANK, POOL
//!       COMMON / XFIST / FIST
//!       COMMON / XFIAT / FIAT
//!       DATA     POOL / 4HPOOL /, BLANK / 4H    /
//!       IF ( IGNAME .LE. 100 .OR. IGNAME .GE. 400 ) GO TO 100
//!       LIM  = FIST(2)*2 - 1
//!       DO 10 I = 1, LIM, 2
//!       IF ( IGNAME .NE. FIST(2+I) ) GO TO 10
//!       INDEX     = FIST(3+I)
//!       NAME(1)   = FIAT( INDEX+2 )
//!       NAME(2)   = FIAT( INDEX+3 )
//!       GO TO 700
//! 10    CONTINUE
//!       NAME(1)   = 0
//!       NAME(2)   = 0
//!       GO TO 700
//! 100   NAME(1) = IGNAME
//!       NAME(2) = BLANK
//!       IF ( IFILEX .EQ. 22 ) NAME(1) = POOL
//! 700   RETURN
//!       END
//! ```
//!
//! `FIST` and `FIAT` are `COMMON` in the oracle and are explicit parameters
//! here. `NAME` is an output array, so it is `&mut`. The Fortran indexes both
//! tables from one, and the port keeps that indexing so the offsets in the
//! source stay recognisable.

/// `4HPOOL` — the DMAP name used for the pool file.
pub const POOL: i32 = 0x4C4F_4F50;

/// `4H    ` — four blanks, the trailer written for a non-DMAP file.
pub const BLANK: i32 = 0x2020_2020;

/// Port of `SUBROUTINE DBMNAM( IGNAME, NAME, IFILEX )`.
///
/// `fist` is `COMMON /XFIST/ FIST(100)` and `fiat` is `COMMON /XFIAT/
/// FIAT(100)`, both one-based as in the oracle. `name` receives the two `A4`
/// words of the DMAP file name.
pub fn dbmnam(
    igname: i32,
    name: &mut [i32; 2],
    ifilex: i32,
    fist: &[i32; 100],
    fiat: &[i32; 100],
) {
    // One-based accessors, matching the Fortran subscripts.
    let f = |i: i32| fist[(i - 1) as usize];
    let a = |i: i32| fiat[(i - 1) as usize];

    // IF ( IGNAME .LE. 100 .OR. IGNAME .GE. 400 ) GO TO 100
    if igname <= 100 || igname >= 400 {
        name[0] = igname;
        name[1] = BLANK;
        if ifilex == 22 {
            name[0] = POOL;
        }
        return;
    }

    // LIM = FIST(2)*2 - 1 ; DO I = 1, LIM, 2
    let lim = f(2) * 2 - 1;
    let mut i = 1;
    while i <= lim {
        if igname == f(2 + i) {
            let index = f(3 + i);
            name[0] = a(index + 2);
            name[1] = a(index + 3);
            return;
        }
        i += 2;
    }

    // Fell out of the loop: the name is not in the FIST table.
    name[0] = 0;
    name[1] = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render one `A4` word the way the oracle stores it: four characters in
    /// memory order, low byte first on a little-endian machine.
    fn a4(w: i32) -> String {
        w.to_le_bytes().iter().map(|&c| c as char).collect()
    }

    /// Fold non-printable bytes to '.', exactly as the driver does.
    fn text(name: &[i32; 2]) -> String {
        let mut s = String::new();
        for w in name {
            for c in w.to_le_bytes() {
                s.push(if (32..=126).contains(&c) {
                    c as char
                } else {
                    '.'
                });
            }
        }
        s
    }

    /// The exact fixed input of `parity/drivers/dbmnam.f`.
    fn driver_output() -> String {
        let mut fist = [0i32; 100];
        let mut fiat = [0i32; 100];
        fist[1] = 3;
        fist[2] = 101;
        fist[3] = 1;
        fist[4] = 201;
        fist[5] = 2;
        fist[6] = 301;
        fist[7] = 3;
        fiat[2] = 0x4341_5345; // 'CASE'
        fiat[3] = 0x2020_2020;
        fiat[4] = 0x5859_4344; // 'XYCD'
        fiat[5] = 0x2020_2020;
        fiat[6] = 0x5043_4442; // 'PCDB'
        fiat[7] = 0x2020_2020;

        let gin = [101, 201, 301, 150, 100, 400, 22, 22, 99];
        let fix = [1, 1, 1, 1, 1, 1, 22, 1, 1];

        let mut out = String::new();
        for k in 0..9 {
            let mut name = [-999i32; 2];
            dbmnam(gin[k], &mut name, fix[k], &fist, &fiat);
            out.push_str(&format!(
                "CASE {} IGNAME={:>4} IFILEX={:>3} NAME={:08X} {:08X}\n",
                k + 1,
                gin[k],
                fix[k],
                name[0] as u32,
                name[1] as u32
            ));
            out.push_str(&format!("  TEXT=[{}]\n", text(&name)));
        }
        out
    }

    #[test]
    fn dbmnam_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dbmnam_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dbmnam.txt");
        assert_eq!(got, want, "DBMNAM output differs from Fortran golden");
    }

    #[test]
    fn dbmnam_finds_each_fist_entry() {
        let mut fist = [0i32; 100];
        let mut fiat = [0i32; 100];
        fist[1] = 2;
        fist[2] = 101;
        fist[3] = 1;
        fist[4] = 201;
        fist[5] = 2;
        fiat[2] = 0x4341_5345;
        fiat[3] = 0x2020_2020;
        fiat[4] = 0x5859_4344;
        fiat[5] = 0x2020_2020;

        let mut name = [0i32; 2];
        dbmnam(101, &mut name, 1, &fist, &fiat);
        assert_eq!(a4(name[0]), "ESAC");
        assert_eq!(a4(name[1]), "    ");

        dbmnam(201, &mut name, 1, &fist, &fiat);
        assert_eq!(a4(name[0]), "    ");
        assert_eq!(a4(name[1]), "DCYX");
    }

    #[test]
    fn dbmnam_returns_zero_for_a_miss() {
        let fist = [0i32; 100];
        let fiat = [0i32; 100];
        let mut name = [-999i32; 2];
        // FIST(2) is zero, so the loop body never runs.
        dbmnam(150, &mut name, 1, &fist, &fiat);
        assert_eq!(name, [0, 0]);
    }

    #[test]
    fn dbmnam_range_guard_is_inclusive_of_100_and_400() {
        let fist = [0i32; 100];
        let fiat = [0i32; 100];
        let mut name = [0i32; 2];

        // IGNAME = 100 takes the range branch, not the table search.
        dbmnam(100, &mut name, 1, &fist, &fiat);
        assert_eq!(name, [100, BLANK]);

        // IGNAME = 400 also takes the range branch.
        dbmnam(400, &mut name, 1, &fist, &fiat);
        assert_eq!(name, [400, BLANK]);

        // 101 is inside the range and searches the (empty) table.
        dbmnam(101, &mut name, 1, &fist, &fiat);
        assert_eq!(name, [0, 0]);
    }

    #[test]
    fn dbmnam_maps_ifilex_22_to_pool() {
        let fist = [0i32; 100];
        let fiat = [0i32; 100];
        let mut name = [0i32; 2];

        dbmnam(22, &mut name, 22, &fist, &fiat);
        assert_eq!(name, [POOL, BLANK]);
        assert_eq!(a4(name[0]), "POOL");

        // The POOL substitution is keyed on IFILEX, not on IGNAME.
        dbmnam(22, &mut name, 1, &fist, &fiat);
        assert_eq!(name, [22, BLANK]);
    }
}
