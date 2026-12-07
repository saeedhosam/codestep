class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.11"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.11/codestep-v0.1.11-aarch64-macos.tar.gz"
      sha256 "3956f33ee07514e28ae7d8c436fd81852055c82eec23db5229fb5bdeeaf1fb91"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.11/codestep-v0.1.11-x86_64-linux.tar.gz"
      sha256 "f2fa1e56fa3e8280caff46b3dbaaa08e6b14c5a5ff0ecedac960adae831ebe27"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
