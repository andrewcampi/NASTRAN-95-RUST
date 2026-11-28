//! Port of `mds/waltim.f` — the wall clock time in seconds past midnight.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!       SUBROUTINE WALTIM (WALSEC)
//!       INTEGER WALSEC, TIME(3)
//!       CALL ITIME ( TIME )
//!       WALSEC = TIME(1) * 3600 + TIME(2) * 60 + TIME(3)
//!       RETURN
//!       END
//! ```
//!
//! `ITIME` is the machine dependent clock and is not part of this ticket, so
//! it is modelled as the [`Itime`] trait and supplied by the caller. The
//! arithmetic is `INTEGER` throughout and keeps the Fortran left-to-right
//! association `(TIME(1)*3600 + TIME(2)*60) + TIME(3)`.

/// The machine dependent `ITIME` that `WALTIM` calls.
///
/// `CALL ITIME(TIME)` fills `TIME(1)` with the hour, `TIME(2)` with the
/// minute and `TIME(3)` with the second. The real routine is the `ITIME`
/// intrinsic on the pinned baseline and is not part of this ticket.
pub trait Itime {
    /// `CALL ITIME(TIME)`.
    fn itime(&mut self) -> [i32; 3];
}

/// Port of `SUBROUTINE WALTIM (WALSEC)`.
///
/// `WALSEC = TIME(1) * 3600 + TIME(2) * 60 + TIME(3)`, evaluated left to
/// right in `INTEGER` arithmetic.
#[inline]
pub fn waltim<I: Itime>(itime: &mut I, walsec: &mut i32) {
    let time = itime.itime();
    *walsec = time[0] * 3600 + time[1] * 60 + time[2];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the `ITIME` intrinsic, matching `DRVITIME` in
    /// `parity/drivers/waltim.f`.
    struct FixedItime {
        time: [i32; 3],
    }

    impl Itime for FixedItime {
        fn itime(&mut self) -> [i32; 3] {
            self.time
        }
    }

    /// The `(hour, minute, second)` readings `parity/drivers/waltim.f` uses.
    const CASES: [[i32; 3]; 6] = [
        [0, 0, 0],
        [1, 2, 3],
        [23, 59, 59],
        [12, 0, 0],
        [0, 0, 1],
        [10, 30, 45],
    ];

    /// Emit exactly the text produced by `parity/drivers/waltim.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for (i, time) in CASES.iter().enumerate() {
            let mut itime = FixedItime { time: *time };
            let mut walsec = -1_i32;
            waltim(&mut itime, &mut walsec);
            out.push_str(&format!(
                "CASE {} {:>2} {:>2} {:>2} {:>6}\n",
                i + 1,
                time[0],
                time[1],
                time[2],
                walsec
            ));
        }
        out
    }

    #[test]
    fn waltim_matches_fortran_golden() {
        let golden = include_str!("../../../../parity/golden/waltim.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "WALTIM output diverges from Fortran golden");
    }

    #[test]
    fn waltim_seconds_past_midnight() {
        let mut itime = FixedItime { time: [1, 2, 3] };
        let mut walsec = -1_i32;
        waltim(&mut itime, &mut walsec);
        assert_eq!(walsec, 3600 + 120 + 3);
    }

    #[test]
    fn waltim_last_second_of_the_day() {
        let mut itime = FixedItime {
            time: [23, 59, 59],
        };
        let mut walsec = -1_i32;
        waltim(&mut itime, &mut walsec);
        assert_eq!(walsec, 86_399);
    }
}
