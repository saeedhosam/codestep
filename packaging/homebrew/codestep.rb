class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.12"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.12/codestep-v0.1.12-aarch64-macos.tar.gz"
      sha256 "433f524d6c9f7faefced5f66512d69ed22b8afa5107980ba76db6f09b0208355"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.12/codestep-v0.1.12-x86_64-linux.tar.gz"
      sha256 "90682e2b882dc7ee444a83dee8c2f4f838a2521a958c9b7609c8e52d029e0670"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
