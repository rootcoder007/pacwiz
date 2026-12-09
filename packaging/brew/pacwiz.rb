class Pacwiz < Formula
  desc "AI package manager and research agent"
  homepage "https://pacwiz.crimlab.dev"
  url "https://github.com/rootcoder007/pacwiz/releases/download/v0.1.0/pacwiz-0.1.0.tar.gz"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"
  license any_of: ["Apache-2.0", "BSD-3-Clause", "MIT"]

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "core")
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pacwiz version")
    # code runs in pacwiz's Seatbelt sandbox, which cannot start inside the test's own sandbox
    assert_match "pacwiz aye", shell_output("#{bin}/pacwiz help")
  end
end
