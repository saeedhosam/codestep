class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.0/codestep-v0.1.0-aarch64-macos.tar.gz"
      sha256 "a186f7b5b19637417db4cb23c434278701cb3c0b2607f444042168ec3d02842f"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.0/codestep-v0.1.0-x86_64-linux.tar.gz"
      sha256 "3bfa0f00f9afd97162720122b49b04be8a3defd64d99a43e9b74db5af126d23f"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
