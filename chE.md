# Appendix E. Continuous and discrete filter models

## E.1. Laplace-domain workflow

Specify region of convergence or causality when using a rational algebraic expression as a system model.

### E.1.1. Build from simple pairs

The causal decaying exponential maps to 1/(s+a) at real part of s greater than −a.

### E.1.2. Track initial conditions

Differentiation transforms to multiplication by s only for the relevant zero-state response; a nonzero initial condition contributes another term.

### E.1.3. Solve then interpret

Check an inverse result at time zero and after transients decay, in addition to simplifying the algebra.

### E.1.4. Input-to-output transfer ratio

A transfer function characterizes zero-state response. Check units and feedthrough.

### E.1.5. One-pole analog low-pass

The time constant RC sets the step's rise and pole position. At t=RC a normalized step reaches 1−e⁻¹.

### E.1.6. Read poles and zeros

Poles describe modal growth or decay; zeros attenuate responses at corresponding complex frequencies.

### E.1.7. Continuous-time stability criterion

A causal rational system has a stable minimal realization when its poles have negative real parts. Hidden modes are not guaranteed by symbolic pole-zero cancellation.

## E.2. Discrete-time transform variable

A one-sample delay contributes z⁻¹. On the unit circle, angle Ω is radians per sample.

### E.2.1. Transform a sequence

For a causal geometric sequence with ratio a, the series converges for 

### E.2.2. Recover the sequence

Use the region of convergence to choose causal versus anti-causal expansion; a rational expression alone is ambiguous.

## E.3. Digital filtering checks

Measure impulse, step and near-Nyquist inputs, then retest with quantized coefficients.

### E.3.1. Transfer function from a recurrence

Translate each delay to z⁻¹ and solve the ratio under zero initial state.

### E.3.2. First-order recursion

For y[n]=a y[n−1]+x[n], the impulse tail decays only if 

### E.3.3. Several feedback modes

Check all poles of a minimal causal realization. Recheck after coefficient quantization.

### E.3.4. Use the unit circle as a frequency contour

Nearby poles increase gain and nearby zeros suppress it at their angles, assuming other factors held fixed.

### E.3.5. FFT measurement of a filter

A DFT samples the spectrum of the finite impulse record. An IIR tail truncated too early biases the measurement.

## E.4. Finite convolution design

Balance transition width, stopband rejection and tap budget. Sample the response more densely than the nominal DFT bins for verification.

### E.4.1. A window-based prototype

Truncate and taper an ideal low-pass impulse response; measure passband droop after normalizing DC gain.

### E.4.2. Discrete derivative approximations

The difference x[n]−x[n−1] approximates a derivative for low normalized frequencies, after scaling by the sample period.

## E.5. Recursive filter design choices

Compare second-order sections with direct high-order coefficients under finite precision.

### E.5.1. A backward derivative approximation

The substitution s≈(1−z⁻¹)/T is useful for simple low-frequency models; check phase error at the design bandwidth.

### E.5.2. Analog to discrete by bilinear mapping

The mapping preserves the stable half-plane but warps frequency. Prewarp critical frequencies when matching specified edges.

### E.5.3. An accumulator with a practical limit

An ideal integrator has a pole at one; constant input grows its state. Define saturation or intentional leak where bounded hardware behavior is needed.
