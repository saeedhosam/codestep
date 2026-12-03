class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.7"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-v0.1.7-aarch64-macos.tar.gz"
      sha256 "4c54394ac4d2c0e120daccfdc7f147d46c1dfecf314c5af5dfc938c12b5da5aa"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-v0.1.7-x86_64-linux.tar.gz"
      sha256 "4aaf34ee188df002ec4673302cc6fd8895bf7db4de7b8ac1a2295eace12ddb6b"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
