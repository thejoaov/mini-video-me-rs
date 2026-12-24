#!/usr/bin/env bash
# Works out and writes the version of a release.
#
#   version.sh next [patch|minor|major]   prints the version after the latest tag
#   version.sh set <version>              writes it to Cargo.toml and the lockfiles
set -euo pipefail
cd "$(dirname "$0")/../.."

fail() {
  echo "$1" >&2
  exit 1
}

next() {
  local latest major minor patch
  latest=$(git tag --list 'v*' --sort=-version:refname | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | sed -n 1p || true)
  if [[ -z $latest ]]; then
    # Nothing released yet: the first release is the version already in Cargo.toml.
    sed -nE 's/^version = "(.*)"/\1/p' Cargo.toml
    return
  fi
  IFS=. read -r major minor patch <<<"${latest#v}"
  case $1 in
    patch) echo "$major.$minor.$((patch + 1))" ;;
    minor) echo "$major.$((minor + 1)).0" ;;
    major) echo "$((major + 1)).0.0" ;;
    *) fail "Unknown increment: $1" ;;
  esac
}

set_version() {
  [[ $1 =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "Not a version like 1.2.3: $1"
  VERSION=$1 perl -pi -e 's/^version = "[^"]*"/version = "$ENV{VERSION}"/' Cargo.toml
  VERSION=$1 perl -0pi -e 's/(name = "mini-video-me-(?:core|rs|ui)"\r?\nversion = ")[^"]*/$1$ENV{VERSION}/g' \
    Cargo.lock parity/port/Cargo.lock
}

case ${1-} in
  next) next "${2:-patch}" ;;
  set) set_version "${2-}" ;;
  *) fail "Usage: version.sh next [patch|minor|major] | set <version>" ;;
esac
