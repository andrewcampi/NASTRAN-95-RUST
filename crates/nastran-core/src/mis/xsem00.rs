//! Port of `mis/xsem00.f` — the link-1 executive.
//!
//! `XSEM00` runs the preface, then loops over the OSCAR entries held in the
//! `POOL` data block. For each entry it builds the FIST (`/XFIST/`), the
//! `/BLANK/` parameter list and the `/XVPS/` indirection, and dispatches to
//! the module named by the high half of OSCAR word 3.
//!
//! The Fortran has no `RETURN`: every path ends either in a dispatched
//! module (`GO TO 10`, i.e. the next OSCAR entry) or in a fatal `MESAGE`.
//! The port keeps that shape — [`xsem00`] returns only when a fatal message
//! has been emitted.
//!
//! # Callees
//!
//! `XSEM00` calls 20-odd external routines. They are not ported here; the
//! caller supplies them through the [`Xsem00Calls`] trait. That keeps the
//! executive's own control flow — the part this ticket is about — testable
//! against the pinned baseline without dragging in the whole link-1 runtime.
//!
//! # `A4` words
//!
//! Several `/OSCENT/` words hold four-character names rather than numbers.
//! The baseline stores them as `INTEGER` words whose bytes are the name in
//! order, which on the pinned little-endian build means the first character
//! is the low byte. [`a4`] and [`un_a4`] use exactly that packing, so the
//! integer values the driver prints for `INOSCR(1..8)` match the golden.
//!
//! # The `MASK` quirk
//!
//! `btstrp.f` declares `COMMON /SEM / A, MASK2, MASK3, LNKNOS(15)` and then
//! assigns a *local* variable named `MASK`, so the first word of `/SEM/` is
//! never written and the pinned baseline runs with `MASK = 0`. `XSEM00`
//! uses that word to decode the OSCAR type code and the DMAP sequence
//! number, so with the baseline value both are always 0. The port takes
//! `mask` as state and reproduces whatever the caller supplies; the driver
//! exercises both the untouched value and the 1995 value 32767.
//!
//! The Fortran remains the oracle; `parity/golden/xsem00.txt` is captured
//! from `parity/drivers/xsem00.f` built against the pinned baseline.

/// Pack four ASCII bytes into the `A4` word the baseline stores.
///
/// The pinned build is little-endian, so the first character is the low
/// byte: `a4(b"XCHK") == 0x4B48_4358 == 1263027032`.
pub const fn a4(s: &[u8; 4]) -> i32 {
    (s[0] as i32) | ((s[1] as i32) << 8) | ((s[2] as i32) << 16) | ((s[3] as i32) << 24)
}

/// Unpack an `A4` word back to its four bytes.
pub fn un_a4(v: i32) -> [u8; 4] {
    [v as u8, (v >> 8) as u8, (v >> 16) as u8, (v >> 24) as u8]
}

/// Render an `A4` word as a `String` of exactly four characters.
pub fn a4_str(v: i32) -> String {
    un_a4(v).iter().map(|&b| b as char).collect()
}

/// The `I4` edit descriptor, including the `****` overflow the baseline
/// writes when the value needs more than four characters.
///
/// `XSEM00` writes the DMAP sequence number into `WORDC` (equivalenced to
/// `WORDB(1)`) with `FORMAT(I4)`. The driver's sequence number is 32763,
/// which does not fit, so the baseline stores `****` there.
pub fn i4_field(v: i32) -> [u8; 4] {
    let s = format!("{}", v);
    let b = s.as_bytes();
    if b.len() <= 4 {
        let mut out = [b' '; 4];
        out[4 - b.len()..].copy_from_slice(b);
        out
    } else {
        *b"****"
    }
}

/// The `/SEM/`, `/SYSTEM/`, `/XFIST/`, `/XPFIST/`, `/OSCENT/`, `/BLANK/`,
/// `/XVPS/` and `/MSGX/` state `XSEM00` reads and writes.
#[derive(Clone, Debug)]
pub struct Xsem00 {
    /// `/SEM/` word 1 — the type-code / sequence-number mask.
    pub mask: i32,
    /// `/SEM/` word 2.
    pub mask2: i32,
    /// `/SEM/` word 3 — the `/XVPS/` index mask.
    pub mask3: i32,
    /// `/MACHIN/` `MACH`.
    pub mach: i32,
    /// `/SYSTEM/` `NBPC`.
    pub nbpc: i32,
    /// `/SYSTEM/` `NBPW`.
    pub nbpw: i32,
    /// `/SYSTEM/` `NCPW`.
    pub ncpw: i32,
    /// `/SYSTEM/` `SYSBUF`.
    pub sysbuf: i32,
    /// `/SYSTEM/` `XX(1)`, equivalenced to `NOUT`.
    pub nout: i32,
    /// `/SYSTEM/` `XX(19)`, equivalenced to `PLOTF`.
    pub plotf: i32,
    /// `/SYSTEM/` `XX(17)`, equivalenced to `ITMBGN`.
    pub itmbgn: i32,
    /// `/SYSTEM/` `LINKNO`.
    pub linkno: i32,
    /// `/SYSTEM/` `ISPERLNK`.
    pub isperlnk: i32,
    /// `/XFIST/` `FIST(2)`.
    pub fist: [i32; 2],
    /// `/XPFIST/` `FSTRST`.
    pub fstrst: i32,
    /// `/OSCENT/` `INOSCR(200)`.
    pub inoscr: [i32; 200],
    /// `/BLANK/` `PARAM(100)`.
    pub param: [i32; 100],
    /// `/XVPS/` `VPS(1)` — the variable-parameter table.
    pub vps: Vec<i32>,
    /// `/MSGX/` `NMSG`.
    pub nmsg: i32,
    /// Everything `XSEM00` writes to `NOUT`, in order.
    pub out: String,
}

