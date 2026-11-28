//! Port of `mis/mesage.f` — queue a message and, if it is fatal, terminate.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE MESAGE (NO,PARM,NAME)
//!       INTEGER         PARM,NAME(2)
//!       COMMON /SYSTEM/ IBUF,NOUT,DUM(19),LINKNO
//!       COMMON /MACHIN/ MACH
//!       COMMON /MSGX  / N,M,MSG(4,1)
//!       DATA    LINK1 / 4HNS01 /
//!       N = N + 1
//!       IF (N .LE. M) GO TO 10
//!       N = M
//!       IF (NO .GT. 0) GO TO 120
//!    10 MSG(1,N) = NO
//!       MSG(2,N) = PARM
//!       MSG(3,N) = NAME(1)
//!       MSG(4,N) = NAME(2)
//!       IF (NO .GT. 0) GO TO 120
//!       ...
//! ```
//!
//! `MESAGE` is the front half of the message substrate: it appends
//! `(NO, PARM, NAME(1), NAME(2))` to `COMMON /MSGX/` and returns for a
//! non-fatal message.  A fatal message (`NO .LT. 0`) additionally runs the
//! DIAG-1 traceback path, which prints the message numbers it could not
//! expand, calls `ERRTRC`, and then hands off to `MSGWRT` and `PEXIT`.
//!
//! # What is ported and what is injected
//!
//! The four routines `MESAGE` calls out to are separate modules, so they are
//! injected through [`MesageHost`]:
//!
//! * `SSWTCH` — the DIAG-1 sense switch.
//! * `MSGWRT` — the message printer.
//! * `PEXIT` — the run terminator.
//! * `ERRTRC` — the error traceback hook.
//!
//! Everything else — the queue arithmetic, the `N .GT. M` clamp, the
//! machine/link/message-number filters and the three `FORMAT`s — is
//! reproduced verbatim.
//!
//! # Faithfulness notes
//!
//! * The `N .GT. M` clamp sets `N = M` and then returns *without* storing the
//!   message when `NO .GT. 0`; the queue slot is left untouched.  The port
//!   keeps that ordering.
//! * `FORMAT 100` begins with `/`, so it emits a blank record before the
//!   parenthesised note.  Both records are reproduced.
//! * `FORMAT 80` begins with `1H+`, the Fortran carriage-control "no advance"
//!   character, which gfortran writes literally to a redirected unit.
//!
//! The Fortran remains the oracle; `parity/golden/mesage.txt` is captured
//! from `parity/drivers/mesage.f` built against the pinned baseline.

/// `DATA LINK1 / 4HNS01 /` — the link-1 name that suppresses the traceback.
pub const LINK1: i32 = a4("NS01");

/// Pack four ASCII bytes into the `INTEGER` word a `4H` Hollerith constant
/// produces on a little-endian machine.
pub const fn a4(s: &str) -> i32 {
    let b = s.as_bytes();
    (b[0] as i32) | ((b[1] as i32) << 8) | ((b[2] as i32) << 16) | ((b[3] as i32) << 24)
}

/// The `SAVE`d state `MESAGE` reads and writes.
///
/// `n`/`m`/`msg` are `COMMON /MSGX/`; `mach` is `COMMON /MACHIN/`; `nout` and
/// `linkno` are the second and last words of `COMMON /SYSTEM/`.  `out` stands
/// in for the `NOUT` unit.
#[derive(Clone, Debug)]
pub struct MesageState {
    /// `COMMON /MSGX/ N` — number of queued messages.
    pub n: i32,
    /// `COMMON /MSGX/ M` — queue capacity.
    pub m: i32,
    /// `COMMON /MSGX/ MSG(4,1)` — one `[MSG(1,i) .. MSG(4,i)]` per message.
    pub msg: Vec<[i32; 4]>,
    /// `COMMON /MACHIN/ MACH`.
    pub mach: i32,
    /// `COMMON /SYSTEM/ NOUT` — the output unit.
    pub nout: i32,
    /// `COMMON /SYSTEM/ LINKNO` — the current link number.
    pub linkno: i32,
    /// Bytes written to `NOUT`.
    pub out: String,
}

