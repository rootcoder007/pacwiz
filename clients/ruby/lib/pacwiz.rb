# frozen_string_literal: true

# Ruby client for the pacwiz program.
#
# Starts +pacwiz serve+ and talks MCP (JSON-RPC lines on stdin/stdout). Standard library only.
#
#   require "pacwiz"
#   Pacwiz::Client.open { |p| puts p.run("summary(lm(mpg ~ wt, mtcars))").text }
#   puts Pacwiz.aye("Do lm() and glm() agree on mpg ~ wt?").answer
require "json"
require "open3"

module Pacwiz
  VERSION = "0.1.0"

  # The pacwiz program this client starts: PACWIZ_CORE when set, else pacwiz in an absolute PATH
  # entry (never the current folder). Raises Errno::ENOENT when neither is there.
  def self.bin_path
    core = ENV["PACWIZ_CORE"].to_s
    return core unless core.empty?

    # Only absolute entries: Windows looks in the current folder before PATH, so a bare "pacwiz"
    # would run a pacwiz.exe left in whatever folder this runs from (CWE-427).
    # On Windows only .exe and .com: a .cmd or .bat earlier on PATH would run through cmd.exe,
    # which reads the arguments as commands of its own.
    exts = Gem.win_platform? ? %w[.exe .com] : [""]
    ENV.fetch("PATH", "").split(File::PATH_SEPARATOR).each do |d|
      next unless File.absolute_path?(d)

      exts.each do |e|
        f = File.join(d, "pacwiz#{e}")
        return f if File.file?(f) && File.executable?(f)
      end
    end
    raise Errno::ENOENT, "pacwiz is not on PATH; install it or set PACWIZ_CORE"
  end

  # What a tool returned: its text, and whether it reported a failure.
  Result = Struct.new(:text, :error, keyword_init: true) do
    def error? = error
  end

  # A model's answer, from Pacwiz.aye.
  Answer = Struct.new(:answer, :model, :lab, :steps, :tokens_in, :tokens_out, :cost_usd, :secs, :extra,
                      keyword_init: true)

  class Error < StandardError; end

  # A running +pacwiz serve+, with a lab of its own. Calls from several threads are serialised.
  class Client
    # Start one, yield it and close it after (or return it, to close yourself).
    def self.open(allow_install: false)
      c = new(allow_install: allow_install)
      return c unless block_given?

      begin
        yield c
      ensure
        c.close
      end
    end

    def initialize(allow_install: false)
      cmd = [Pacwiz.bin_path, "serve"]
      cmd << "--allow-install" if allow_install
      @in, @out, @wait = Open3.popen2(*cmd)
      @in.set_encoding("UTF-8")
      @out.set_encoding("UTF-8")
      @id = 0
      @lock = Mutex.new
      rpc("initialize", { "protocolVersion" => "2025-06-18" })
    rescue SystemCallError => e
      raise Error, "cannot start pacwiz: #{e.message}"
    end

    # The names of the tools this pacwiz offers, such as run, find, help.
    def tools = rpc("tools/list", {})["tools"].map { |t| t["name"] }

    # Call any tool by name with its arguments (a Hash, as its schema gives them).
    def call(tool, args)
      r = rpc("tools/call", { "name" => tool, "arguments" => args })
      text = (r["content"] || [{}]).first&.fetch("text", "") || ""
      Result.new(text: text, error: r["isError"] ? true : false)
    end

    # Run R code in a new R process inside the lab. An R error does not raise: it comes back
    # with error? set.
    def run(code) = call("run", { "code" => code })

    # Search CRAN, r-universe and GitHub for R packages.
    def find(query) = call("find", { "query" => query })

    # Read a package's help: its index, or one topic.
    def help(pkg, topic = "") = call("help", { "pkg" => pkg, "topic" => topic })

    # Install packages into the lab's own library ("pkg", "user/pkg", "github:owner/repo");
    # refused, with error? set, unless the client was opened with allow_install: true.
    def install(*pkgs) = call("install", { "pkgs" => pkgs })

    # Stop the pacwiz process and wait for it. The lab is kept.
    def close
      @in.close unless @in.closed?
      @wait.value
      @out.close unless @out.closed?
    end

    private

    def rpc(method, params)
      line = @lock.synchronize do
        @id += 1
        @in.puts(JSON.generate({ "jsonrpc" => "2.0", "id" => @id, "method" => method, "params" => params }))
        @in.flush
        @out.gets
      end
      raise Error, "pacwiz closed" if line.nil?

      r = JSON.parse(line)
      raise Error, r["error"]["message"] || "error" if r["error"]

      r["result"]
    end
  end

  # Ask a model a research question; it answers by running code, in a new lab, in the sandbox.
  # model: "provider:model" (such as "ollama:qwen3.5:4b", "anthropic", "grok"), or nil for
  # pacwiz's own choice.
  def self.aye(question, model: nil, allow_install: false)
    cmd = [bin_path, "aye", "--json", "-q"]
    cmd += ["-m", model] if model
    cmd << "--allow-install" if allow_install
    # "--": a question that starts with "-" is the question, not an option
    out, err, st = Open3.capture3(*cmd, "--", question)
    raise Error, "pacwiz aye failed: #{err.strip}" unless st.success?

    d = JSON.parse(out)
    keys = Answer.members - [:extra]
    known = keys.to_h { |k| [k, d.delete(k.to_s)] }
    Answer.new(**known, extra: d)
  end
end
