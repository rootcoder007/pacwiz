# jarwiz (Rust client)

Rust client for the [jarwiz](https://github.com/rootcoder007/jarwiz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Depends only on serde_json; needs the `jarwiz` program on `PATH` (or `JARWIZ_CORE` set).

```rust
let mut j = jarwiz::Client::start(false)?;
println!("{}", j.run("summary(lm(mpg ~ wt, mtcars))")?.text);
let a = jarwiz::que("Do lm() and glm() agree on mpg ~ wt?", None, false)?;
println!("{}", a["answer"]);
```

Licence: all rights reserved (see LICENSE). Not published.
