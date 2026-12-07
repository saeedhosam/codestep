class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.10"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-v0.1.10-aarch64-macos.tar.gz"
      sha256 "3327a7279f5f67af84f3ca257e155018def85503ad90a0eac24a6818b4d69d12"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-v0.1.10-x86_64-linux.tar.gz"
      sha256 "1a7221faf197c20358bc936ec556f12624c73a8853ddee3d14868780dda391fc"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
