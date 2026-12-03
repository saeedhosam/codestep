class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.7"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-studio-v0.1.7-aarch64-macos.tar.gz"
      sha256 "df0697ae70269ca05f22753f6de1aae9820b785fc2aa3b7b10faa58fe3da80c5"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-studio-v0.1.7-x86_64-linux.tar.gz"
      sha256 "fc51d35765d304928f21a3e73494f54750e9c934b56e96bc312af718d81042c1"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
