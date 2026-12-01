class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.3"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.3/codestep-studio-v0.1.3-aarch64-macos.tar.gz"
      sha256 "9c85ee7b26d813ba5d4eb3c03bf4792718c9d3f6aae5b1a446da351c8c1c9446"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.3/codestep-studio-v0.1.3-x86_64-linux.tar.gz"
      sha256 "060836631362fe8770e9d5d4c1d75688d2e06c327540f429d2477e69beb11aaa"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
