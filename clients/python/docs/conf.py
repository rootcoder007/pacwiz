import os
import sys

sys.path.insert(0, os.path.abspath("../src"))
import pacwiz  # noqa: E402

project = "pacwiz"
author = "Vansh Singh Ruhela"
copyright = "2026, Vansh Singh Ruhela (rootcoder007)"
release = version = pacwiz.__version__
extensions = ["sphinx.ext.autodoc", "sphinx.ext.napoleon", "sphinx.ext.viewcode"]
autodoc_member_order = "bysource"
autodoc_typehints = "description"
napoleon_google_docstring = True
html_theme = "alabaster"
html_title = f"pacwiz {version} for Python"
