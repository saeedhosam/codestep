class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.3"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.3/codestep-v0.1.3-aarch64-macos.tar.gz"
      sha256 "b602d8787bb9c32628c19da83cb75dbf10c40f0486d1d79a8df31348be72b083"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.3/codestep-v0.1.3-x86_64-linux.tar.gz"
      sha256 "e951a2ad36fbf4ee2e7979e22f14ebb49eb30b47aa7059e0f25682fd97dd1590"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
