# Uniform PCM quantizer

```sh
python3 examples/quantizer.py
rustc --edition=2021 -D warnings examples/quantizer.rs -o /tmp/sklar-quantizer
/tmp/sklar-quantizer
```

Take a finite uniformly spaced codebook and clip each input to the interval between the first and last level. Then choose the closest level, resolving exact ties toward the lower index. The signed overload component is input minus clipped input; the signed granular component is clipped input minus the reconstruction. Their sum is the signed reconstruction error. The endpoint is in range.

With codebook [0, 2, 4], input 1 reconstructs to 0 with granular error 1; input 4 has zero error; input 5 reconstructs to 4 with overload error 1. Both versions check 34,000 cases against exhaustive codebook scanning and three invalid configurations. This finite model does not assume a white or uniform quantization-noise distribution.
