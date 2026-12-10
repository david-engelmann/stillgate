class Stillgate < Formula
  desc "Reconcile required branch-protection checks and rulesets against workflow definitions and actual CI run history"
  homepage "https://david-engelmann.github.io/stillgate/"
  version "0.28.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "stillgate"
  end

  test do
    assert_match "stillgate #{version}", shell_output("#{bin}/stillgate --version")
  end
end
