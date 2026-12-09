# OSS-Fuzz

These three files make pacwiz an OSS-Fuzz project: Google runs its fuzz targets around the clock and
files private reports for crashes.

1. Copy the three files to `projects/pacwiz/` in a fork of https://github.com/google/oss-fuzz.
2. Check the build there: `python3 infra/helper.py build_fuzzers pacwiz` and
   `python3 infra/helper.py check_build pacwiz`.
3. Open the pull request.

The oss-fuzz workflow runs the same checks on every change to these files or to the fuzz targets, and weekly.

The targets are the ones fuzz.yml runs on every change: `mcp` (MCP messages), `parsers`
(manager output, licence names, configuration) and `tools` (tool calls with any arguments).
