cask "mini-video-me-rs" do
  version "{{version}}"
  sha256 "{{sha256}}"

  url "https://github.com/thejoaov/mini-video-me-rs/releases/download/v#{version}/Mini-Video-Me-RS-macOS-universal.zip"
  name "Mini Video Me RS"
  desc "Small webcam player for recordings, a Rust port of Mayk Brito's Mini Video Me"
  homepage "https://github.com/thejoaov/mini-video-me-rs"

  depends_on macos: :big_sur

  app "Mini Video Me RS.app"

  uninstall quit: "com.thejoaov.mini-video-me-rs"

  # The preferences stay: they are the same file the original app uses.
  zap trash: [
    "~/Library/Caches/com.thejoaov.mini-video-me-rs",
    "~/Library/Preferences/com.thejoaov.mini-video-me-rs.plist",
    "~/Library/WebKit/com.thejoaov.mini-video-me-rs",
  ]
end
