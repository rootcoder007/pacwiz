# OSS-Fuzz

These three files make pacwiz an OSS-Fuzz project: Google runs its fuzz targets around the clock and
files private reports for crashes.

1. Fill in `primary_contact` in project.yaml (an address tied to a Google account).
2. Copy the three files to `projects/pacwiz/` in a fork of https://github.com/google/oss-fuzz.
3. Check the build there: `python3 infra/helper.py build_fuzzers pacwiz` and
   `python3 infra/helper.py check_build pacwiz`.
4. Open the pull request.

The targets are the ones fuzz.yml runs on every change: `mcp` (MCP messages), `parsers`
(manager output, licence names, configuration) and `tools` (tool calls with any arguments).
