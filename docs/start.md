# Start here

An independent companion to Tom M. Mitchell’s [*Machine Learning*](https://www.cs.cmu.edu/~tom/files/MachineLearningTomMitchell.pdf), McGraw-Hill, 1997 (ISBN 0-07-042807-7). The section numbers follow the print contents in the author-hosted scan, not the January 1997 draft.

## From chip-lot data to a decision

Suppose two binary probes are available before packaging and the outcome is determined later by a reliability test. Train only on features you can actually know at decision time. Split whole lots across training and evaluation so that related units do not inflate the score. If inspection is expensive, report error by failure type, not just the fraction correct.

![Learning workflow from available probes through fitting and held-out evaluation](../assets/learning-loop.svg)

## Stump lab

Run a binary Gini split on a fabricated chip-lot dataset. The lab uses Gini, not the entropy criterion used by ID3. The **post-cutoff measurement** illustrates why an apparently perfect split may be worthless at deployment.

- [Python implementation](../labs/stump.py)
- [Rust implementation](../labs/stump.rs)
- [Lab instructions](../labs/README.md)
