# frozen_string_literal: true

require_relative "lib/pacwiz"

Gem::Specification.new do |s|
  s.name = "pacwiz"
  s.version = Pacwiz::VERSION
  s.summary = "Ruby client for pacwiz, an AI package manager and research agent"
  s.description = "Starts the pacwiz program (pacwiz serve) and talks MCP to it: run R code in a sandboxed lab, find and install packages, ask a model a research question."
  s.authors = ["Vansh Singh Ruhela"]
  s.homepage = "https://pacwiz.crimlab.dev"
  s.licenses = ["Apache-2.0", "BSD-3-Clause", "MIT"]
  s.required_ruby_version = ">= 3.1"
  s.files = Dir["lib/**/*.rb"] + %w[README.md LICENSE-APACHE LICENSE-BSD LICENSE-MIT]
  s.metadata = { "source_code_uri" => "https://github.com/rootcoder007/pacwiz", "rubygems_mfa_required" => "true" }
end
