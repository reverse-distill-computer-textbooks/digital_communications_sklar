# Appendix A. Fourier reasoning for signals

## A.1. Signals through linear systems

The output of an LTI system is the convolution of the input with its impulse response.

## A.2. Choose the right Fourier representation

Periodic waveforms use discrete harmonics; isolated finite-energy pulses normally use a continuous transform.

### A.2.1. A harmonic expansion

Check the DC coefficient against the period average and reconstruct a few harmonics before interpreting edge error.

### A.2.2. Pulse train harmonics

Changing repetition period moves harmonic spacing; changing pulse width moves zeros of the envelope.

### A.2.3. Continuous spectral representation

Specify transform normalization and use an impulse or Gaussian benchmark to expose missing constants.

## A.3. Use transform identities consistently

State whether frequency is cycles per second or radians per second before writing phase.

### A.3.1. Delay shows up as phase

A delay τ changes phase by −2πfτ but leaves magnitude untouched.

### A.3.2. Modulation moves the spectrum

Complex modulation shifts the whole spectrum; multiplication by a real cosine produces two shifted copies.

## A.4. Special cases for sanity checks

Idealized impulses are distributions, not high finite-amplitude physical samples.

### A.4.1. Impulse normalization

A unit impulse has unit integrated mass; check discrete implementations for a stray sample-period factor.

### A.4.2. Spectral lines

A finite observation window broadens a sinusoid's lines into the spectrum of the window.

## A.5. Reason from convolution

Use bounded test sequences to spot index and centering errors.

### A.5.1. Overlap picture

Flip one curve, slide it and integrate the pointwise product. For two identical positive unit-width rectangles the overlap gives a triangle.

### A.5.2. Time convolution and spectral products

Cascade transfer functions by multiplying them while accounting for the chosen normalization.

### A.5.3. Time products and spectral convolution

Windowing mixes frequencies; a short window obscures closely spaced components.

### A.5.4. Impulse as a shifting operator

Convolving with a delayed impulse leaves the signal shape intact and shifts its time origin.

### A.5.5. Filter after mixing

After real multiplication, low-pass filtering can retain the desired difference band; verify the sum band is outside the passband.

## A.6. Use transform tables carefully

Check units, signs and scaling against a known pair before applying a table formula.
