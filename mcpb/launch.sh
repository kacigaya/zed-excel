#!/bin/sh
dir=$(dirname "$0")
case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) target=aarch64-apple-darwin ;;
  Darwin-*) target=x86_64-apple-darwin ;;
  Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-gnu ;;
  Linux-x86_64) target=x86_64-unknown-linux-gnu ;;
  *) echo "zed-excel-server: unsupported platform $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac
exec "$dir/$target/zed-excel-server" "$@"
