"""Python client for the pacwiz program.

Starts ``pacwiz serve`` and talks MCP (JSON-RPC lines on stdin/stdout). Standard library only.

    from pacwiz import Pacwiz, que
    with Pacwiz() as j:
        print(j.run("summary(lm(mpg ~ wt, mtcars))").text)
    print(que("Do lm() and glm() agree on mpg ~ wt?").answer)
"""

from __future__ import annotations

import json
import os
import subprocess
import threading
from dataclasses import dataclass, field
from typing import Any, Optional

__version__ = "0.1.0"
__all__ = ["Pacwiz", "Result", "Answer", "que", "bin_path"]


def bin_path() -> str:
    """The pacwiz program to run: $PACWIZ_CORE, else ``pacwiz`` on PATH."""
    return os.environ.get("PACWIZ_CORE") or "pacwiz"


@dataclass(frozen=True)
class Result:
    """Text a tool returned and whether it reported an error."""

    text: str
    is_error: bool = False


@dataclass(frozen=True)
class Answer:
    """What ``pacwiz que --json`` returns."""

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
    """One running ``pacwiz serve`` with its own lab. Use as a context manager."""

    def __init__(self, allow_install: bool = False) -> None:
        cmd = [bin_path(), "serve"] + (["--allow-install"] if allow_install else [])
        try:
            self._p = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                       text=True, encoding="utf-8", bufsize=1)
        except OSError as e:
            raise RuntimeError(f"cannot start {bin_path()}: {e}") from e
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
        return [t["name"] for t in self._rpc("tools/list", {})["tools"]]

    def call(self, tool: str, args: dict) -> Result:
        r = self._rpc("tools/call", {"name": tool, "arguments": args})
        content = r.get("content") or [{}]
        return Result(content[0].get("text", ""), bool(r.get("isError")))

    def run(self, code: str) -> Result:
        """Run R code in a new R process inside the lab."""
        return self.call("run", {"code": code})

    def find(self, query: str) -> Result:
        return self.call("find", {"query": query})

    def help(self, pkg: str, topic: str = "") -> Result:
        return self.call("help", {"pkg": pkg, "topic": topic})

    def install(self, *pkgs: str) -> Result:
        """Add packages ("pkg", "user/pkg", "github:owner/repo") to the lab; needs allow_install."""
        return self.call("install", {"pkgs": list(pkgs)})

    def close(self) -> None:
        if self._p.stdin and not self._p.stdin.closed:
            self._p.stdin.close()
        self._p.wait()
        if self._p.stdout:
            self._p.stdout.close()

    def __enter__(self) -> "Pacwiz":
        return self

    def __exit__(self, *exc: object) -> None:
        self.close()


def que(question: str, model: Optional[str] = None, allow_install: bool = False) -> Answer:
    """Ask a model a question; ``model=None`` lets pacwiz choose."""
    cmd = [bin_path(), "que", "--json", "-q"]
    if model:
        cmd += ["-m", model]
    if allow_install:
        cmd.append("--allow-install")
    out = subprocess.run(cmd + [question], capture_output=True, text=True, encoding="utf-8")
    if out.returncode != 0:
        raise RuntimeError(f"pacwiz que failed: {out.stderr.strip()}")
    d = json.loads(out.stdout)
    known = {k: d.pop(k) for k in list(d) if k in Answer.__dataclass_fields__ and k != "extra"}
    return Answer(**known, extra=d)
