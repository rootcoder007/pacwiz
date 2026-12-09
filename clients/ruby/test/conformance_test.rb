# frozen_string_literal: true

# Conformance checks shared by every client. Run: ruby -Ilib test/conformance_test.rb
require "minitest/autorun"
require "json"
require "tmpdir"
require "fileutils"
require "pacwiz"

class ConformanceTest < Minitest::Test
  def setup
    skip "pacwiz program not found" unless system(Pacwiz.bin_path, "version", out: File::NULL, err: File::NULL)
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
