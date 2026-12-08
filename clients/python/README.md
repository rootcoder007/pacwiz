# jarviz (Python client)

Python client for the [jarviz](https://github.com/rootcoder007/jarviz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Standard library only; needs the `jarviz` program on `PATH` (or `JARVIZ_CORE` set).

```python
from jarviz import Jarviz, que

with Jarviz() as j:
    print(j.run("summary(lm(mpg ~ wt, mtcars))").text)

print(que("Do lm() and glm() give the same coefficient for wt in mpg ~ wt?").answer)
```

Licence: all rights reserved (see LICENSE). Not published.
