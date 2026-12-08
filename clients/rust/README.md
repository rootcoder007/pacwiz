# jarviz (Rust client)

Rust client for the [jarviz](https://github.com/rootcoder007/jarviz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Depends only on serde_json; needs the `jarviz` program on `PATH` (or `JARVIZ_CORE` set).

```rust
let mut j = jarviz::Client::start(false)?;
println!("{}", j.run("summary(lm(mpg ~ wt, mtcars))")?.text);
let a = jarviz::que("Do lm() and glm() agree on mpg ~ wt?", None, false)?;
println!("{}", a["answer"]);
```

Licence: all rights reserved (see LICENSE). Not published.
