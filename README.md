# Concrete Semantics: study guide

Independent companion to Tobias Nipkow and Gerwin Klein’s [Concrete Semantics: With Isabelle/HOL](https://link.springer.com/book/10.1007/978-3-319-10542-0) (Springer, 2014). The two parts, thirteen chapters, and three reference appendices follow the [authors’ edition](https://concrete-semantics.in.tum.de/concrete-semantics.pdf), including numbered subsections found in the chapter text. Short study headings, examples, diagrams, and exercises are original.

## Read

From the repository root, run `python3 -m http.server 8000 --bind 127.0.0.1` and open [the local reader](http://127.0.0.1:8000/). It has chapter and section navigation, full-text search, and source previews. Rendering, sanitization, and highlighting use version-pinned CDN assets. Alternatively begin with [the Markdown introduction](start.md).

## Run

```sh
isabelle build -D examples/isabelle -j 2
python3 -m unittest discover -s tests -v
python3 examples/stack_compiler.py
rustc --edition=2021 --test examples/stack_compiler.rs -o /tmp/cs-stack-tests
/tmp/cs-stack-tests
rustc --edition=2021 examples/stack_compiler.rs -o /tmp/cs-stack
/tmp/cs-stack
```

The standalone Isabelle2025-1 theory imports `Main`, not the textbook theories. It proves the compiler correct for arbitrary starting stacks and continuation code; direct proof checks cover a nested expression and an underflow. The Python/Rust models each check 1,764 combinations of expression, initial stack, and continuation, plus direct boundary cases. Both demos print `5 77`.

For the authors’ evolving companion artifacts and matching Isabelle versions, visit the [book site](https://concrete-semantics.in.tum.de/). The [MIT license](LICENSE) applies to this companion’s original files only.
