# fountain_gpu_operators

This project focuses on **GPU operators for fountain-code payloads**. We depend
on [shhyang/fountain_engine](https://github.com/shhyang/fountain_engine) for
belief propagation, inactivation, Gaussian elimination and back substitution.
The Rust engine decides which operations to perform. The GPU backend will
execute them on symbol data.

<!-- The first step is a [PyO3 binding](src/lib.rs) for inspecting the engine's
decode plan from Python. It currently supports binary, non-systematic LT
equations without a precode. GPU execution is still under development. -->

## Prerequisite — build the engine Python extension

Use [uv](https://docs.astral.sh/uv/getting-started/installation/) and
[Rust](https://rustup.rs/) to build the extension from the repository root.

```bash
uv sync --locked
uv run python build.py
```

## Run the tests

```bash
uv run python -m unittest discover -s tests -v
```

[The Python test](tests/test_engine.py) calls the local extension, checks
early stopping and rank deficiency, and replays the example on three
one-byte symbols to recover `b"GPU"`.
