// Rank binary splits by weighted Gini impurity; lower is better.
fn score(labels: &[bool], feature: &[bool]) -> f64 {
    assert!(!labels.is_empty() && labels.len() == feature.len());
    let mut sizes = [0; 2];
    let mut ones = [0; 2];
    for (&y, &x) in labels.iter().zip(feature) {
        sizes[x as usize] += 1;
        ones[x as usize] += y as usize;
    }
    (0..2).filter(|&i| sizes[i] > 0)
        .map(|i| 2.0 * ones[i] as f64 * (sizes[i] - ones[i]) as f64 / sizes[i] as f64)
        .sum::<f64>() / labels.len() as f64
}

fn oracle(labels: &[bool], feature: &[bool]) -> f64 {
    let mut total = 0.0;
    for b in feature {
        let ys: Vec<_> = labels.iter().zip(feature)
            .filter_map(|(y, x)| if x == b { Some(y) } else { None }).collect();
        let mut disagreements = 0;
        for a in &ys {
            for c in &ys {
                disagreements += (a != c) as usize;
            }
        }
        total += disagreements as f64 / (ys.len() * ys.len()) as f64;
    }
    total / labels.len() as f64
}

fn bits(mask: usize, n: usize) -> Vec<bool> {
    (0..n).map(|i| mask & (1 << i) != 0).collect()
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--test") {
        let mut count = 0;
        for n in 1..=6 {
            for a in 0..(1 << n) {
                for b in 0..(1 << n) {
                    let (labels, feature) = (bits(a, n), bits(b, n));
                    assert!((score(&labels, &feature) - oracle(&labels, &feature)).abs() < 1e-12);
                    count += 1;
                }
            }
        }
        println!("passed {count} comparisons");
        return;
    }
    let labels = [false, false, true, true, true, true];
    let mut candidates = [
        ("probe_a", [false, false, false, true, true, true]),
        ("probe_b", [false, true, false, true, false, true]),
    ].map(|(name, x)| (name, score(&labels, &x)));
    candidates.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(b.0)));
    for (name, value) in candidates {
        println!("{name} {value:.6}");
    }
}
