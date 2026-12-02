class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.5"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.5/codestep-studio-v0.1.5-aarch64-macos.tar.gz"
      sha256 "974150a8f2e7c2aaf0223e74998072f7af06e5b1b92426fcf08fb7d891f9595e"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.5/codestep-studio-v0.1.5-x86_64-linux.tar.gz"
      sha256 "87fe4dfb18bfb5a17f2d172cc3a06b8b28a624f2904b2b595475523aced3e412"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
