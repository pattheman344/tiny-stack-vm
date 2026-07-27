# tiny-stack-vm

A small stack-based virtual machine written in Rust. It reads instructions from
`program.pasm`, assembles them, and runs them using a stack of `i32` values.

I made this project to experiment with how a basic VM works. It currently has
arithmetic, stack operations, jumps, labels, comparisons, and a small block of
memory.

## Running it

You need Rust 1.85 or newer because the project uses the 2024 edition.

Create a `program.pasm` file in the project directory:

```text
push 20
push 22
add
print
halt
```

Then run:

```sh
cargo run
```

You should get:

```text
IP: 3, Result: 42
```

The VM always looks for `program.pasm` in the directory it is run from. To use
a different filename, change the `file_path` variable in `src/main.rs`.

## Syntax

Each instruction goes on its own line. Instructions are lowercase and some of
them take an argument:

```text
push 10
store 0
load 0
print
halt
```

Labels also go on their own line:

```text
start:
push 1
jmp start
```

You can use a label or a zero-based instruction index as the target of `jmp`
and `jz`. Labels do not count as instructions.

There is no comment syntax yet.

## Instructions

The top of the stack is shown on the right in the table below.

| Instruction | Stack change | What it does |
| --- | --- | --- |
| `push n` | `[...] -> [..., n]` | Pushes `n` onto the stack |
| `add` | `[..., a, b] -> [..., a + b]` | Adds two values |
| `sub` | `[..., a, b] -> [..., a - b]` | Subtracts `b` from `a` |
| `mul` | `[..., a, b] -> [..., a * b]` | Multiplies two values |
| `div` | `[..., a, b] -> [..., a / b]` | Divides `a` by `b` using integer division |
| `neg` | `[..., a] -> [..., -a]` | Negates a value |
| `dup` | `[..., a] -> [..., a, a]` | Duplicates the top value |
| `swap` | `[..., a, b] -> [..., b, a]` | Swaps the top two values |
| `pop` | `[..., a] -> [...]` | Removes the top value |
| `print` | `[..., a] -> [...]` | Prints and removes the top value |
| `eq` | `[..., a, b] -> [..., 0 or 1]` | Checks whether two values are equal |
| `gt` | `[..., a, b] -> [..., 0 or 1]` | Checks whether `a > b` |
| `lt` | `[..., a, b] -> [..., 0 or 1]` | Checks whether `a < b` |
| `not` | `[..., a] -> [..., 0 or 1]` | Pushes `1` if `a` is zero, otherwise `0` |
| `jmp target` | unchanged | Jumps to an instruction or label |
| `jz target` | `[..., a] -> [...]` | Jumps if `a` is zero |
| `store address` | `[..., a] -> [...]` | Stores `a` in memory |
| `load address` | `[...] -> [..., a]` | Loads a value from memory |
| `halt` | unchanged | Stops the VM |

The VM has 256 memory cells, numbered `0` to `255`. They all start at `0`.

## Countdown example

```text
push 3
loop:
dup
print
push 1
sub
dup
jz done
jmp loop
done:
pop
halt
```

Output:

```text
IP: 2, Result: 3
IP: 2, Result: 2
IP: 2, Result: 1
```

## How it works

The code is split into four Rust source files:

- `src/main.rs` reads `program.pasm`, passes it to the assembler, and starts the VM.
- `src/assembler.rs` assembles the source in two passes. The first pass finds
  labels and records their instruction positions, and the second pass turns
  each line into an `Instruction`.
- `src/instruction.rs` defines the VM's instruction set.
- `src/vm.rs` runs the assembled instructions while keeping track of the stack,
  memory, and instruction pointer.

Most operations remove their inputs from the stack and push the result back.
`print`, `store`, and `jz` also remove the value they use.

## Limitations

Error handling is still basic. Invalid instructions, missing stack values,
division by zero, unknown labels, and invalid memory addresses will usually
panic. Arithmetic can also overflow.

The input filename is currently fixed, instructions are case-sensitive, and
comments are not supported.

____

The release binary is also available in Releases. If there are any bugs/errors that are not mentioned in the limitations section, feel free to open an issue.
