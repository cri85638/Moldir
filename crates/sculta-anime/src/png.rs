//! PNG files as small as they get without another library: each row takes the filter that suits it, and
//! the codes are made for what is in the picture. Cloth is full of fine threads, which the plain writer
//! of previews would make larger than they are.

/// Bits, lowest first.
struct Bits {
    out: Vec<u8>,
    now: u64,
    many: u32,
}

impl Bits {
    fn put(&mut self, v: u32, n: u32) {
        self.now |= u64::from(v) << self.many;
        self.many += n;
        if self.many >= 32 {
            self.out.extend((self.now as u32).to_le_bytes());
            self.now >>= 32;
            self.many -= 32;
        }
    }

    fn end(&mut self) {
        self.out.extend(&self.now.to_le_bytes()[..self.many.div_ceil(8) as usize]);
        (self.now, self.many) = (0, 0);
    }
}

const LONG: [(u16, u8); 29] = [
    (3, 0), (4, 0), (5, 0), (6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 1), (13, 1), (15, 1), (17, 1), (19, 2), (23, 2), (27, 2), (31, 2), (35, 3), (43, 3), (51, 3), (59, 3), (67, 4), (83, 4), (99, 4), (115, 4), (131, 5), (163, 5), (195, 5), (227, 5), (258, 0),
];
const FAR: [(u16, u8); 30] = [
    (1, 0), (2, 0), (3, 0), (4, 0), (5, 1), (7, 1), (9, 2), (13, 2), (17, 3), (25, 3), (33, 4), (49, 4), (65, 5), (97, 5), (129, 6), (193, 6), (257, 7), (385, 7), (513, 8), (769, 8), (1025, 9), (1537, 9), (2049, 10), (3073, 10), (4097, 11), (6145, 11), (8193, 12), (12289, 12), (16385, 13), (24577, 13),
];

fn class(of: &[(u16, u8)], v: u16) -> usize {
    of.partition_point(|c| c.0 <= v) - 1
}

/// How many bits each sign gets, none more than `most`.
fn lengths(count: &[u32], most: usize) -> Vec<u8> {
    let mut signs: Vec<usize> = (0..count.len()).filter(|i| count[*i] > 0).collect();
    let mut out = vec![0_u8; count.len()];
    if signs.len() < 2 {
        // A code needs two signs, or readers take it for broken.
        let only = signs.first().copied().unwrap_or(0);
        out[only] = 1;
        out[usize::from(only == 0)] = 1;
        return out;
    }
    signs.sort_by_key(|i| (count[*i], *i));
    // The lists of the package-merge way: always the best lengths under a limit.
    let one: Vec<(u64, Vec<u16>)> = signs.iter().map(|i| (u64::from(count[*i]), vec![*i as u16])).collect();
    let mut now = one.clone();
    for _ in 1..most {
        let pairs: Vec<(u64, Vec<u16>)> = now.chunks_exact(2).map(|p| (p[0].0 + p[1].0, [&p[0].1[..], &p[1].1[..]].concat())).collect();
        let mut next = Vec::with_capacity(one.len() + pairs.len());
        let (mut a, mut b) = (one.iter().peekable(), pairs.into_iter().peekable());
        while a.peek().is_some() || b.peek().is_some() {
            let first = match (a.peek(), b.peek()) { (Some(x), Some(y)) => x.0 <= y.0, (Some(_), None) => true, _ => false };
            if first { next.extend(a.next().cloned()) } else { next.extend(b.next()) }
        }
        now = next;
    }
    for (_, l) in now.iter().take(2 * signs.len() - 2) {
        l.iter().for_each(|i| out[usize::from(*i)] += 1);
    }
    out
}

/// The codes that belong to these lengths, turned round as they are written.
fn codes(len: &[u8]) -> Vec<u32> {
    let mut many = [0_u32; 16];
    len.iter().filter(|l| **l > 0).for_each(|l| many[usize::from(*l)] += 1);
    let mut next = [0_u32; 16];
    for l in 1..16 {
        next[l] = (next[l - 1] + many[l - 1]) << 1;
    }
    len.iter().map(|l| { if *l == 0 { return 0; } let c = next[usize::from(*l)]; next[usize::from(*l)] += 1; c.reverse_bits() >> (32 - u32::from(*l)) }).collect()
}