impl Xsem00 {
    /// A fresh executive state with the driver's initial values.
    pub fn new() -> Self {
        Xsem00 {
            mask: 0,
            mask2: 0,
            mask3: 0,
            mach: 0,
            nbpc: 0,
            nbpw: 0,
            ncpw: 0,
            sysbuf: 0,
            nout: 6,
            plotf: 0,
            itmbgn: 0,
            linkno: 0,
            isperlnk: 0,
            fist: [0; 2],
            fstrst: 0,
            inoscr: [0; 200],
            param: [0; 100],
            vps: vec![0; 200],
            nmsg: 0,
            out: String::new(),
        }
    }

    /// Append one line to the `NOUT` stream.
    pub fn emit(&mut self, line: &str) {
        self.out.push_str(line);
        self.out.push('\n');
    }
}

impl Default for Xsem00 {
    fn default() -> Self {
        Self::new()
    }
}

/// The external routines `XSEM00` calls.
///
/// Each method mirrors one Fortran call. The `x` argument is the executive
/// state, so a callee can read `/SYSTEM/`, `/XFIST/` and friends exactly as
/// the Fortran callee would through its own `COMMON` blocks.
pub trait Xsem00Calls {
    /// `CALL BTSTRP` — fill `/MACHIN/` and `/SEM/`.
    fn btstrp(&mut self, x: &mut Xsem00);

    /// `CALL TDATE(XX(14))` — the run date, written to `/SYSTEM/` word 14.
    fn tdate(&mut self, x: &mut Xsem00) -> i32;

    /// `CALL CONMSG(WORDB,NWORDS,IDUMMY)` — print four `A4` words.
    fn conmsg(&mut self, x: &mut Xsem00, words: &[i32; 4], nwords: i32, idummy: i32);

    /// `CALL SEMINT(DEBUG1)` — initialise the message system.
    fn semint(&mut self, x: &mut Xsem00, debug1: i32);

    /// `KORSZ(I)` — the size of the open core.
    fn korsz(&mut self, x: &mut Xsem00) -> i32;

    /// `CALL MSGWRT` — flush the message buffer.
    fn msgwrt(&mut self, x: &mut Xsem00);

    /// `CALL OPEN(*alt,NAMFIL,INOSCR,OP)` — returns `true` when the
    /// alternate return is taken. The buffer is `/OSCENT/ INOSCR`, which the
    /// callee reaches through `x`.
    fn open(&mut self, x: &mut Xsem00, namfil: i32, op: i32) -> bool;

    /// `CALL READ(*eof,*rec,FILE,INOSCR,N,IEORFL,M)`.
    ///
    /// Returns `0` for the normal return, `1` for the first alternate return
    /// (end of file) and `2` for the second (a record was read). The buffer
    /// is `/OSCENT/ INOSCR`, which the callee reaches through `x`.
    fn read(&mut self, x: &mut Xsem00, file: i32, n: i32, ieor: i32) -> i32;

    /// `CALL CLOSE(FILE,IOP)`.
    fn close(&mut self, x: &mut Xsem00, file: i32, iop: i32);

    /// `CALL GNFIST(FILENM,FISTNM,MODNO)` — look a file up in the FIST.
    fn gnfist(&mut self, x: &mut Xsem00, filenm: [i32; 2], fistnm: i32, modno: &mut i32);

    /// `CALL TMTOGO(KTIME)` — seconds of run time remaining.
    fn tmtogo(&mut self, x: &mut Xsem00) -> i32;

    /// `CALL SSWTCH(NBIT,L)` — read a sense switch.
    fn sswtch(&mut self, x: &mut Xsem00, nbit: i32) -> i32;

    /// `CALL MESAGE(NO,PARM,NAME)` — returns `true` when `NO < 0`, i.e. the
    /// message is fatal and the baseline terminates the run.
    fn mesage(&mut self, x: &mut Xsem00, no: i32, parm: i32, name: [i32; 2]) -> bool;

    /// The computed `GO TO` target: run the module at dispatch `label`.
    fn dispatch(&mut self, x: &mut Xsem00, label: i32);
}

/// The computed `GO TO` table from `XSEM00`'s dispatch chain.
///
/// The Fortran walks 21 blocks of ten entries, subtracting 10 from `MODX`
/// after each block, then a final block of seven. Entry `n` (1-based) is the
/// label for `MODX == n`; `940` is the "link specifications incorrect"
/// error, and the rest are module entry points.
pub const DISPATCH: [i32; 217] = [
    940, 940, 2003, 940, 2005, 2006, 2007, 2008, 2009, 2010,
    2011, 2012, 2013, 2014, 2015, 2016, 2017, 2018, 2019, 2020,
    2021, 2022, 2023, 2024, 2025, 2026, 2027, 2028, 2029, 2030,
    2031, 2032, 2033, 2034, 2035, 2036, 2037, 2038, 2039, 2040,
    2041, 2042, 2043, 2044, 2045, 2046, 2047, 2048, 2049, 2050,
    2051, 2052, 2053, 2054, 2055, 2056, 2057, 2058, 2059, 2060,
    2061, 2062, 2063, 2064, 2065, 2066, 2067, 2068, 2069, 2070,
    2071, 2072, 2073, 2074, 2075, 2076, 2077, 2078, 2079, 2080,
    2081, 2082, 2083, 2084, 2085, 2086, 2087, 2088, 2089, 2090,
    2091, 2092, 2093, 2094, 2095, 2096, 2097, 2098, 2099, 2100,
    2101, 2102, 2103, 2104, 2105, 2106, 2107, 2108, 2109, 2110,
    2111, 2112, 2113, 2114, 2115, 2116, 2117, 2118, 2119, 2120,
    2121, 2122, 2123, 2124, 2125, 2126, 2127, 2128, 2129, 2130,
    2131, 2132, 2133, 2134, 2135, 2136, 2137, 2138, 2139, 2140,
    2141, 2142, 2143, 2144, 2145, 2146, 2147, 2148, 2149, 2150,
    2151, 2152, 2153, 2154, 2155, 2156, 2157, 2158, 2159, 2160,
    2161, 2162, 2163, 2164, 2165, 2166, 2167, 2168, 2169, 2170,
    2171, 2172, 2173, 2174, 2175, 2176, 2177, 2178, 2179, 2180,
    2181, 2182, 2183, 2184, 2185, 2186, 2187, 2188, 2189, 2190,
    2191, 2192, 2193, 2194, 2195, 2196, 2197, 2198, 2199, 2200,
    2201, 2202, 2203, 2204, 2205, 2206, 2207, 2208, 2209, 2210,
    2211, 2212, 2213, 2214, 2215, 2216, 2217,
];

