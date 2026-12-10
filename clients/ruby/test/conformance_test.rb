# frozen_string_literal: true

# Conformance checks shared by every client. Run: ruby -Ilib test/conformance_test.rb
require "minitest/autorun"
require "json"
require "tmpdir"
require "fileutils"
require "pacwiz"

class PathTest < Minitest::Test
  # a pacwiz in the current folder or a relative PATH entry is never the one started
  def test_skips_relative_entries
    # the client names it pacwiz.exe; Windows finds the file under either spelling
    name = Gem.win_platform? ? "pacwiz.exe" : "pacwiz"
    Dir.mktmpdir do |t|
      %w[here there].each do |d|
        FileUtils.mkdir(File.join(t, d))
        File.write(File.join(t, d, name), "#!/bin/sh\n")
        File.chmod(0o755, File.join(t, d, name))
      end
      saved = ENV.to_h.slice("PATH", "PATHEXT", "PACWIZ_CORE")
      begin
        ENV.delete("PACWIZ_CORE")
        ENV["PATHEXT"] = ".EXE"
        Dir.chdir(File.join(t, "here")) do
          ENV["PATH"] = ["", ".", "here", File.join(t, "there")].join(File::PATH_SEPARATOR)
          assert_equal File.join(t, "there", name), Pacwiz.bin_path
          ENV["PATH"] = "."
          assert_raises(Errno::ENOENT) { Pacwiz.bin_path }
        end
      ensure
        %w[PATH PATHEXT PACWIZ_CORE].each { |k| ENV[k] = saved[k] }
      end
    end
  end
end

class ConformanceTest < Minitest::Test
  def setup
    found = begin
      system(Pacwiz.bin_path, "version", out: File::NULL, err: File::NULL)
    rescue SystemCallError
      false
    end
    skip "pacwiz program not found" unless found
    @home = Dir.mktmpdir
    ENV["PACWIZ_HOME"] = @home
  end

  def teardown
    FileUtils.rm_rf(@home) if @home
  end

  def test_tools
    Pacwiz::Client.open do |j|
      assert_equal %w[find help run names db licenses vulns skill updates repos remember permission], j.tools
      r = j.run("cat(6 * 7)")
      assert_equal ["42", false], [r.text, r.error?]
      e = j.run("stop('boom')")
      assert e.error?
      assert_includes e.text, "boom"
      assert j.install("x").error?
      assert_equal %(é ✓ "q" \\), j.run(%q{cat('é ✓ "q" \\\\ \\n')}).text
    end
  end

  def test_aye_mock
    f = File.join(@home, "mock.json")
    File.write(f, JSON.generate([{ calls: [{ name: "run", args: { code: "cat(1)" } }] }, { text: "done" }]))
    ENV["PACWIZ_MOCK"] = f
    a = Pacwiz.aye("x", model: "mock")
    assert_equal ["done", 2], [a.answer, a.steps]
  end
end
