class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.11"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.11/codestep-studio-v0.1.11-aarch64-macos.tar.gz"
      sha256 "399332d3465196ef1d62095af4aee4d1b933259249df16b471c4068d272de1e4"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.11/codestep-studio-v0.1.11-x86_64-linux.tar.gz"
      sha256 "e6fc17564879fbbb603abbcc4b6f5c2ebfdbe919c460b0c216f1a2786da6548b"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
