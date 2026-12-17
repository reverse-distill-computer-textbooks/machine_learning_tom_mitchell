# Lab: choosing a binary decision stump

Two candidate probes tag the same six simulated chip lots. Which probe better separates lots that fail a follow-up check? For each leaf with positive fraction *p*, measure Gini impurity as 2p(1−p). Weight by the fraction of training rows reaching each leaf. Empty leaves contribute zero. The lower score wins; tied scores use the probe name. Gini is an alternative impurity criterion to the book's entropy-based ID3, not a reproduction of ID3.

Probe A puts the two negative lots together with one positive lot; the other leaf is pure. Probe B leaves a 2:1 class ratio on each side. Try injecting a probe that perfectly encodes the label because it was measured after the follow-up check. The training score will love it even though that probe is unavailable at prediction time. Use measurements available at the prediction cutoff and reserve later lots for evaluation.

```sh
python3 labs/stump.py
python3 labs/stump.py --test
rustc --edition=2021 -D warnings labs/stump.rs -o /tmp/mitchell-stump
/tmp/mitchell-stump
/tmp/mitchell-stump --test
```

Expected ranking: probe_a 0.222222, then probe_b 0.444444. Each self-test exhaustively compares label/feature vectors through six rows against the independent procedure of literally drawing ordered pairs with replacement within each leaf (5,460 comparisons).
