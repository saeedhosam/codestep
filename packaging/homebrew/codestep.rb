class Codestep < Formula
  desc "Interactive GPU-accelerated coding courses built with Rust and GPUI (pre-alpha)"
  homepage "https://github.com/saeedhosam/codestep"
  version "0.1.8"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.8/codestep-v0.1.8-aarch64-macos.tar.gz"
      sha256 "8a453df6f1a3a43ea512e89d82463f0139089bfd359aecf97aff11e46c528872"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/saeedhosam/codestep/releases/download/v0.1.8/codestep-v0.1.8-x86_64-linux.tar.gz"
      sha256 "c94339bb7ecbdab1bb13566086aab553f861f1ebdd30860536e4772eae878317"
    end
  end

  def install
    bin.install "codestep"
  end

  test do
    assert_predicate bin/"codestep", :executable?
  end
end
