class CodestepStudio < Formula
  desc "Course authoring studio for CodeStep built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.12"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.12/codestep-studio-v0.1.12-aarch64-macos.tar.gz"
      sha256 "4b04e85a1e53979b328f7c55fcb1af409165c91cb351574b539465d9f3a87d7f"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.12/codestep-studio-v0.1.12-x86_64-linux.tar.gz"
      sha256 "64f12cfcd41085abe71f7ef55393d0e0b53a5399f453b60522afe2621df3eab3"
    end
  end

  def install
    bin.install "codestep-studio"
  end

  test do
    assert_predicate bin/"codestep-studio", :executable?
  end
end
