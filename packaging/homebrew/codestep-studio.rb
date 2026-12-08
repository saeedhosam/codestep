class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.13"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.13/codestep-studio-v0.1.13-aarch64-macos.tar.gz"
      sha256 "a513fe65ffc2b4e06a70c9248a3d9f7691e8988bf2e1a8ed0c232b45a127f871"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.13/codestep-studio-v0.1.13-x86_64-linux.tar.gz"
      sha256 "a89b78dde718d06c9de3af106b3b69388d7b40e408bc18524879a3ded46f70d0"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
