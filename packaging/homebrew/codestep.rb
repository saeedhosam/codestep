class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.13"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.13/codestep-v0.1.13-aarch64-macos.tar.gz"
      sha256 "3494d246b4d07602c4479894aa08c678fcc5b4898313037abce867f1a3075367"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.13/codestep-v0.1.13-x86_64-linux.tar.gz"
      sha256 "cb4c6933aae7bedcdb05caacb1a47164970f0d8ba4cdf5289d8d4eb910ecbf4b"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
