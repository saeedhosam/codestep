class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.5"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.5/codestep-v0.1.5-aarch64-macos.tar.gz"
      sha256 "84e0a2eb2c9080a969caed619e600c0dfa4cb8b64f9bc727a5f56c1812d759b5"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.5/codestep-v0.1.5-x86_64-linux.tar.gz"
      sha256 "e5719800f62b5f0ab83356c45777e740c3c8ed6d89239f1efcbe5e64958a7ec5"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
