class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.14"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.14/codestep-studio-v0.1.14-aarch64-macos.tar.gz"
      sha256 "1efb27daa6756d4cd63316a4d1f1c58a6a167a7f8bd3963e73e27af9d87dd12b"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.14/codestep-studio-v0.1.14-x86_64-linux.tar.gz"
      sha256 "fc7bb76573b575cd018ee353e1bc7a4304adf735a5ede71c660f7323c25cc8bb"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
