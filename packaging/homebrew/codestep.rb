class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.4"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.4/codestep-v0.1.4-aarch64-macos.tar.gz"
      sha256 "b8fb9d233133bbffb92edaaa5ab0f25eff8ef1383647c6481cb59526ba09bcae"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.4/codestep-v0.1.4-x86_64-linux.tar.gz"
      sha256 "e27ebe8af5960f87808335fcea333ef1614ca238a06923f1ac16fb1d2dc332d6"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
