# contributing

thanks for looking this far down.

## before anything

the code is not under an open license yet (see [`LICENSE`](LICENSE)). so a pull request needs a
word first: open an issue, say what you want to change and why.

issues are welcome for anything: a wrong number, a test that should exist, a sentence that lies.

## run the checks

```sh
cargo fmt --check
cargo clippy --release --locked --all-targets -- -D warnings
cargo test --release --locked
```

the same three run on every pull request and on main. a change that breaks one does not go in.

## the rules

- every claim about physics points to a test or a reference. if it was not measured, it says
  `not measured`.
- numbers are not jokes. no humour in a number, a test, a tolerance or an equation.
- one joke per section, at most. zero is fine. the marginalia of a label are the exception.
- lowercase, except what has an exact form: surnames, catalogues, symbols, units and code.
- the only dependency writes png files. a second one needs a good reason.
- no `unsafe`.

more in [`conventions.md`](conventions.md).
