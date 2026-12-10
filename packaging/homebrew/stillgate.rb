class Stillgate < Formula
  desc "Reconcile required branch-protection checks and rulesets against workflow definitions and actual CI run history"
  homepage "https://david-engelmann.github.io/stillgate/"
  version "0.28.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-aarch64-apple-darwin.tar.gz"
      sha256 "58d5009d02d5f40542ce501d6148109162bd086b589f6310093013bf9d0f41b7"
    end

    on_intel do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-x86_64-apple-darwin.tar.gz"
      sha256 "c7142f52f1d8c35b068f275716d4d6f5969a7744d8f0aed133bba50aefc3d1c7"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "4215b0d581dbf3d8b3e06f954b1bc50945700be0272a485dd478520b8024c930"
    end

    on_intel do
      url "https://github.com/david-engelmann/stillgate/releases/download/v0.28.0/stillgate-v0.28.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "c5b7fb6565f1f6a50e0f433ec372bbaef490ca53f74f71374dd604eea26f1c15"
    end
  end

  def install
    bin.install "stillgate"
  end

  test do
    assert_match "stillgate #{version}", shell_output("#{bin}/stillgate --version")
  end
end
