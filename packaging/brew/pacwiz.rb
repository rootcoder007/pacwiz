class Pacwiz < Formula
  desc "AI package manager and research agent"
  homepage "https://pacwiz.crimlab.dev"
  url "https://github.com/rootcoder007/pacwiz/releases/download/v0.1.0/pacwiz-0.1.0.tar.gz"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "core")
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pacwiz version")
    assert_match "42", shell_output("#{bin}/pacwiz call run '{\"lang\":\"python\",\"code\":\"print(6*7)\"}'")
  end
end
