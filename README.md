# tiny-stack-vm

A small stack-based virtual machine and compiler written in Rust. The compiler
reads a simple source program from `program.pat`, turns arithmetic expressions
into stack-machine instructions, and runs the result on the VM.

I made this project to experiment with the basic stages of a language
implementation: lexing, parsing, compiling, and executing bytecode.

## Running it

You need Rust 1.85 or newer because the project uses the 2024 edition.

Create a `program.pat` file in the project directory:

```text
print (20 + 1) * 2
```

Then run:

```sh
cargo run
```

The result is:

```text
IP: 5, Result: 42
()
```

The `IP` value is the position of the generated `print` instruction. The final
`()` is the debug representation of the VM runner's current return value.

With no argument, the program uses `program.pat`. You can also choose any
`.pat` source file explicitly:

```sh
cargo run -- examples/calculation.pat
```

To bypass the compiler and run stack-machine assembly directly, pass a `.pasm`
file instead:

```text
push 20
push 22
add
print
halt
```

```sh
cargo run -- program.pasm
```

The file extension selects the input mode: `.pat` files go through the lexer,
parser, and compiler, while `.pasm` files go through the assembler. Other file
extensions are rejected.

## Source language

The source language currently has one statement, `print`, followed by an
integer arithmetic expression:

```text
print 2 + 3
print 10 - 4
print 6 * 7
print 20 / 5
```

Expressions support:

- non-negative `i32` integer literals
- `+`, `-`, `*`, and `/`
- parentheses

Multiplication and division have higher precedence than addition and
subtraction. Operators at the same precedence level are evaluated from left to
right:

```text
print 2 + 3 * 4
print (2 + 3) * 4
```

This prints `14` and then `20`.

Whitespace, including newlines, only separates tokens. There are no statement
terminators and comments are not supported yet.

## Compilation

Each expression is compiled to stack-machine instructions. For example:

```text
print (12 + 3) * 4
```

is equivalent to:

```text
push 12
push 3
add
push 4
mul
print
halt
```

The compiler currently emits `push`, `add`, `sub`, `mul`, `div`, `print`, and a
final `halt`. The VM also implements the larger bytecode instruction set below,
although those additional instructions must be written in a `.pasm` file
rather than a `.pat` source file.

## VM instruction set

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

## How it works

The selected file goes through one of two pipelines:

```text
program.pat -> lexer -> parser -> compiler -> VM
program.pasm -> assembler -----------------> VM
```

- `src/main.rs` reads the requested file, selects a frontend from its extension,
  and starts the VM.
- `src/assembler.rs` converts `.pasm` instructions and labels into VM
  instructions.
- `src/lexer.rs` converts source characters into keywords, numbers, operators,
  parentheses, and an end-of-file token.
- `src/parser.rs` builds an expression tree while applying operator precedence
  and left associativity.
- `src/compiler.rs` recursively emits stack-machine instructions from that
  syntax tree and appends `halt`.
- `src/instruction.rs` defines the VM's instruction set.
- `src/vm.rs` executes the generated instructions while tracking the stack,
  memory, and instruction pointer.

## Limitations

The `.pat` source language is intentionally minimal. It only supports `print`
statements and arithmetic expressions; it does not yet have variables, control
flow, unary minus, or comments.

Error handling is also basic. Unexpected characters or words, malformed
expressions, values outside the `i32` range, division by zero, and arithmetic
overflow will usually panic. Instructions are case-sensitive.

----

The release binary is also available in Releases. If there are any bugs or
errors that are not mentioned in the limitations section, feel free to open an
issue.