/// Resolve `MODX` to its dispatch label, reproducing the Fortran's
/// subtract-ten-then-test chain.
///
/// Returns the label and the *modified* `MODX`. The Fortran decrements
/// `MODX` by ten after each block, so by the time an out-of-range selector
/// falls through to label 940 the value printed there is `MODX - 210`.
pub fn dispatch_label(modx: i32) -> (i32, i32) {
    let mut m = modx;
    for block in 0..21 {
        if (1..=10).contains(&m) {
            return (DISPATCH[block * 10 + (m - 1) as usize], m);
        }
        m -= 10;
    }
    if (1..=7).contains(&m) {
        return (DISPATCH[210 + (m - 1) as usize], m);
    }
    (940, m)
}

/// `SUBNAM` — the name `XSEM00` reports in its fatal messages.
const SUBNAM: [i32; 2] = [a4(b"XSEM"), a4(b"00  ")];

/// Emit the `990` block: the `1006` logic-error line and the fatal `MESAGE`.
fn fatal<C: Xsem00Calls>(x: &mut Xsem00, calls: &mut C, kode: i32) {
    x.emit(&format!(
        "0*** SYSTEM FATAL MESSAGE 1006, LINK DRIVER LOGIC ERROR- CODE =,{:4}",
        kode
    ));
    calls.mesage(x, -37, 0, SUBNAM);
}

/// `KHRFN1(WORD,I,SRC,J)` — replace byte `I` of `WORD` with byte `J` of
/// `SRC`. Both indices are 1-based, as in the Fortran.
fn khrfn1(word: i32, i: usize, src: i32, j: usize) -> i32 {
    let mut w = un_a4(word);
    let s = un_a4(src);
    w[i - 1] = s[j - 1];
    a4(&w)
}


/// Concatenate four `A4` words into the 16-character field `4A4` prints.
fn wordb_str(w: &[i32; 4]) -> String {
    w.iter().map(|&v| a4_str(v)).collect()
}

