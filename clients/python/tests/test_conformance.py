"""Conformance checks shared by every client. Run: python -m unittest discover -s tests"""

import json
import os
import shutil
import tempfile
import unittest

from pacwiz import Pacwiz, aye, bin_path


@unittest.skipUnless(shutil.which(bin_path()) or os.path.exists(bin_path()), "pacwiz program not found")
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
