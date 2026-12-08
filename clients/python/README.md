# jarwiz (Python client)

Python client for the [jarwiz](https://github.com/rootcoder007/jarwiz) program, which lets an AI
model find, install and run packages in a throwaway library and keeps a replayable record.
Standard library only; needs the `jarwiz` program on `PATH` (or `JARWIZ_CORE` set).

```python
from jarwiz import Jarwiz, que

with Jarwiz() as j:
    print(j.run("summary(lm(mpg ~ wt, mtcars))").text)

print(que("Do lm() and glm() give the same coefficient for wt in mpg ~ wt?").answer)
```

Licence: all rights reserved (see LICENSE). Not published.
