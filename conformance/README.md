# Conformance

The same component, written in every language Weft reads. All three have to produce the same
intermediate representation, which is what makes the readers interchangeable rather than merely
similar.

Spans differ, because the three files are different lengths, and so does the language and the
source path. Everything else has to match exactly.

Adding a component here is the cheapest way to widen the guarantee: write it three times, and the
suite holds every reader to it.
