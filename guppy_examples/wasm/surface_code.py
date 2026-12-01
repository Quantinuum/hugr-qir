from pathlib import Path
from typing import no_type_check

from guppylang import guppy
from guppylang.std.builtins import array, nat, output
from guppylang.std.qsystem.helios import measure_and_reset, reset
from guppylang.std.quantum import (
    collect_measurements,
    cx,
    discard_array,
    h,
    measure_array,
    qubit,
    x,
    z,
)
from guppylang_internals.decorator import wasm, wasm_module
from guppylang_internals.std._internal.wasm import WasmPlatform

wasm_file_path = Path(__file__).resolve().with_suffix(".wasm")


@wasm_module(wasm_file_path, wasm_platform=WasmPlatform.H2)
@no_type_check
class Decoder913:
    @wasm
    @no_type_check
    def init(self) -> None: ...

    @wasm
    @no_type_check
    def set_pfu_value(self, syn: int) -> None: ...

    @wasm
    @no_type_check
    def update_pfu(self, syn: int) -> None: ...

    @wasm
    @no_type_check
    def get_pfu(self) -> int: ...

    @wasm
    @no_type_check
    def reset_pfu(self) -> None: ...


n = guppy.nat_var("n")


@guppy
def readout_to_int(readout: array[bool, n]) -> int:
    result = 0
    for i in range(n):
        if readout[i]:
            result = result + (1 << i)
    return result


@guppy
def pfu_to_readout(value: int) -> array[bool, n]:
    result = array(False for _ in range(n))
    for i in range(n):
        if (value >> i) & 1:
            result[i] = True
    return result


@guppy
def apply_x_correction_guppy(q: array[qubit, 9], bits: array[bool, 9]) -> None:
    for i in range(9):
        if bits[i]:
            z(q[i])


apply_x_correction_guppy.check()


@guppy
def hadamard_operations_guppy(q: array[qubit, 9]) -> None:
    for i in range(9):
        h(q[i])


hadamard_operations_guppy.check()


@guppy
def reset_operations_guppy(a: array[qubit, 4]) -> None:
    for i in range(4):
        reset(a[i])


reset_operations_guppy.check()


@guppy
def apply_x_destabillizers_guppy(q: array[qubit, 9], syn: array[bool, 4]) -> None:
    if syn[0]:
        x(q[1])
        x(q[2])
    if syn[1]:
        x(q[2])
    if syn[2]:
        x(q[7])
        x(q[8])
    if syn[3]:
        x(q[8])


apply_x_destabillizers_guppy.check()


@guppy
def extract_x_syndrome_guppy(q: array[qubit, 9], a: array[qubit, 4]) -> array[bool, 4]:
    for i in range(4):
        h(a[i])

    cx(a[0], q[2])
    cx(a[0], q[5])
    h(a[0])
    s0 = measure_and_reset(a[0]).read()

    cx(a[1], q[5])
    cx(a[1], q[8])
    cx(a[1], q[4])
    cx(a[1], q[7])
    h(a[1])
    s1 = measure_and_reset(a[1]).read()

    cx(a[2], q[1])
    cx(a[2], q[4])
    cx(a[2], q[0])
    cx(a[2], q[3])
    h(a[2])
    s2 = measure_and_reset(a[2]).read()

    cx(a[3], q[3])
    cx(a[3], q[6])
    h(a[3])
    s3 = measure_and_reset(a[3]).read()
    return array(s0, s1, s2, s3)


extract_x_syndrome_guppy.check()


@guppy
def extract_z_syndrome_guppy(q: array[qubit, 9], a: array[qubit, 4]) -> array[bool, 4]:
    cx(q[1], a[0])
    cx(q[0], a[0])
    s0 = measure_and_reset(a[0]).read()

    cx(q[2], a[1])
    cx(q[1], a[1])
    cx(q[5], a[1])
    cx(q[4], a[1])
    s1 = measure_and_reset(a[1]).read()

    cx(q[4], a[2])
    cx(q[3], a[2])
    cx(q[7], a[2])
    cx(q[6], a[2])
    s2 = measure_and_reset(a[2]).read()

    cx(q[8], a[3])
    cx(q[7], a[3])
    s3 = measure_and_reset(a[3]).read()
    return array(s0, s1, s2, s3)


extract_z_syndrome_guppy.check()


@guppy
def main() -> None:
    decoder = Decoder913(nat(1))

    ax = array(qubit() for _ in range(4))
    az = array(qubit() for _ in range(4))
    q = array(qubit() for _ in range(9))

    syn_x = array(False for _ in range(4))
    syn_z = array(False for _ in range(4))

    hadamard_operations_guppy(q)
    syn_z = extract_z_syndrome_guppy(q, az)
    reset_operations_guppy(az)
    apply_x_destabillizers_guppy(q, syn_z)

    syn_x = extract_x_syndrome_guppy(q, ax)
    syn_x_int = readout_to_int(syn_x)
    decoder.set_pfu_value(syn_x_int)
    syn_x = extract_x_syndrome_guppy(q, ax)
    syn_x_int = readout_to_int(syn_x)
    decoder.update_pfu(syn_x_int)
    pfu: array[bool, 9] = pfu_to_readout(decoder.get_pfu())

    apply_x_correction_guppy(q, pfu)
    hadamard_operations_guppy(q)
    c = measure_array(q)
    output("c", collect_measurements(c))

    discard_array(ax)
    discard_array(az)

    decoder.reset_pfu()
    decoder.discard()