/// A stretch of signs: plain bytes, or how much of what went before comes again.
fn block(b: &mut Bits, signs: &[(u16, u16)], last: bool) {
    let (mut lit, mut far) = ([0_u32; 286], [0_u32; 30]);
    lit[256] = 1;
    for (v, d) in signs {
        if *d == 0 { lit[usize::from(*v)] += 1 } else { lit[257 + class(&LONG, *v)] += 1; far[class(&FAR, *d)] += 1 }
    }
    let (ll, fl) = (lengths(&lit, 15), lengths(&far, 15));
    let (nl, nf) = (ll.iter().rposition(|l| *l > 0).map_or(257, |i| (i + 1).max(257)), fl.iter().rposition(|l| *l > 0).map_or(1, |i| i + 1));
    // The lengths themselves are packed: runs of nothing, and of the same.
    let all: Vec<u8> = ll[..nl].iter().chain(&fl[..nf]).copied().collect();
    let mut runs: Vec<(u8, u8, u8)> = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let mut n = all[i..].iter().take_while(|l| **l == all[i]).count();
        let l = all[i];
        i += n;
        if l > 0 { runs.push((l, 0, 0)); n -= 1 }
        while n > 0 {
            match (l, n) {
                (0, 11..) => { let k = n.min(138); runs.push((18, (k - 11) as u8, 7)); n -= k }
                (0, 3..) => { let k = n.min(10); runs.push((17, (k - 3) as u8, 3)); n -= k }
                (1.., 3..) => { let k = n.min(6); runs.push((16, (k - 3) as u8, 2)); n -= k }
                _ => { runs.push((l, 0, 0)); n -= 1 }
            }
        }
    }
    let mut count = [0_u32; 19];
    runs.iter().for_each(|r| count[usize::from(r.0)] += 1);
    let cl = lengths(&count, 7);
    const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
    let nc = ORDER.iter().rposition(|i| cl[*i] > 0).map_or(4, |i| (i + 1).max(4));
    b.put(u32::from(last), 1);
    b.put(2, 2);
    b.put(nl as u32 - 257, 5);
    b.put(nf as u32 - 1, 5);
    b.put(nc as u32 - 4, 4);
    ORDER[..nc].iter().for_each(|i| b.put(u32::from(cl[*i]), 3));
    let cc = codes(&cl);
    for (l, more, bits) in runs {
        b.put(cc[usize::from(l)], u32::from(cl[usize::from(l)]));
        b.put(u32::from(more), u32::from(bits));
    }
    let (lc, fc) = (codes(&ll), codes(&fl));
    for (v, d) in signs.iter().chain([&(256, 0)]) {
        if *d == 0 {
            b.put(lc[usize::from(*v)], u32::from(ll[usize::from(*v)]));
            continue;
        }
        let k = class(&LONG, *v);
        b.put(lc[257 + k], u32::from(ll[257 + k]));
        b.put(u32::from(*v - LONG[k].0), u32::from(LONG[k].1));
        let k = class(&FAR, *d);
        b.put(fc[k], u32::from(fl[k]));
        b.put(u32::from(*d - FAR[k].0), u32::from(FAR[k].1));
    }
}

/// How many bytes at `i` and `j` are the same, `most` at the most. Eight at a time.
#[inline]
fn same(data: &[u8], j: usize, i: usize, most: usize) -> usize {
    let (a, b) = (&data[j..j + most], &data[i..i + most]);
    let mut n = 0;
    for (x, y) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        let d = x.iter().zip(y).rev().fold(0_u64, |d, (x, y)| d << 8 | u64::from(x ^ y));
        if d != 0 { return n + d.trailing_zeros() as usize / 8 }
        n += 8;
    }
    n + a[n..].iter().zip(&b[n..]).take_while(|(x, y)| x == y).count()
}

