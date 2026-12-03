class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.6"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.6/codestep-v0.1.6-aarch64-macos.tar.gz"
      sha256 "15227f8260edce40e83f59ab33d2a8f74bcbe489d42512996fa5832b52690142"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.6/codestep-v0.1.6-x86_64-linux.tar.gz"
      sha256 "1ddc494dec22c197052b45cd3f1e14dae5d0d6197e0b648ad09f4056ad28658c"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
