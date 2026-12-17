# Appendix: Reading the notation

This is a companion to the book’s notation appendix. Keep inputs, functions, random variables, and estimates distinct: identical letters can denote different things in different chapters.

## Concept and learning symbols

Let X be the input domain, H a set of candidate functions, h a selected candidate, and c the target function. X is not the same object as a finite training sample. Write h(x) for a prediction and compare it with c(x) only when the ground-truth label is available.

## Expected and measured error

The probability of a wrong prediction under a distribution is a population quantity; the observed fraction of test errors is an estimate. For 2 errors in 10 examples, the empirical error is 0.2; no distribution assumption makes that value automatically exact.

## Conditional probability and return

P(A given B) normalizes by P(B), provided it is positive. A conditional probability is not generally symmetric. In sequential prediction, Q(s,a) names a prediction, whereas an observed reward is one contribution to its target. Always declare the discount and the point where the return starts.
