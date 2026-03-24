# Rosalind project

The Rosalind project is a platform for learning bioinformatics through problem solving.
More information about the project is available at http://rosalind.info/about/

This repository contains solutions to some of the Rosalind problems. Each problem is available as a subcommand under the main executable.

## 1. Usage

By default, this application compiles to a binary called `rosalind`. Sample usage is given in the code snippet below:

```bash
# Shows the available subcommands
$ rosalind --help

Solutions to the Rosalind Project problem set

Usage: rosalind <COMMAND>

Commands:
  dna    Counting DNA Nucleotides
  rna    Transcribing DNA into RNA
  revc   Complementing a Strand of DNA
  prot   Translating RNA into Protein
  gc     Computing GC Content
  fib    Rabbits and Recurrence Relations
  fibd   Mortal Fibonacci Rabbits
  hamm   Counting Point Mutations
  perm   Enumerating Gene Orders
  sign   Enumerating Oriented Gene Orderings
  subs   Finding a Motif in DNA
  mrna   Inferring mRNA from Protein
  iprb   Introduction to Mendelian Inheritance
  help   Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

### Example subcommand help

```bash
$ rosalind revc --help

Complementing a Strand of DNA

Usage: rosalind revc <DNA_STRING>

Arguments:
  <DNA_STRING>

Options:
  -h, --help  Print help
```

### Example subcommand

```bash
$ rosalind revc ACGTACGTC
GACGTACGT
```

## 2. Setup

This project is written entirely in Rust (edition 2021). You can get Rust
from [rust-lang.org](https://www.rust-lang.org/).

Once you have a working installation of rust available,
proceed as follows from a terminal session:

```bash
$ cd <SOME_WORKING_DIR>
$ git clone <THIS_REPO>
$ cd rosalind
$ cargo build
```

## 3 Testing

From within the `rosalind` repo directory use:

```bash
$ cargo test
$ cargo clippy --all-targets --all-features -- -D warnings
$ cargo fmt --all --check
```
