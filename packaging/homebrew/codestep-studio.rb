class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.8"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.8/codestep-studio-v0.1.8-aarch64-macos.tar.gz"
      sha256 "3800fdaed265ca5a77737ac0b28f3a46af7583537c14c88a7d5d2a7f597ca64a"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.8/codestep-studio-v0.1.8-x86_64-linux.tar.gz"
      sha256 "08bdb471619e6215b3b12c73e9a4de8f84b3137c15e14cc16d430183c14b28aa"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
