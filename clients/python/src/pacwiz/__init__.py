"""Python client for the pacwiz program.

Starts ``pacwiz serve`` and talks MCP (JSON-RPC lines on stdin/stdout). Standard library only.
::

    from pacwiz import Pacwiz, aye
    with Pacwiz() as j:
        print(j.run("summary(lm(mpg ~ wt, mtcars))").text)
    print(aye("Do lm() and glm() agree on mpg ~ wt?").answer)
"""

from __future__ import annotations

import json
import os
import subprocess
import threading
from dataclasses import dataclass, field
from typing import Any, Optional

__version__ = "0.1.0"
__all__ = ["Pacwiz", "Result", "Answer", "aye", "bin_path"]


def _on_path(name: str) -> Optional[str]:
    # Only absolute PATH entries, never the current folder: Windows looks there before PATH, so
    # a bare "pacwiz" would run a pacwiz.exe left in whatever folder this runs from (CWE-427).
    # On Windows only .exe and .com: a .cmd or .bat earlier on PATH would run through cmd.exe,
    # which reads the arguments as commands of its own.
    exts = [".exe", ".com"] if os.name == "nt" else [""]
    for d in os.environ.get("PATH", "").split(os.pathsep):
        # Windows keeps an entry with spaces in quotes; the shell strips them
        d = d.strip('"')
        if not os.path.isabs(d):
            continue
        for e in exts:
            f = os.path.join(d, name + e)
            if os.path.isfile(f) and os.access(f, os.X_OK):
                return f
    return None


def bin_path() -> str:
    """The pacwiz program this client starts.

    Returns:
        The environment variable ``PACWIZ_CORE`` when it is set, else ``pacwiz`` found in an
        absolute ``PATH`` entry (never the current folder).

    Raises:
        FileNotFoundError: Neither is there.
    """
    p = os.environ.get("PACWIZ_CORE") or _on_path("pacwiz")
    if not p:
        raise FileNotFoundError("pacwiz is not on PATH; install it or set PACWIZ_CORE")
    return p


@dataclass(frozen=True)
class Result:
    """What a tool returned.

    Attributes:
        text: The tool's output: for :meth:`Pacwiz.run`, what the R code printed, then its
            messages, warnings and errors.
        is_error: ``True`` when the tool reported a failure, such as an R error or an install
            that was not allowed.
    """

    text: str
    is_error: bool = False


@dataclass(frozen=True)
class Answer:
    """A model's answer, from :func:`aye`.

    Attributes:
        answer: The answer, in plain words.
        model: The model that answered, as ``provider:model``.
        lab: The id of the lab that keeps every step (``pacwiz replay LAB`` runs it again).
        steps: How many model turns it took.
        tokens_in: Tokens sent to the model, over all turns.
        tokens_out: Tokens the model wrote.
        cost_usd: The cost, when the provider reports it; else ``None``.
        secs: Seconds from start to answer.
        extra: Any other field pacwiz returned, kept as is.
    """

    answer: str
    model: str = ""
    lab: str = ""
    steps: int = 0
    tokens_in: int = 0
    tokens_out: int = 0
    cost_usd: Optional[float] = None
    secs: float = 0.0
    extra: dict = field(default_factory=dict)


