# pacwiz for Ruby

A client for the [pacwiz](https://github.com/rootcoder007/pacwiz) program: it starts `pacwiz serve` and talks MCP to it. Standard library only; the pacwiz program must be on `PATH` (or named by `PACWIZ_CORE`).

```ruby
require "pacwiz"

Pacwiz::Client.open do |p|
  puts p.run("summary(lm(mpg ~ wt, mtcars))").text
end
puts Pacwiz.aye("Do lm() and glm() agree on mpg ~ wt?").answer
```

Licence: Apache-2.0 OR BSD-3-Clause OR MIT (see LICENSE-APACHE, LICENSE-BSD, LICENSE-MIT). Not published yet.
