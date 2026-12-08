# pacwiz (Rust client)

Rust client for the [pacwiz](https://github.com/rootcoder007/pacwiz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Depends only on serde_json; needs the `pacwiz` program on `PATH` (or `PACWIZ_CORE` set).

```rust
let mut j = pacwiz::Client::start(false)?;
println!("{}", j.run("summary(lm(mpg ~ wt, mtcars))")?.text);
let a = pacwiz::que("Do lm() and glm() agree on mpg ~ wt?", None, false)?;
println!("{}", a["answer"]);
```

Licence: all rights reserved (see LICENSE). Not published.
