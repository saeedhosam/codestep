class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.10"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-studio-v0.1.10-aarch64-macos.tar.gz"
      sha256 "347428a23518c8d4282f8a52d695adc940f847ab6e35fe27e4bec3493deebc40"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-studio-v0.1.10-x86_64-linux.tar.gz"
      sha256 "8d2fc0cd24aead3f677a0cc06a87b19eab1b07505ec3c97eac827835bf10828e"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