/// Port of `SUBROUTINE XSEM00`.
///
/// Runs the preface, then loops over the OSCAR entries. Returns only after a
/// fatal `MESAGE`; the Fortran has no `RETURN`.
///
/// The body is a label machine rather than nested loops because the Fortran
/// jumps freely between the file passes, the parameter pass and the error
/// exits. Each arm below is one numbered statement of the original.
pub fn xsem00<C: Xsem00Calls>(x: &mut Xsem00, calls: &mut C) {
    // CALL BTSTRP
    calls.btstrp(x);
    // LVAX = MACH .EQ. 5
    let _lvax = x.mach == 5;
    // KSCR = LSHIFT(1,NBPW-4*NBPC)
    let _kscr = 1i32.wrapping_shl((x.nbpw - 4 * x.nbpc) as u32);
    // CALL TDATE(XX(14))
    let _date = calls.tdate(x);

    let mut wordb = [a4(b"SEM1"), a4(b"BEGN"), a4(b"    "), a4(b"    ")];
    let worde = [a4(b"BEGN"), a4(b"END ")];
    let iblnk = a4(b"    ");
    let exit = a4(b"EXIT");
    let xequ = a4(b"XEQU");
    let xpur = a4(b"XPUR");
    let xsav = a4(b"XSAV");
    let ychk = a4(b"XCHK");
    let equiv = [a4(b"EQUI"), a4(b"V   ")];
    let purge = [a4(b"PURG"), a4(b"E   ")];
    let pool = a4(b"POOL");
    let mut scrtch = [a4(b"SCRA"), a4(b"TCH0"), a4(b"TCH0")];
    let numbr: [i32; 10] = [
        a4(b"1   "),
        a4(b"2   "),
        a4(b"3   "),
        a4(b"4   "),
        a4(b"5   "),
        a4(b"6   "),
        a4(b"7   "),
        a4(b"8   "),
        a4(b"9   "),
        a4(b"0   "),
    ];

    // CALL CONMSG(WORDB,2,1)
    calls.conmsg(x, &wordb, 2, 1);
    // CALL SEMINT(0)
    calls.semint(x, 0);
    // ISPERLNK = 1
    x.isperlnk = 1;
    // WORDB(2) = WORDE(2)
    wordb[1] = worde[1];
    // CALL CONMSG(WORDB,2,1)
    calls.conmsg(x, &wordb, 2, 1);
    // IPLOT = PLOTF ; IF (PLOTF .LT. 0) PLOTF = 1
    let _iplot = x.plotf;
    if x.plotf < 0 {
        x.plotf = 1;
    }
    // IBUF1 = KORSZ(DATABF) - SYSBUF
    let _ibuf1 = calls.korsz(x) - x.sysbuf;

    // Loop-carried locals. The Fortran keeps these in static storage, so
    // they survive the `GO TO 10` back edge.
    let mut typecd = 0i32;
    let mut modno = 0i32;
    let mut modx = 0i32;
    let mut opntr = 0usize;
    let mut fistnm = 0i32;
    let mut mm = 0i32;
    let mut j = 0i32;
    let mut i = 0i32;
    let mut j1 = 0i32;
    let mut j2 = 0i32;
    let mut j3 = 0i32;
    let mut j5 = 0i32;
    let mut l = 0i32;
    let mut ll = 0i32;
    let mut ii = 0usize;
    let mut parmn = 0i32;
    let mut parml = 0i32;
    let mut vpsx = 0usize;
    let mut vparml = 0i32;

    let mut label: i32 = 20;
    loop {
        match label {
            // 10: return here after a module has executed
            10 => {
                if x.inoscr[3] == xsav || x.inoscr[3] == ychk {
                    label = 20;
                } else {
                    wordb[3] = worde[1];
                    calls.conmsg(x, &wordb, 4, 222222);
                    label = 20;
                }
            }
            // 20: IF (NMSG .GT. 0) CALL MSGWRT ; CALL OPEN(*270,POOL,...,2)
            20 => {
                if x.nmsg > 0 {
                    calls.msgwrt(x);
                }
                label = if calls.open(x, pool, 2) { 270 } else { 30 };
            }
            // 30: CALL READ(*280,*40,POOL,INOSCR,200,1,ERRFLG)
            30 => {
                label = match calls.read(x, pool, 200, 1) {
                    0 => 290,
                    1 => 280,
                    _ => 40,
                };
            }
            // 40: IF (INOSCR(6)) 50,30,30
            40 => {
                label = if x.inoscr[5] < 0 { 50 } else { 30 };
            }
            // 50: CALL CLOSE(POOL,2) ; TYPECD = ANDF(INOSCR(3),MASK)
            50 => {
                calls.close(x, pool, 2);
                typecd = x.inoscr[2] & x.mask;
                // 102: IF (TYPECD .GT. 2) GO TO 200
                label = if typecd > 2 { 200 } else { 60 };
            }
            // 60: MODNO = INOSCR(2) ; FIST(2) = FSTRST ; OPNTR = 7
            60 => {
                modno = x.inoscr[1];
                x.fist[1] = x.fstrst;
                opntr = 6;
                mm = 110;
                fistnm = 101;
                label = 70;
            }
            // 70: J = INOSCR(OPNTR) ; OPNTR = OPNTR + 1
            70 => {
                j = x.inoscr[opntr];
                opntr += 1;
                if j == 0 {
                    label = 100;
                } else {
                    i = 1;
                    label = 80;
                }
            }
            // 80: CALL GNFIST(INOSCR(OPNTR),FISTNM,MODNO) ; IF (MODNO) 60,260,80
            80 => {
                calls.gnfist(
                    x,
                    [x.inoscr[opntr], x.inoscr[opntr + 1]],
                    fistnm,
                    &mut modno,
                );
                label = if modno < 0 {
                    60
                } else if modno == 0 {
                    260
                } else {
                    90
                };
            }
            // 90: OPNTR = OPNTR + 3 ; FISTNM = FISTNM + 1
            90 => {
                opntr += 3;
                fistnm += 1;
                i += 1;
                label = if i <= j { 80 } else { 100 };
            }
            // 100: GO TO MM,(110,120)
            100 => {
                label = mm;
            }
            // 110: IF (TYPECD.EQ.2) GO TO 120 ; FISTNM = 201 ; GO TO 70
            110 => {
                if typecd == 2 {
                    label = 120;
                } else {
                    mm = 120;
                    fistnm = 201;
                    label = 70;
                }
            }
            // 120: process scratch files
            120 => {
                j1 = x.inoscr[opntr];
                if j1 == 0 {
                    label = 140;
                } else {
                    fistnm = 301;
                    scrtch[1] = scrtch[2];
                    ll = 1;
                    l = 0;
                    j = 1;
                    label = 130;
                }
            }
            // 130: build SCRTCH(2) and look it up
            130 => {
                l += 1;
                if l == 10 {
                    scrtch[1] = khrfn1(scrtch[1], 3, numbr[(ll - 1) as usize], 1);
                }
                scrtch[1] = khrfn1(scrtch[1], 4, numbr[(l - 1) as usize], 1);
                calls.gnfist(x, [scrtch[0], scrtch[1]], fistnm, &mut modno);
                label = if l != 10 { 125 } else { 126 };
            }
            // the `IF (L .NE. 10) GO TO 125` tail of the DO 130 body
            126 => {
                l = 0;
                ll += 1;
                label = 125;
            }
            // 125: IF (MODNO) 60,260,130
            125 => {
                label = if modno < 0 {
                    60
                } else if modno == 0 {
                    260
                } else {
                    131
                };
            }
            // 130: FISTNM = FISTNM + 1 (the DO 130 terminal statement)
            131 => {
                fistnm += 1;
                j += 1;
                label = if j <= j1 { 130 } else { 140 };
            }
            // 140: OPNTR = OPNTR + 1 ; PARMN = INOSCR(OPNTR)
            140 => {
                opntr += 1;
                parmn = x.inoscr[opntr];
                if parmn == 0 {
                    label = 200;
                } else {
                    ii = 1;
                    opntr += 1;
                    j2 = 1;
                    label = 190;
                }
            }
            // 190: the DO 190 head
            190 => {
                if j2 > parmn {
                    label = 200;
                } else if x.inoscr[opntr] < 0 {
                    label = 170;
                } else {
                    label = 150;
                }
            }
            // 150: constant parameter
            150 => {
                parml = x.inoscr[opntr];
                opntr += 1;
                j3 = 1;
                label = 160;
            }
            // 160: DO 160 J3=1,PARML
            160 => {
                if j3 > parml {
                    label = 191;
                } else {
                    x.param[ii - 1] = x.inoscr[opntr];
                    ii += 1;
                    opntr += 1;
                    j3 += 1;
                    label = 160;
                }
            }
            // 190: CONTINUE after a constant parameter
            191 => {
                j2 += 1;
                label = 190;
            }
            // 170: variable parameter, moved in through the VPS table
            170 => {
                // VPSX is 1-based: VPS(VPSX-1) is the length, VPS(VPSX) the
                // first value.
                vpsx = (x.inoscr[opntr] & x.mask3) as usize;
                opntr += 1;
                vparml = x.vps[vpsx - 2];
                j5 = 1;
                label = 180;
            }
            // 180: DO 180 J5=1,VPARML
            180 => {
                if j5 > vparml {
                    label = 192;
                } else {
                    x.param[ii - 1] = x.vps[vpsx - 1];
                    ii += 1;
                    vpsx += 1;
                    j5 += 1;
                    label = 180;
                }
            }
            // 190: CONTINUE after a variable parameter
            192 => {
                j2 += 1;
                label = 190;
            }
            // 200: MODX = RSHIFT(INOSCR(3),16)
            200 => {
                modx = x.inoscr[2] >> 16;
                label = 245;
            }
            // 245: pick the module name to report
            245 => {
                wordb[1] = x.inoscr[3];
                wordb[2] = x.inoscr[4];
                if x.inoscr[3] != xequ && x.inoscr[3] != xpur {
                    label = 250;
                } else if x.inoscr[3] != xequ {
                    label = 248;
                } else {
                    wordb[1] = equiv[0];
                    wordb[2] = equiv[1];
                    label = 250;
                }
            }
            // 248: XPUR is reported as PURGE
            248 => {
                wordb[1] = purge[0];
                wordb[2] = purge[1];
                label = 250;
            }
            // 250: time check, then the "module began" CONMSG
            250 => {
                let ktime = calls.tmtogo(x);
                if ktime <= 0 && wordb[1] != exit {
                    // A negative MESAGE number is fatal: the baseline STOPs.
                    if calls.mesage(x, -50, 0, [wordb[1], wordb[2]]) {
                        return;
                    }
                }
                if x.inoscr[3] == xsav || x.inoscr[3] == ychk {
                    label = 1000;
                } else {
                    wordb[0] = iblnk;
                    wordb[3] = worde[0];
                    // IDIN = ANDF(INOSCR(6),MASK) ; WRITE(WORDC,251) IDIN
                    let idin = x.inoscr[5] & x.mask;
                    wordb[0] = a4(&i4_field(idin));
                    calls.conmsg(x, &wordb, 4, 111111);
                    label = 1000;
                }
            }
            // 260: module requirements exceed the available files
            260 => {
                x.inoscr[5] &= x.mask;
                calls.mesage(x, -18, x.inoscr[5], [x.inoscr[3], x.inoscr[4]]);
                return;
            }
            // 270: unexpected alternate return from OPEN
            270 => {
                fatal(x, calls, 270);
                return;
            }
            // 280: OSCAR file positioned incorrectly
            280 => {
                fatal(x, calls, 280);
                return;
            }
            // 290: OSCAR record too large for /OSCENT/
            290 => {
                fatal(x, calls, 290);
                return;
            }
            // 940: link specifications incorrect for this module
            940 => {
                x.emit("");
                x.emit(&format!(" {}{:9}", wordb_str(&wordb), modx));
                fatal(x, calls, 940);
                return;
            }
            // 1000: execute the module
            1000 => {
                let _ldiag = calls.sswtch(x, 2);
                let (lab, m) = dispatch_label(modx);
                modx = m;
                if lab == 940 {
                    label = 940;
                } else {
                    calls.dispatch(x, lab);
                    label = 10;
                }
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XCHK: i32 = a4(b"XCHK");
    const XSAV: i32 = a4(b"XSAV");
    const XEQU: i32 = a4(b"XEQU");
    const XPUR: i32 = a4(b"XPUR");
    const EXIT: i32 = a4(b"EXIT");
    const BLANK4: i32 = a4(b"    ");
    /// `W(2) = 538976288` — four blanks, the driver's padding word.
    const PAD: i32 = 538976288;

    /// The driver's `/DRVR/` state plus its output stream.
    struct Drv {
        nrecs: i32,
        rpos: i32,
        rec: [[i32; 200]; 24],
        rret: [i32; 24],
        openalt: i32,
        gnmx: i32,
        gnm: [i32; 24],
        korv: i32,
        tmv: i32,
        ssv: [i32; 4],
        pp: i32,
        ncall: i32,
    }

    impl Drv {
        fn new() -> Self {
            Drv {
                nrecs: 0,
                rpos: 0,
                rec: [[0; 200]; 24],
                rret: [2; 24],
                openalt: 0,
                gnmx: 0,
                gnm: [0; 24],
                korv: 2000,
                tmv: 100,
                ssv: [0; 4],
                pp: 0,
                ncall: 0,
            }
        }

        /// `MKENT` — lay out one OSCAR entry in column `k` (1-based).
        fn mkent(
            &mut self,
            k: usize,
            modno: i32,
            mpler: i32,
            modx: i32,
            n1: i32,
            n2: i32,
            iseq: i32,
            nin: i32,
            nout: i32,
            nscr: i32,
            npar: i32,
        ) {
            let c = k - 1;
            self.rec[c] = [0; 200];
            self.rec[c][0] = 0;
            self.rec[c][1] = modno;
            self.rec[c][2] = mpler + modx * 65536;
            self.rec[c][3] = n1;
            self.rec[c][4] = n2;
            self.rec[c][5] = iseq;
            let mut p = 7usize;
            self.rec[c][p - 1] = nin;
            p = p + 1 + 3 * nin as usize;
            self.rec[c][p - 1] = nout;
            p = p + 1 + 3 * nout as usize;
            self.rec[c][p - 1] = nscr;
            p += 1;
            self.rec[c][p - 1] = npar;
            self.pp = (p + 1) as i32;
        }

        /// `SETFIL` — store one 3-word file name at offset `p` (1-based).
        fn setfil(&mut self, k: usize, p: usize, n1: i32, n2: i32) {
            let c = k - 1;
            self.rec[c][p - 1] = n1;
            self.rec[c][p] = n2;
            self.rec[c][p + 1] = 0;
        }

        /// `SETPAR` — store one constant parameter (length, then values).
        fn setpar(&mut self, k: usize, p: usize, l: i32, v1: i32, v2: i32, v3: i32) {
            let c = k - 1;
            self.rec[c][p - 1] = l;
            if l >= 1 {
                self.rec[c][p] = v1;
            }
            if l >= 2 {
                self.rec[c][p + 1] = v2;
            }
            if l >= 3 {
                self.rec[c][p + 2] = v3;
            }
        }
    }

    /// `A8` of a two-word name.
    fn a8(w1: i32, w2: i32) -> String {
        format!("{}{}", a4_str(w1), a4_str(w2))
    }

    /// `A16` of four `A4` words.
    fn a16(w: &[i32; 4]) -> String {
        w.iter().map(|&v| a4_str(v)).collect()
    }

    /// The `I<width>` edit descriptor, including the `*` overflow the baseline
    /// writes when the value needs more than `width` characters.
    fn i_field(v: i32, width: usize) -> String {
        let s = format!("{}", v);
        if s.len() <= width {
            format!("{:>width$}", s, width = width)
        } else {
            "*".repeat(width)
        }
    }

    impl Xsem00Calls for Drv {
        fn btstrp(&mut self, x: &mut Xsem00) {
            // The pinned baseline's btstrp leaves /SEM/ word 1 (MASK) at 0.
            x.mask2 = -256;
            x.mask3 = 2147483647;
            x.mach = 7;
            x.nbpc = 8;
            x.nbpw = 32;
            x.ncpw = 4;
            x.sysbuf = 1028;
        }

        fn tdate(&mut self, _x: &mut Xsem00) -> i32 {
            0
        }

        fn conmsg(&mut self, x: &mut Xsem00, words: &[i32; 4], nwords: i32, idummy: i32) {
            x.emit(&format!(
                "CONMSG nw={:2} id={:7} w=[{}]",
                nwords,
                idummy,
                a16(words)
            ));
        }

        fn semint(&mut self, x: &mut Xsem00, debug1: i32) {
            x.emit(&format!("SEMINT {:3}", debug1));
        }

        fn korsz(&mut self, x: &mut Xsem00) -> i32 {
            x.emit(&format!("KORSZ {:6}", self.korv));
            self.korv
        }

        fn msgwrt(&mut self, x: &mut Xsem00) {
            x.emit("MSGWRT");
        }

        fn open(&mut self, x: &mut Xsem00, namfil: i32, op: i32) -> bool {
            x.emit(&format!(
                "OPEN name=[{}] op={:3} alt={:2}",
                a8(namfil, PAD),
                op,
                self.openalt
            ));
            self.openalt != 0
        }

        fn read(&mut self, x: &mut Xsem00, file: i32, n: i32, ieor: i32) -> i32 {
            self.rpos += 1;
            if self.rpos > self.nrecs {
                x.emit(&format!(
                    "READ file={} n={:4} ieor={:2} ret={:2}",
                    i_field(file, 6),
                    n,
                    ieor,
                    1
                ));
                return 1;
            }
            let iret = self.rret[(self.rpos - 1) as usize];
            if iret == 0 {
                x.emit(&format!(
                    "READ file={} n={:4} ieor={:2} ret={:2}",
                    i_field(file, 6),
                    n,
                    ieor,
                    0
                ));
                return 0;
            }
            let col = (self.rpos - 1) as usize;
            for i in 0..n as usize {
                x.inoscr[i] = self.rec[col][i];
            }
            x.emit(&format!(
                "READ file={} n={:4} ieor={:2} ret={:2}",
                i_field(file, 6),
                n,
                ieor,
                2
            ));
            2
        }

        fn close(&mut self, x: &mut Xsem00, file: i32, iop: i32) {
            x.emit(&format!("CLOSE name=[{}] op={:3}", a8(file, PAD), iop));
        }

        fn gnfist(&mut self, x: &mut Xsem00, filenm: [i32; 2], fistnm: i32, modno: &mut i32) {
            self.ncall += 1;
            if self.ncall <= self.gnmx {
                let g = self.gnm[(self.ncall - 1) as usize];
                if g == 1 {
                    *modno = -*modno;
                }
                if g == 2 {
                    *modno = 0;
                }
            }
            x.emit(&format!(
                "GNFIST name=[{}] fistnm={:4} modno={:6}",
                a8(filenm[0], filenm[1]),
                fistnm,
                *modno
            ));
        }

        fn tmtogo(&mut self, x: &mut Xsem00) -> i32 {
            x.emit(&format!("TMTOGO {:6}", self.tmv));
            self.tmv
        }

        fn sswtch(&mut self, x: &mut Xsem00, nbit: i32) -> i32 {
            let l = if (1..=4).contains(&nbit) {
                self.ssv[(nbit - 1) as usize]
            } else {
                0
            };
            x.emit(&format!("SSWTCH bit={:3} val={:2}", nbit, l));
            l
        }

        fn mesage(&mut self, x: &mut Xsem00, no: i32, parm: i32, name: [i32; 2]) -> bool {
            x.emit(&format!(
                "MESAGE no={:5} parm={:6} name=[{}]",
                no,
                parm,
                a8(name[0], name[1])
            ));
            if no >= 0 {
                return false;
            }
            x.emit(&format!(
                "FINAL fist1={:4} fist2={:4} nmsg={:3} plotf={:4} isperlnk={:2} linkno={:4}",
                x.fist[0], x.fist[1], x.nmsg, x.plotf, x.isperlnk, x.linkno
            ));
            let mut s = String::from("FINAL param=");
            for i in 0..8 {
                s.push_str(&format!("{:6}", x.param[i]));
            }
            x.emit(&s);
            let mut s = String::from("FINAL inoscr=");
            for i in 0..8 {
                s.push_str(&format!("{:12}", x.inoscr[i]));
            }
            x.emit(&s);
            x.emit(&format!("FINAL rpos={:3} nrecs={:3}", self.rpos, self.nrecs));
            true
        }

        fn dispatch(&mut self, x: &mut Xsem00, label: i32) {
            // gfortran right-justifies a character expression shorter than the
            // `A8` field width, so the four-character module names land on the
            // right of the field.
            x.emit(&format!("DISP {:>8}", dispatch_name(label)));
        }
    }

    /// The module name the driver's `XSEMST` entry point prints for `label`.
    fn dispatch_name(label: i32) -> &'static str {
        match label {
        2003 => "XCHK",
        2005 => "XCEI",
        2006 => "XCEI",
        2007 => "XCEI",
        2008 => "XSAVE",
        2009 => "XPURGE",
        2010 => "XEQUIV",
        2011 => "XCEI",
        2012 => "XCEI",
        2013 => "XCEI",
        2014 => "DADD",
        2015 => "DADD5",
        2016 => "AMG",
        2017 => "AMP",
        2018 => "APD",
        2019 => "BMG",
        2020 => "CASE",
        2021 => "CYCT1",
        2022 => "CYCT2",
        2023 => "CEAD",
        2024 => "CURV",
        2026 => "DDR",
        2027 => "DDR1",
        2028 => "DDR2",
        2029 => "DDRMM",
        2030 => "DDCOMP",
        2031 => "DIAGON",
        2032 => "DPD",
        2033 => "DSCHK",
        2034 => "DSMG1",
        2035 => "DSMG2",
        2037 => "DUMOD1",
        2038 => "DUMOD2",
        2039 => "DUMOD3",
        2040 => "DUMOD4",
        2042 => "EMA1",
        2044 => "FA1",
        2045 => "FA2",
        2046 => "DFBS",
        2047 => "FRLG",
        2048 => "FRRD",
        2050 => "GI",
        2051 => "GKAD",
        2052 => "GKAM",
        2053 => "GP1",
        2054 => "GP2",
        2055 => "GP3",
        2056 => "GP4",
        2057 => "GPCYC",
        2058 => "GPFDR",
        2059 => "DUMOD5",
        2060 => "GPWG",
        2062 => "INPUT",
        2063 => "INPTT1",
        2064 => "INPTT2",
        2065 => "INPTT3",
        2066 => "INPTT4",
        2067 => "MATGEN",
        2068 => "MATGPR",
        2069 => "MATPRN",
        2070 => "PRTINT",
        2071 => "MCE1",
        2072 => "MCE2",
        2073 => "MERGE1",
        2075 => "MODA",
        2076 => "MODACC",
        2077 => "MODB",
        2078 => "MODC",
        2079 => "DMPYAD",
        2080 => "MTRXIN",
        2081 => "OFP",
        2082 => "OPTPR1",
        2083 => "OPTPR2",
        2085 => "OUTPT",
        2086 => "OUTPT1",
        2087 => "OUTPT2",
        2088 => "OUTPT3",
        2089 => "OUTPT4",
        2090 => "QPARAM",
        2091 => "PARAML",
        2092 => "QPARMR",
        2093 => "PARTN1",
        2095 => "MRED1",
        2096 => "MRED2",
        2097 => "CMRD2",
        2098 => "PLA1",
        2099 => "PLA2",
        2100 => "PLA3",
        2101 => "PLA4",
        2103 => "DPLOT",
        2104 => "DPLTST",
        2105 => "PLTTRA",
        2106 => "PRTMSG",
        2107 => "PRTPRM",
        2108 => "RANDOM",
        2109 => "RBMG1",
        2110 => "RBMG2",
        2111 => "RBMG3",
        2112 => "RBMG4",
        2114 => "REIG",
        2115 => "RMG",
        2116 => "SCALAR",
        2117 => "SCE1",
        2118 => "SDR1",
        2119 => "SDR2",
        2120 => "SDR3",
        2121 => "SDRHT",
        2122 => "SEEMAT",
        2124 => "SETVAL",
        2125 => "SMA1",
        2126 => "SMA2",
        2127 => "SMA3",
        2128 => "SMP1",
        2129 => "SMP2",
        2130 => "SMPYAD",
        2131 => "SOLVE",
        2133 => "SSG1",
        2134 => "SSG2",
        2135 => "SSG3",
        2136 => "SSG4",
        2137 => "SSGHT",
        2138 => "TA1",
        2139 => "TABPCH",
        2141 => "TABFMT",
        2142 => "TABPT",
        2144 => "TIMTST",
        2145 => "TRD",
        2146 => "TRHT",
        2147 => "TRLG",
        2148 => "DTRANP",
        2149 => "DUMERG",
        2150 => "DUPART",
        2151 => "VDR",
        2152 => "VEC",
        2154 => "XYPLOT",
        2155 => "XYPRPT",
        2156 => "XYTRAN",
        2158 => "COMB1",
        2159 => "COMB2",
        2160 => "EXIO",
        2161 => "RCOVR",
        2162 => "EMFLD",
        2164 => "RCOVR3",
        2165 => "REDUCE",
        2166 => "SGEN",
        2167 => "SOFI",
        2168 => "SOFO",
        2169 => "SOFUT",
        2170 => "SUBPH1",
        2171 => "PLTMRG",
        2173 => "COPY",
        2174 => "SWITCH",
        2175 => "MPY3",
        2176 => "DDCMPS",
        2177 => "LODAPP",
        2178 => "GPSTGN",
        2179 => "EQMCK",
        2180 => "ADR",
        2181 => "FRRD2",
        2182 => "GUST",
        2183 => "IFT",
        2184 => "LAMX",
        2185 => "EMA",
        2186 => "ANISOP",
        2188 => "GENCOS",
        2189 => "DDAMAT",
        2190 => "DDAMPG",
        2191 => "NRLSUM",
        2192 => "GENPAR",
        2193 => "CASEGE",
        2194 => "DESVEL",
        2195 => "PROLAT",
        2196 => "MAGBDY",
        2197 => "COMUGV",
        2198 => "FLBMG",
        2199 => "GFSMA",
        2200 => "TRAIL",
        2201 => "SCAN",
        2203 => "PTHBDY",
        2204 => "VARIAN",
        2205 => "FVRST1",
        2206 => "FVRST2",
        2207 => "ALG",
        2208 => "APDB",
        2209 => "PROMPT",
        2210 => "OLPLOT",
        2211 => "INPTT5",
        2212 => "OUTPT5",
        2214 => "QPARMD",
        2215 => "GINOFL",
        2216 => "DBASE",
        2217 => "NORMAL",
            _ => "?",
        }
    }

    /// Run one driver scenario and return everything written to unit 6.
    fn run_scenario(scen: i32) -> String {
        let mut x = Xsem00::new();
        let mut d = Drv::new();

        x.emit(&format!("SCEN {:3}", scen));

        d.btstrp(&mut x);
        x.emit(&format!(
            "BTSTRP mask={:12} mask2={:12} mask3={:12} mach={:4} nbpc={:4} nbpw={:4} ncpw={:4} sysbuf={:6}",
            x.mask, x.mask2, x.mask3, x.mach, x.nbpc, x.nbpw, x.ncpw, x.sysbuf
        ));

        // Reset the executive state, exactly as the driver does.
        x.inoscr = [0; 200];
        x.param = [0; 100];
        x.vps = vec![0; 200];
        d.rret = [2; 24];
        d.gnm = [0; 24];
        d.rec = [[0; 200]; 24];
        d.nrecs = 0;
        d.rpos = 0;
        d.openalt = 0;
        d.gnmx = 0;
        d.korv = 2000;
        d.tmv = 100;
        d.ssv = [0; 4];
        x.fist = [0; 2];
        x.fstrst = 0;
        x.nmsg = 0;
        x.linkno = 0;
        x.isperlnk = 0;

        // /SYSTEM/ B(2) is NOUT, B(20) is PLOTF, B(18) is ITMBGN.
        x.nout = 6;
        x.plotf = 0;
        x.itmbgn = 0;

        // A small /XVPS/ table: entry 11 has length 3, entry 21 length 2.
        x.vps[9] = 3;
        x.vps[10] = 101;
        x.vps[11] = 102;
        x.vps[12] = 103;
        x.vps[19] = 2;
        x.vps[20] = 201;
        x.vps[21] = 202;

        d.rret = [2; 24];

        match scen {
            1 => {
                x.mask = 0;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 2, 1, 1, 3);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.setfil(1, 11, a4(b"EDT "), BLANK4);
                d.setfil(1, 15, a4(b"OUT1"), BLANK4);
                d.setpar(1, 20, 2, 1, 2, 0);
                d.setpar(1, 23, 1, 7, 0, 0);
                d.rec[0][24] = 11 | (1 << 31);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            2 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 2, 1, 1, 3);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.setfil(1, 11, a4(b"EDT "), BLANK4);
                d.setfil(1, 15, a4(b"OUT1"), BLANK4);
                d.setpar(1, 20, 2, 1, 2, 0);
                d.setpar(1, 23, 1, 7, 0, 0);
                d.rec[0][24] = 11 | (1 << 31);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            3 => {
                x.mask = 32767;
                d.mkent(1, 7, 2, 3, XCHK, BLANK4, -5, 1, 0, 0, 0);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.rec[0][10] = 2;
                d.rec[0][11] = 1;
                d.rec[0][12] = 1;
                d.rec[0][13] = 9;
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            4 => {
                x.mask = 32767;
                d.mkent(1, 7, 3, 3, XCHK, BLANK4, -5, 1, 1, 1, 1);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.setfil(1, 12, a4(b"OUT1"), BLANK4);
                d.setpar(1, 17, 1, 5, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            5 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, 0, 1, 0, 0, 0);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            6 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, 7, 1, 0, 0, 0);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            7 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 2, 0, 0, 0);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.setfil(1, 11, a4(b"EDT "), BLANK4);
                d.gnmx = 2;
                d.gnm[1] = 1;
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            8 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 1, 0, 0, 0);
                d.setfil(1, 8, a4(b"GRID"), BLANK4);
                d.gnmx = 1;
                d.gnm[0] = 2;
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            9 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 1, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 1;
            }
            10 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 300, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 1;
            }
            11 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 217, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            12 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XSAV, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            13 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            14 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XEQU, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            15 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XPUR, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            16 => {
                x.mask = 32767;
                d.tmv = 0;
                d.mkent(1, 7, 1, 3, EXIT, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            17 => {
                x.mask = 32767;
                d.tmv = 0;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            18 => {
                x.mask = 32767;
                d.openalt = 1;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            19 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.rret[0] = 0;
                d.nrecs = 1;
            }
            20 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 12, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            21 => {
                x.mask = 32767;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            22 => {
                x.mask = 32767;
                x.plotf = -3;
                d.mkent(1, 7, 1, 3, XCHK, BLANK4, -5, 0, 0, 0, 0);
                d.nrecs = 2;
                d.rret[1] = 1;
            }
            _ => panic!("unknown scenario {}", scen),
        }

        xsem00(&mut x, &mut d);
        x.out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/xsem00.txt");
        let mut got = String::new();
        for scen in 1..=22 {
            got.push_str(&run_scenario(scen));
        }
        assert_eq!(got, golden);
    }
}
