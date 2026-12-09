# pacwiz (Python client)

Python client for the [pacwiz](https://github.com/rootcoder007/pacwiz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Standard library only; needs the `pacwiz` program on `PATH` (or `PACWIZ_CORE` set).

```python
from pacwiz import Pacwiz, aye

with Pacwiz() as j:
    print(j.run("summary(lm(mpg ~ wt, mtcars))").text)

print(aye("Do lm() and glm() give the same coefficient for wt in mpg ~ wt?").answer)
```

Licence: Apache-2.0 OR BSD-3-Clause OR MIT (see LICENSE-APACHE, LICENSE-BSD, LICENSE-MIT). Not published yet.
