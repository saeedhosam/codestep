class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.6"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.6/codestep-studio-v0.1.6-aarch64-macos.tar.gz"
      sha256 "0d5b30c949ff339bd12923df49e51be3ebd7f9828bb50c0e23be19b6f6758d39"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.6/codestep-studio-v0.1.6-x86_64-linux.tar.gz"
      sha256 "0b0fb225cc1397052cc79d2f71438e0077f7db598ad06a7aaf80631e6bced36d"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
