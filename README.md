# Digital Communications: Fundamentals and Applications

An independent study companion to Bernard Sklar. Start with the [chapter index](CHAPTERS.md) or try the [runnable examples](examples.md).

## Edition scope

This guide follows the Prentice Hall PTR second edition (2001, ISBN 9780130847881). The 1988 first edition's detailed section order could not be verified, so this is a clearly labeled second-edition alternative, not a reconstruction of the first. This guide is distinct from Proakis and Salehi's *Digital Communications*. See the [edition evidence](REFERENCES.md).

## How to study

Trace a sample through formatting, signaling, the channel, symbol decisions and decoding. Record where information is lost deliberately, as in quantization, and where loss can be reduced, as in noise or fading. Before comparing two receivers, keep the bit rate, energy convention, channel and error metric fixed.

The security chapter follows the print numbering as a study map. It covers defensive design and safe use of established libraries; it omits attack methods and legacy algorithm implementation instructions.

## Quantizer lab

A finite uniform quantizer maps an input to the nearest reconstruction level. Nearest-neighbor error inside the supported interval is different from the excess beyond an endpoint. This lab reports the two errors separately and checks the optimized rule against a scan over every codeword.

![Granular and overload error](diagrams/quantizer.svg)

[Run the lab and inspect the boundary cases](examples/README.md).

## Local reader

Run `python3 -m http.server 8000` from the repository root, then open `http://localhost:8000`. The local reader fetches Markdown over HTTP, using external scripts to render notes and highlight examples. The Markdown files can also be read directly.

Independent notes, diagrams and examples. See [LICENSE](LICENSE).
