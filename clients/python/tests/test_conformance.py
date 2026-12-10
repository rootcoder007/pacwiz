"""Conformance checks shared by every client. Run: python -m unittest discover -s tests"""

import json
import os
import shutil
import tempfile
import unittest
import unittest.mock

from pacwiz import Pacwiz, aye, bin_path


def found() -> bool:
    try:
        return os.path.exists(bin_path())
    except OSError:
        return False


class Path(unittest.TestCase):
    def test_skips_relative_entries(self) -> None:
        # a pacwiz in the current folder (".", "") or a relative entry is never the one started
        name = "pacwiz.exe" if os.name == "nt" else "pacwiz"
        with tempfile.TemporaryDirectory() as t:
            here, there = os.path.join(t, "here"), os.path.join(t, "there")
            for d in (here, there):
                os.mkdir(d)
                with open(os.path.join(d, name), "w") as f:
                    f.write("#!/bin/sh\n")
                os.chmod(os.path.join(d, name), 0o700)
            cwd = os.getcwd()
            os.chdir(here)
            try:
                path = os.pathsep.join(["", ".", "here", there])
                with unittest.mock.patch.dict(os.environ, {"PATH": path, "PATHEXT": ".EXE"}):
                    os.environ.pop("PACWIZ_CORE", None)
                    self.assertEqual(bin_path(), os.path.join(there, name))
                with unittest.mock.patch.dict(os.environ, {"PATH": "."}):
                    os.environ.pop("PACWIZ_CORE", None)
                    self.assertRaises(FileNotFoundError, bin_path)
            finally:
                os.chdir(cwd)


@unittest.skipUnless(found(), "pacwiz program not found")
class Conformance(unittest.TestCase):
    def setUp(self) -> None:
        self.home = tempfile.mkdtemp()
        os.environ["PACWIZ_HOME"] = self.home

    def tearDown(self) -> None:
        shutil.rmtree(self.home, ignore_errors=True)

    def test_tools(self) -> None:
        with Pacwiz() as j:
            self.assertEqual(j.tools(), ["find", "help", "run", "names", "db", "licenses", "vulns", "skill", "updates", "repos", "remember", "permission"])
            r = j.run("cat(6 * 7)")
            self.assertEqual((r.text, r.is_error), ("42", False))
            e = j.run("stop('boom')")
            self.assertTrue(e.is_error and "boom" in e.text)
            self.assertTrue(j.install("x").is_error)
            self.assertEqual(j.run("cat('é ✓ \"q\" \\\\ \\n')").text, 'é ✓ "q" \\')

    def test_que_mock(self) -> None:
        f = os.path.join(self.home, "mock.json")
        with open(f, "w") as fh:
            json.dump([{"calls": [{"name": "run", "args": {"code": "cat(1)"}}]}, {"text": "done"}], fh)
        os.environ["PACWIZ_MOCK"] = f
        a = aye("x", "mock")
        self.assertEqual((a.answer, a.steps), ("done", 2))


if __name__ == "__main__":
    unittest.main()
