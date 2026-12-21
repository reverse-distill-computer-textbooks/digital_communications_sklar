# Appendix B. Decisions under uncertainty

## B.1. Turn a prior into a posterior

Prior probabilities and observation likelihoods both matter and refer to different distributions.

### B.1.1. Countable observations

Normalize each candidate's likelihood times its prior by summing over candidates.

### B.1.2. Discrete hypotheses, continuous observations

Use density at the observed value, not probability of one exact real sample.

## B.2. A decision problem has costs

When misses and false alarms have different costs, the best decision need not choose the largest posterior.

### B.2.1. Inputs to a policy

Name the hypotheses, observations, prior, allowed actions and cost matrix before calculating a threshold.

### B.2.2. Ratio and posterior rules

With equal wrong-decision costs, pick the largest posterior. A rare positive hypothesis needs stronger likelihood evidence.

### B.2.3. Likelihood-only scoring

Under equal priors and equal costs, maximum likelihood and maximum posterior select the same hypothesis.

## B.3. Binary receiver exercise

For equal-variance Gaussian noise with equal priors, means −1 and +1 give a threshold at zero.

### B.3.1. Compare Gaussian hypotheses

Subtract the squared distances to the two means. This avoids evaluating exponentials in the equal-variance case.

### B.3.2. Average conditional errors

Weight each conditional tail probability by its class prior; report individual tails when costs differ.