/// Bytes packed as zlib has them.
fn packed(data: &[u8]) -> Vec<u8> {
    const NONE: u32 = u32::MAX;
    let mut b = Bits { out: Vec::with_capacity(data.len() / 3), now: 0, many: 0 };
    b.out.extend([0x78, 0x9c]);
    let mut head = vec![NONE; 1 << 15];
    let mut before = vec![NONE; 1 << 15];
    let three = |i: usize| { let d = &data[i..i + 3]; u32::from(d[0]) | u32::from(d[1]) << 8 | u32::from(d[2]) << 16 };
    let key = |i: usize| (three(i).wrapping_mul(0x9E37_79B1) >> 17) as usize;
    let mut signs: Vec<(u16, u16)> = Vec::with_capacity(1 << 16);
    let mut i = 0;
    while i < data.len() {
        let (mut best, mut way) = (0, 0);
        if i + 3 <= data.len() {
            let own = three(i);
            let mut at = head[(own.wrapping_mul(0x9E37_79B1) >> 17) as usize];
            let most = (data.len() - i).min(258);
            for _ in 0..6 {
                if at == NONE || i - at as usize > 32_768 { break }
                let j = at as usize;
                // Less than three are of no use.
                if (best == 0 || (best < most && data[j + best] == data[i + best])) && three(j) == own {
                    let n = same(data, j, i, most);
                    if n > best { (best, way) = (n, i - j) }
                    if n == most { break }
                }
                let older = before[j & 0x7fff];
                if older == NONE || older >= at { break }
                at = older;
            }
        }
        // A short one from far off costs more than the bytes themselves.
        let n = if best >= 4 || (best == 3 && way < 4096) { signs.push((best as u16, way as u16)); best } else { signs.push((u16::from(data[i]), 0)); 1 };
        for j in i..(i + n).min(data.len().saturating_sub(2)) {
            // In a long stretch of the same not every place need be remembered.
            if n > 32 && j > i + 8 && j + 8 < i + n { continue }
            let k = key(j);
            before[j & 0x7fff] = head[k];
            head[k] = j as u32;
        }
        i += n;
        if signs.len() >= 1 << 16 && i < data.len() {
            block(&mut b, &signs, false);
            signs.clear();
        }
    }
    block(&mut b, &signs, true);
    b.end();
    let (mut s, mut t) = (1_u32, 0_u32);
    for part in data.chunks(5000) {
        for v in part { s += u32::from(*v); t += s }
        s %= 65_521;
        t %= 65_521;
    }
    b.out.extend((t << 16 | s).to_be_bytes());
    b.out
}

/// A picture of `many` bytes to a pixel, 1 for grey, 3 or 4 for colours, top row first.
pub fn encode(w: usize, h: usize, many: usize, px: &[u8]) -> Vec<u8> {
    let long = w * many;
    let mut raw = Vec::with_capacity((long + 1) * h);
    let none = vec![0_u8; long];
    let mut tries: [Vec<u8>; 4] = std::array::from_fn(|_| vec![0; long]);
    for y in 0..h {
        let row = &px[y * long..(y + 1) * long];
        let up = if y > 0 { &px[(y - 1) * long..y * long] } else { &none[..] };
        let [plain, left, above, near] = &mut tries;
        plain.copy_from_slice(row);
        for (o, (v, b)) in above.iter_mut().zip(row.iter().zip(up)) { *o = v.wrapping_sub(*b) }
        // Nothing lies to the left of the first.
        left[..many].copy_from_slice(&row[..many]);
        near[..many].copy_from_slice(&above[..many]);
        for (o, (v, a)) in left[many..].iter_mut().zip(row[many..].iter().zip(row)) { *o = v.wrapping_sub(*a) }
        for (((o, v), a), (b, c)) in near[many..].iter_mut().zip(&row[many..]).zip(row).zip(up[many..].iter().zip(up)) {
            let (p, q) = (i16::from(*b) - i16::from(*c), i16::from(*a) - i16::from(*c));
            let (p, q, r) = (p.abs(), q.abs(), (p + q).abs());
            let best = if q <= r { *b } else { *c };
            *o = v.wrapping_sub(if p <= q && p <= r { *a } else { best });
        }
        let cost = |t: &Vec<u8>| t.iter().map(|v| u32::from((*v as i8).unsigned_abs())).sum::<u32>();
        let k = (1..4).min_by_key(|k| cost(&tries[*k])).unwrap_or(1);
        // Pictures of few colours are best left as they are.
        let k = if tries[0].windows(many + 1).all(|v| v[0] == v[many]) { 1 } else { k };
        raw.push([0, 1, 2, 4][k]);
        raw.extend_from_slice(&tries[k]);
    }
    let mut out = vec![0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];
    let mut head = Vec::with_capacity(13);
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, match many { 1 => 0, 3 => 2, _ => 6 }, 0, 0, 0]);
    for (name, data) in [(b"IHDR", head), (b"IDAT", packed(&raw)), (b"IEND", Vec::new())] {
        out.extend((data.len() as u32).to_be_bytes());
        let from = out.len();
        out.extend(name);
        out.extend(data);
        let sum = check(&out[from..]);
        out.extend(sum.to_be_bytes());
    }
    out
}

fn check(data: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })));
    !data.iter().fold(!0_u32, |c, v| t[((c ^ u32::from(*v)) & 255) as usize] ^ (c >> 8))
}
