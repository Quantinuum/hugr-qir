# Arrays

Fixed-size arrays are supported in both `@guppy` and `@guppy.comptime` code.
This includes arrays created from Python lists.

H2 requires the exact qubit used by every quantum operation to be known
when the program is compiled. `hugr-qir` makes a best effort to simplify array
indices and fully expand loops. Compilation fails if a qubit index cannot be
made static or if a loop cannot be fully expanded.

This means runtime indexing sometimes works, but is not guaranteed to work just
because the array has a fixed size.

## Supported: runtime arrays and array parameters

Source file: `guppy_examples/guppy-features/supported/runtime-array.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/runtime-array.py
:language: python
```

This example creates qubit arrays in an ordinary `@guppy` function, passes them
to other Guppy functions, and accesses them in fixed-size loops.

## Supported: fixed-size iteration

Source file: `guppy_examples/guppy-features/supported/array-static-full-iteration.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/array-static-full-iteration.py
:language: python
```

Iterating over an entire fixed-size array can be fully expanded during
compilation.

## Supported: finite runtime selection

Source file: `guppy_examples/guppy-features/supported/array-branch-selected-borrow.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/array-branch-selected-borrow.py
:language: python
```

The index in this example depends on a measurement, but can only be zero or
one. It can therefore be compiled into two branches, each using a known qubit.

## Supported: bounded data-dependent exit

Source file: `guppy_examples/guppy-features/supported/array-data-dependent-early-exit.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/array-data-dependent-early-exit.py
:language: python
```

Although a measurement determines when this loop exits, its maximum number of
iterations is fixed. The loop can be fully expanded into conditional steps.

## Supported: implicit discard

Source file: `guppy_examples/guppy-features/supported/array-implicit-discard.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/array-implicit-discard.py
:language: python
```

Arrays of copyable, droppable values can be discarded after use.

## Supported: compile-time arrays

Source file: `guppy_examples/guppy-features/supported/comptime-array.py`

```{literalinclude} ../../../guppy_examples/guppy-features/supported/comptime-array.py
:language: python
```

`@guppy.comptime` is useful when all array indices and loop bounds can be
decided during compilation. Copying and starred unpacking at compile time are
demonstrated separately:

```{literalinclude} ../../../guppy_examples/guppy-features/supported/comptime-array-copy-unpack.py
:language: python
```

## Supported: measurement and discard helpers

`measure_array` and `discard_array` follow the same array rules.

```{literalinclude} ../../../guppy_examples/guppy-features/supported/measure-array.py
:language: python
```

```{literalinclude} ../../../guppy_examples/guppy-features/supported/discard-array.py
:language: python
```

## Unsupported: unresolved runtime index

Source file: `guppy_examples/guppy-features/unsupported/array-runtime-index.py`

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/array-runtime-index.py
:language: python
:linenos:
```

Here an RNG selects the qubit. The compiler cannot determine a fixed qubit for
the `x` operation, so compilation fails.

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/array-runtime-index.error
:language: text
:caption: Expected diagnostic with Guppy debug information
```

## Array-backed collections

Fixed sequences of `Stack` and `Queue` operations are supported when the
compiler can completely remove the collection's internal storage and control
flow.

```{literalinclude} ../../../guppy_examples/guppy-features/supported/collections-stack.py
:language: python
```

```{literalinclude} ../../../guppy_examples/guppy-features/supported/collections-queue.py
:language: python
```

## Unsupported: runtime-dependent collection state

Collection state that depends on runtime values may leave internal storage or
dynamic addressing in the generated program. These examples cannot be reduced
to the static operations required by H2 QIR.

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/collections-stack-runtime-state.py
:language: python
```

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/collections-queue-runtime-state.py
:language: python
:linenos:
```

```{literalinclude} ../../../python/tests/snapshots/unsupported/debug/collections-queue-runtime-state.error
:language: text
:caption: The queue diagnostic identifies the user call and the standard library origin
```

(priority-queues)=
## Priority queues

Some fixed `PriorityQueue` push/pop sequences compile with Guppylang 1.3.0 when
the compiler can fully unroll the heap loops and eliminate potential panics.
This example uses three entries with fixed priorities and pops each in turn.

```{literalinclude} ../../../guppy_examples/guppy-features/unsupported/collections-priority-queue.py
:language: python
```