class Pacwiz:
    """A running ``pacwiz serve``, with a lab of its own.

    Each instance starts one pacwiz process and talks to it over MCP (JSON-RPC lines on
    stdin and stdout). Every call runs in that process's lab, so packages installed with
    :meth:`install` are there for later :meth:`run` calls. Use it as a context manager, or
    call :meth:`close`. Calls from several threads are serialised.

    Args:
        allow_install: Let :meth:`install` add packages to the lab's own library. Your own
            libraries are never changed.

    Raises:
        RuntimeError: The program could not be started; see :func:`bin_path`.

    Example:
        >>> with Pacwiz() as p:                                  # doctest: +SKIP
        ...     print(p.run("print(6 * 7)").text)
        [1] 42
    """

    def __init__(self, allow_install: bool = False) -> None:
        try:
            cmd = [bin_path(), "serve"] + (["--allow-install"] if allow_install else [])
            self._p = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                       text=True, encoding="utf-8", bufsize=1)
        except OSError as e:
            raise RuntimeError(f"cannot start pacwiz: {e}") from e
        self._id = 0
        self._lock = threading.Lock()
        self._rpc("initialize", {"protocolVersion": "2025-06-18"})

    def _rpc(self, method: str, params: dict) -> Any:
        with self._lock:
            self._id += 1
            req = {"jsonrpc": "2.0", "id": self._id, "method": method, "params": params}
            assert self._p.stdin and self._p.stdout
            self._p.stdin.write(json.dumps(req, ensure_ascii=False) + "\n")
            self._p.stdin.flush()
            line = self._p.stdout.readline()
        if not line:
            raise RuntimeError("pacwiz closed")
        r = json.loads(line)
        if r.get("error"):
            raise RuntimeError(r["error"].get("message", "error"))
        return r.get("result")

    def tools(self) -> list[str]:
        """The names of the tools this pacwiz offers, such as ``run``, ``find``, ``help``."""
        return [t["name"] for t in self._rpc("tools/list", {})["tools"]]

    def call(self, tool: str, args: dict) -> Result:
        """Call any tool by name.

        Args:
            tool: A name from :meth:`tools`.
            args: The tool's arguments, as its schema gives them.

        Returns:
            The tool's text and whether it reported an error.

        Raises:
            RuntimeError: The program closed, or refused the call (an unknown tool, for one).
        """
        r = self._rpc("tools/call", {"name": tool, "arguments": args})
        content = r.get("content") or [{}]
        return Result(content[0].get("text", ""), bool(r.get("isError")))

    def run(self, code: str) -> Result:
        """Run R code in a new R process inside the lab.

        The process starts with ``--vanilla`` and the lab's library first on the library
        path. An R error does not raise: it comes back with ``is_error`` set.

        Args:
            code: R code, one or more lines.

        Returns:
            What the code printed, then its messages, warnings and errors.
        """
        return self.call("run", {"code": code})

    def find(self, query: str) -> Result:
        """Search CRAN, r-universe and GitHub for R packages.

        Args:
            query: Words to search for, such as ``"negative binomial mixed model"``.
        """
        return self.call("find", {"query": query})

    def help(self, pkg: str, topic: str = "") -> Result:
        """Read a package's help: its index, or one topic.

        Args:
            pkg: The package name.
            topic: A help topic, such as a function name; empty for the package's index.
        """
        return self.call("help", {"pkg": pkg, "topic": topic})

    def install(self, *pkgs: str) -> Result:
        """Install packages into the lab's own library.

        Args:
            *pkgs: Package names: ``"pkg"`` (CRAN), ``"user/pkg"`` (r-universe) or
                ``"github:owner/repo"``.

        Returns:
            The install log. Without ``allow_install=True`` the call is refused, with
            ``is_error`` set.
        """
        return self.call("install", {"pkgs": list(pkgs)})

    def close(self) -> None:
        """Stop the pacwiz process and wait for it to exit. The lab is kept."""
        if self._p.stdin and not self._p.stdin.closed:
            self._p.stdin.close()
        self._p.wait()
        if self._p.stdout:
            self._p.stdout.close()

    def __enter__(self) -> "Pacwiz":
        return self

    def __exit__(self, *exc: object) -> None:
        self.close()


def aye(question: str, model: Optional[str] = None, allow_install: bool = False) -> Answer:
    """Ask a model a research question; it answers by running code.

    Runs ``pacwiz aye --json``. The model writes and runs code in a new lab, in the
    operating system's sandbox, and every step is kept there.

    Args:
        question: The question, in plain words.
        model: ``provider:model``, such as ``"ollama:qwen3.5:4b"``, ``"anthropic"``,
            ``"openai:gpt-5"``, ``"gemini"``, ``"deepseek"``, ``"openrouter"`` or
            ``"claude"``. ``None`` lets pacwiz choose: the ``model`` setting, else the first
            API key in the environment, Claude Code, then a local Ollama model.
        allow_install: Let the model install packages into the lab's own library.

    Returns:
        The answer, with the model, lab, steps, tokens, cost and time.

    Raises:
        RuntimeError: pacwiz failed, for example with no model available.

    Example:
        >>> a = aye("Median of mtcars$mpg?")                     # doctest: +SKIP
        >>> a.answer, a.lab
    """
    cmd = [bin_path(), "aye", "--json", "-q"]
    if model:
        cmd += ["-m", model]
    if allow_install:
        cmd.append("--allow-install")
    # "--": a question that starts with "-" is the question, not an option
    out = subprocess.run(cmd + ["--", question], capture_output=True, text=True, encoding="utf-8")
    if out.returncode != 0:
        raise RuntimeError(f"pacwiz aye failed: {out.stderr.strip()}")
    d = json.loads(out.stdout)
    known = {k: d.pop(k) for k in list(d) if k in Answer.__dataclass_fields__ and k != "extra"}
    return Answer(**known, extra=d)
