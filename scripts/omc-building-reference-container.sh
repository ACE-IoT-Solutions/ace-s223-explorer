#!/bin/sh
# Official stable compiler for building references; no app server or shared service.
set -eu
oracle_root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
case "$(uname -m)" in
  arm64|aarch64) oracle_image=docker.io/openmodelica/openmodelica@sha256:a7f9f5f747a6a2ee98bbace787a6946e03d61282fee8ac1058ee71adce05b89d ;;
  x86_64) oracle_image=docker.io/openmodelica/openmodelica@sha256:1fa776fd2f03cdcfc03db6f6ac69888dd48c8eca442034495b178dc73b96dc40 ;;
  *) echo 'Unsupported compiler-container architecture' >&2; exit 1 ;;
esac
case "$PWD" in "$oracle_root"|"$oracle_root"/*) ;; *) echo 'Run the building oracle from within this checkout' >&2; exit 1 ;; esac
if [ "$PWD" = "$oracle_root" ]; then
  exec "${S223_CONTAINER_ENGINE:-podman}" run --rm --network=none --entrypoint omc --mount "type=bind,source=$oracle_root,target=$oracle_root,readonly" -w "$PWD" "$oracle_image" "$@"
fi
exec "${S223_CONTAINER_ENGINE:-podman}" run --rm --network=none --entrypoint omc --mount "type=bind,source=$oracle_root,target=$oracle_root,readonly" --mount "type=bind,source=$PWD,target=$PWD" -w "$PWD" "$oracle_image" "$@"
