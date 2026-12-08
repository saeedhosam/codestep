class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.14"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.14/codestep-v0.1.14-aarch64-macos.tar.gz"
      sha256 "a91adc64ef0bfd414f0d7614b8aafcf3381f159578584346e4b7193f1f34e0ca"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.14/codestep-v0.1.14-x86_64-linux.tar.gz"
      sha256 "c6c100d67329ef0b5253d284a84a5b80bfbdfd621f1200de0946559676a2fca2"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
