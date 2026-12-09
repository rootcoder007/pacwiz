#!/bin/bash -eu
# OSS-Fuzz: the three libFuzzer targets of core/fuzz (MCP messages, the parsers, tool calls)
cd $SRC/pacwiz/core
cargo fuzz build -O
for t in mcp parsers tools; do
  cp fuzz/target/x86_64-unknown-linux-gnu/release/$t $OUT/pacwiz_$t
done
