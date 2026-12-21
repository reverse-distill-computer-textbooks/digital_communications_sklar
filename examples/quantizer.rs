//! Uniform PCM quantization on integer ticks; ties favor lower codes.
type Output = (i32, i32, i32, i32);

fn quantize(x: i32, lo: i32, step: i32, levels: i32) -> Option<Output> {
    if !((-1000..=1000).contains(&x) && (-1000..=1000).contains(&lo)
        && (1..=64).contains(&step) && (2..=64).contains(&levels)) {
        return None;
    }
    let clip = x.clamp(lo, lo + step * (levels - 1));
    let offset = clip - lo;
    let code = offset / step + i32::from(2 * (offset % step) > step);
    let y = lo + code * step;
    Some((code, y, clip - y, x - clip))
}

fn oracle(x: i32, lo: i32, step: i32, levels: i32) -> Output {
    let (code, y) = (0..levels)
        .map(|i| (i, lo + step * i))
        .min_by_key(|&(i, y)| ((x - y).abs(), i))
        .expect("nonempty codebook");
    let overload = if x < lo || x > lo + step * (levels - 1) { x - y } else { 0 };
    (code, y, x - y - overload, overload)
}

fn main() {
    let mut count = 0;
    for lo in -8..=8 {
        for step in 1..=8 {
            for levels in 2..=9 {
                let hi = lo + step * (levels - 1);
                for x in lo - 5..=hi + 5 {
                    let got = quantize(x, lo, step, levels).unwrap();
                    assert_eq!(got, oracle(x, lo, step, levels));
                    let (_, y, granular, overload) = got;
                    assert_eq!(granular + overload, x - y);
                    assert!(granular == 0 || overload == 0);
                    count += 1;
                }
            }
        }
    }
    for (x, lo, step, levels) in [(0, 0, 0, 2), (0, 0, 1, 1), (1001, 0, 1, 2)] {
        assert!(quantize(x, lo, step, levels).is_none());
    }
    println!("cases={count}");
    for x in [1, 4, 5] {
        let (c, y, g, o) = quantize(x, 0, 2, 3).unwrap();
        println!("x={x} code={c} reconstruction={y} granular={g} overload={o}");
    }
}
