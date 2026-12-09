# pacwiz-client (Rust)

On crates.io as `pacwiz-client` (the program itself is `pacwiz`); in code it is still `pacwiz`:
`cargo add pacwiz-client`, then `use pacwiz::Client`.

Rust client for the [pacwiz](https://github.com/rootcoder007/pacwiz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Depends only on serde_json; needs the `pacwiz` program on `PATH` (or `PACWIZ_CORE` set).

```rust
let mut j = pacwiz::Client::start(false)?;
println!("{}", j.run("summary(lm(mpg ~ wt, mtcars))")?.text);
let a = pacwiz::aye("Do lm() and glm() agree on mpg ~ wt?", None, false)?;
println!("{}", a["answer"]);
```

Licence: Apache-2.0 OR BSD-3-Clause OR MIT (see LICENSE-APACHE, LICENSE-BSD, LICENSE-MIT). Not published yet.