impl Default for MesageState {
    fn default() -> Self {
        MesageState {
            n: 0,
            m: 0,
            msg: Vec::new(),
            mach: 0,
            nout: 6,
            linkno: 0,
            out: String::new(),
        }
    }
}

impl MesageState {
    /// Append one record to the `NOUT` unit.
    fn rec(&mut self, s: &str) {
        self.out.push_str(s);
        self.out.push('\n');
    }

    /// Append raw text (a host module's records) to the `NOUT` unit.
    fn raw(&mut self, s: &str) {
        self.out.push_str(s);
    }
}

/// The external modules `MESAGE` calls.
pub trait MesageHost {
    /// `CALL SSWTCH (1,J)` — returns `J`, the DIAG-1 sense switch.
    fn sswtch(&mut self, nbit: i32) -> i32;
    /// `CALL MSGWRT` — returns the records written to `NOUT`.
    fn msgwrt(&mut self) -> String;
    /// `CALL PEXIT` — returns the records written to `NOUT`.
    fn pexit(&mut self) -> String;
    /// `CALL ERRTRC (NAME,L)` — returns the records written to `NOUT`.
    fn errtrc(&mut self, name: &str, l: i32) -> String;
}

/// `Iw` edit descriptor: right-justified integer, `*`-filled on overflow.
pub fn iw(v: i32, w: usize) -> String {
    let s = v.to_string();
    if s.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// Port of `SUBROUTINE MESAGE (NO,PARM,NAME)`.
///
/// `name` is the two-word `NAME(1:2)` argument.  The routine returns after
/// queueing a non-fatal message; a fatal one runs the traceback path and then
/// calls `MSGWRT` and `PEXIT` through `host`.
pub fn mesage(state: &mut MesageState, host: &mut dyn MesageHost, no: i32, parm: i32, name: [i32; 2]) {
    // N = N + 1
    state.n += 1;

    // IF (N .LE. M) GO TO 10
    if state.n > state.m {
        // N = M
        state.n = state.m;
        // IF (NO .GT. 0) GO TO 120
        if no > 0 {
            return;
        }
    }

    // 10 MSG(1,N) = NO ; MSG(2,N) = PARM ; MSG(3,N) = NAME(1) ; MSG(4,N) = NAME(2)
    let slot = (state.n - 1) as usize;
    if state.msg.len() <= slot {
        state.msg.resize(slot + 1, [0; 4]);
    }
    state.msg[slot] = [no, parm, name[0], name[1]];

    // IF (NO .GT. 0) GO TO 120
    if no > 0 {
        return;
    }

    // CALL SSWTCH (1,J) ; IF (J .EQ. 0) GO TO 110
    let j = host.sswtch(1);
    if j == 0 {
        finish(state, host);
        return;
    }

    // IF (MACH .EQ. 5) GO TO 20 ; GO TO 110
    if state.mach != 5 {
        finish(state, host);
        return;
    }

    // 20 IF (LINKNO .EQ. LINK1) GO TO 110
    if state.linkno == LINK1 {
        finish(state, host);
        return;
    }

    // I = IABS(MSG(1,N))
    let i = state.msg[slot][0].abs();

    // IF (I.EQ.8 .OR. I.EQ.119 .OR. I.EQ.45 .OR. I.EQ.50) GO TO 110
    if i == 8 || i == 119 || i == 45 || i == 50 {
        finish(state, host);
        return;
    }

    // IF (I .NE. 30) GO TO 30
    if i == 30 {
        // J = MSG(2,N)
        let j = state.msg[slot][1];
        // insufficient core
        if j == 142 || j == 289 || j == 296 || j == 253 || j == 365 {
            finish(state, host);
            return;
        }
        // insufficient time
        if j == 234 || j == 228 {
            finish(state, host);
            return;
        }
    }

    // 30 WRITE (NOUT,40) N
    let n = state.n;
    state.rec(&format!(
        "0*** DUE TO SYSTEM ERROR-TRACEBACK, THE TEXT(S) OF THE FOLLOWING{} MSG NO(S). CAN NOT BE PRINTED",
        iw(n, 3)
    ));

    // DO 90 K = 1,N
    for k in 1..=n {
        let m1 = state.msg[(k - 1) as usize][0];
        let m2 = state.msg[(k - 1) as usize][1];
        // I = MSG(1,K) ; IF (IABS(I) .EQ. 30) GO TO 50 ; J = 3000 + IABS(I) ; GO TO 60
        let (i, j) = if m1.abs() == 30 {
            // 50 I = MSG(2,K) ; J = 2000 + IABS(I)
            (m2, 2000 + m2.abs())
        } else {
            (m1, 3000 + m1.abs())
        };
        // 60 WRITE (NOUT,70) I,J
        state.rec(&format!("     ERROR{} (or {})", iw(i, 4), iw(j, 5)));
        // IF (I.NE.30 .AND. MSG(2,K).GT.100 .AND. MSG(2,K).LT.400) WRITE (NOUT,80) MSG(2,K)
        if i != 30 && m2 > 100 && m2 < 400 {
            state.rec(&format!("+{}{}", " ".repeat(30), format!("GINO UNIT={}", iw(m2, 4))));
        }
    }

    // WRITE (NOUT,100) — the leading `/` emits a blank record first.
    state.rec("");
    state.rec(
        "     (SEE MESSAGES IN USER MANUAL SECTIONS 6.4 AND 6.5, AND IGNORE ANY COMPUTER FATAL MESSAGE HEREAFTER OR IN THE LOG FILE)",
    );

    // CALL ERRTRC ('MESAGE  ',105)
    let s = host.errtrc("MESAGE  ", 105);
    state.raw(&s);

    finish(state, host);
}

/// `110 CALL MSGWRT` / `CALL PEXIT` — the shared fatal tail.
fn finish(state: &mut MesageState, host: &mut dyn MesageHost) {
    let s = host.msgwrt();
    state.raw(&s);
    let s = host.pexit();
    state.raw(&s);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic stand-ins for the four external modules, byte-identical
    /// to the stubs at the bottom of `parity/drivers/mesage.f`.
    struct StubHost {
        jdiag: i32,
    }

    impl MesageHost for StubHost {
        fn sswtch(&mut self, _nbit: i32) -> i32 {
            self.jdiag
        }
        fn msgwrt(&mut self) -> String {
            "MSGWRT CALLED\n".to_string()
        }
        fn pexit(&mut self) -> String {
            "PEXIT CALLED\n".to_string()
        }
        fn errtrc(&mut self, name: &str, l: i32) -> String {
            format!("ERRTRC CALLED NAME={} L={}\n", name, iw(l, 5))
        }
    }

    /// The fixed base state the driver resets before every case.
    fn base() -> MesageState {
        let mut st = MesageState::default();
        st.nout = 6;
        st.linkno = 0;
        st.mach = 5;
        st.n = 0;
        st.m = 8;
        st.msg = vec![[0; 4]; 8];
        st
    }

    /// The 20 fixed cases of `parity/drivers/mesage.f`, in driver order.
    ///
    /// Returns the state, the `(NO, PARM)` arguments and the DIAG-1 value.
    fn case(k: i32) -> (MesageState, i32, i32, i32) {
        let mut st = base();
        let no: i32;
        let parm: i32;
        let mut jdiag = 0;
        match k {
            1 => {
                no = 5;
                parm = 7;
            }
            2 => {
                st.n = 8;
                no = 5;
                parm = 7;
            }
            3 => {
                no = -5;
                parm = 7;
            }
            4 => {
                no = -5;
                parm = 7;
                jdiag = 1;
                st.linkno = LINK1;
            }
            5 => {
                no = -8;
                parm = 7;
                jdiag = 1;
            }
            6 => {
                no = -30;
                parm = 142;
                jdiag = 1;
            }
            7 => {
                no = -30;
                parm = 234;
                jdiag = 1;
            }
            8 => {
                no = -30;
                parm = 999;
                jdiag = 1;
            }
            9 => {
                no = -45;
                parm = 7;
                jdiag = 1;
            }
            10 => {
                no = -5;
                parm = 7;
                jdiag = 1;
                st.mach = 4;
            }
            11 => {
                no = -30;
                parm = 289;
                jdiag = 1;
            }
            12 => {
                no = -30;
                parm = 296;
                jdiag = 1;
            }
            13 => {
                no = -30;
                parm = 253;
                jdiag = 1;
            }
            14 => {
                no = -30;
                parm = 365;
                jdiag = 1;
            }
            15 => {
                no = -30;
                parm = 228;
                jdiag = 1;
            }
            16 => {
                no = -119;
                parm = 7;
                jdiag = 1;
            }
            17 => {
                no = -50;
                parm = 7;
                jdiag = 1;
            }
            18 => {
                st.n = 3;
                st.msg[0] = [-1, 101, 0, 0];
                st.msg[1] = [-30, 30, 0, 0];
                st.msg[2] = [-2, 250, 0, 0];
                no = -30;
                parm = 999;
                jdiag = 1;
            }
            19 => {
                st.n = 2;
                st.msg[0] = [-3, 200, 0, 0];
                st.msg[1] = [-4, 99, 0, 0];
                no = -30;
                parm = 999;
                jdiag = 1;
            }
            20 => {
                st.n = 2;
                st.msg[0] = [-30, 30, 0, 0];
                st.msg[1] = [-7, 300, 0, 0];
                no = -30;
                parm = 999;
                jdiag = 1;
            }
            _ => unreachable!("driver has 20 cases"),
        }
        (st, no, parm, jdiag)
    }

    /// Replay `parity/drivers/mesage.f` and return the text it prints.
    fn run_driver() -> String {
        let name = [a4("ABCD"), a4("EFGH")];
        let mut out = String::new();
        for k in 1..=20 {
            let (mut st, no, parm, jdiag) = case(k);
            let mut host = StubHost { jdiag };
            out.push_str(&format!("--- CASE {} BEGIN ---\n", iw(k, 2)));
            mesage(&mut st, &mut host, no, parm, name);
            out.push_str(&st.out);
            let m1 = st.msg[0];
            out.push_str(&format!(
                "--- CASE {} END N={} M={} MSG={}{}{}{}\n",
                iw(k, 2),
                iw(st.n, 2),
                iw(st.m, 2),
                iw(m1[0], 12),
                iw(m1[1], 12),
                iw(m1[2], 12),
                iw(m1[3], 12)
            ));
        }
        out
    }

    /// The golden captured from the pinned Fortran baseline.
    fn golden() -> String {
        include_str!("../../../../parity/golden/mesage.txt").to_string()
    }

    #[test]
    fn driver_matches_golden_byte_for_byte() {
        let got = run_driver();
        let want = golden();
        if got != want {
            let mut diff = String::new();
            for (n, (a, b)) in got.lines().zip(want.lines()).enumerate() {
                if a != b {
                    diff.push_str(&format!("line {}:\n  rust: {:?}\n  fort: {:?}\n", n + 1, a, b));
                }
            }
            let gl = got.lines().count();
            let wl = want.lines().count();
            if gl != wl {
                diff.push_str(&format!("line count: rust {} fort {}\n", gl, wl));
            }
            panic!("MESAGE output differs from parity/golden/mesage.txt:\n{}", diff);
        }
    }
}
