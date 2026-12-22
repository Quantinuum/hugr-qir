(quantinuum-hardware-examples)=
# Randomness and Shot-Dependent Computation

These examples use hardware and pseudorandom number generators, the current shot number, and runtime integer arithmetic. Examples that call Quantinuum's hardware RNG or use its shot number require a Quantinuum hardware target. See the [Support matrix](../language-guide/support-matrix.md) for supported RNG operations.

## 30-qubit mirror circuit

This deterministic mirror circuit combines fixed-size qubit arrays, native
H2 gates, control and dagger modifiers, barriers, hardware RNG,
shot-dependent control, and array measurement. The second half reverses the
first half, so every qubit is measured as zero regardless of the runtime choices.

Source file: `guppy_examples/quantinuum-hardware-only/mirror-30.py`

```{literalinclude} ../../guppy_examples/quantinuum-hardware-only/mirror-30.py
:language: python
```

## Quantum RNG example

Source file: `guppy_examples/quantinuum-hardware-only/rng-quantum-rng-1.py`

```{literalinclude} ../../guppy_examples/quantinuum-hardware-only/rng-quantum-rng-1.py
:language: python
```

## Bounded quantum RNG example

Source file: `guppy_examples/quantinuum-hardware-only/rng-quantum-rng-2.py`

```{literalinclude} ../../guppy_examples/quantinuum-hardware-only/rng-quantum-rng-2.py
:language: python
```

## Shot-dependent example

Source file: `guppy_examples/quantinuum-hardware-only/rng-quantum-jobid-1.py`

```{literalinclude} ../../guppy_examples/quantinuum-hardware-only/rng-quantum-jobid-1.py
:language: python
```

## Shot-dependent integer power

This example raises three to the current shot number and records the result.

Source file: `guppy_examples/quantinuum-hardware-only/runtime-integer-power.py`

```{literalinclude} ../../guppy_examples/quantinuum-hardware-only/runtime-integer-power.py
:language: python
```

## Native PCG RNG example

Source file: `guppy_examples/guppy-features/supported/native-pcg-random.py`

```{literalinclude} ../../guppy_examples/guppy-features/supported/native-pcg-random.py
:language: python
```

## Unsupported: `random_advance`

`RNG.random_advance` is unsupported on H2.

Source file: `guppy_examples/guppy-features/unsupported/rng-random-advance.py`

```{literalinclude} ../../guppy_examples/guppy-features/unsupported/rng-random-advance.py
:language: python
:linenos:
```

```{literalinclude} ../../python/tests/snapshots/unsupported/debug/rng-random-advance.error
:language: text
:caption: Expected diagnostic with Guppy debug information
```
