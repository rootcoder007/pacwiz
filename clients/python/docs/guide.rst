Getting started
===============

Install
-------

The client needs the pacwiz program. Install it with the script from the project's README,
or set ``PACWIZ_CORE`` to its path. Then::

    pip install pacwiz

Run R code
----------

A :class:`pacwiz.Pacwiz` is one running pacwiz with a lab of its own::

    from pacwiz import Pacwiz

    with Pacwiz() as p:
        r = p.run("fit <- lm(mpg ~ wt, data = mtcars)\nprint(round(coef(fit), 3))")
        print(r.text)
        print(p.run("stop('no')").is_error)   # True: an R error is reported, not raised

Find, read and install packages
-------------------------------

::

    with Pacwiz(allow_install=True) as p:
        print(p.find("negative binomial mixed model").text)
        print(p.help("glmmTMB", "glmmTMB").text)
        p.install("glmmTMB")
        print(p.run("library(glmmTMB); packageVersion('glmmTMB')").text)

Packages go into the lab's own library; yours are never changed. Without
``allow_install=True``, :meth:`~pacwiz.Pacwiz.install` is refused.

Ask a model
-----------

:func:`pacwiz.aye` asks a research question. The model writes and runs the code, in the
operating system's sandbox, and every step is kept in a lab::

    from pacwiz import aye

    a = aye("Do lm() and glm() give the same coefficient for wt in mpg ~ wt on mtcars?")
    print(a.answer)
    print(a.model, a.steps, a.secs, a.lab)

The model is chosen with ``model=``: Ollama on this or another machine, Ollama Cloud,
Anthropic, OpenAI, Google Gemini, DeepSeek, OpenRouter, any OpenAI-compatible server, or
Claude Code. With ``model=None`` pacwiz uses its ``model`` setting, else the first API key in
the environment, then Claude Code, then a local Ollama model. ``pacwiz setup`` in a terminal
sets a model and keys once.

Environment
-----------

``PACWIZ_CORE``
    The pacwiz program; else ``pacwiz`` on ``PATH``.
``PACWIZ_HOME``
    Where labs and settings are kept.
``PACWIZ_MODEL``
    The model, as in :func:`pacwiz.aye`.
