class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.4"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.4/codestep-studio-v0.1.4-aarch64-macos.tar.gz"
      sha256 "8913a4dfebbd9d6c122b9bc96364bf6c04707a864612fdd387dff1cb91510e1d"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.4/codestep-studio-v0.1.4-x86_64-linux.tar.gz"
      sha256 "0e3f1569567ca78291a6299b6b6e99ebaa033d88f245cf8538eefde0012b4967"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
