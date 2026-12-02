# Offline klippy for tools/printer.sh validate.
#
# Tag: tallow-klipper-validate:<first 12 hex digits of KLIPPER_COMMIT>.
# podman build needs the network the first time. Later runs reuse the image.
#
# Base: linux/amd64 debian:bookworm-slim, inspected 2026-11-18.
# cffi and markupsafe in scripts/klippy-requirements.txt build from source,
# so python3-dev, libffi-dev, make, and libc6-dev sit next to git, gcc,
# and python3-venv. ca-certificates is there so the clone can use https.

FROM docker.io/library/debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates \
      git \
      gcc \
      libc6-dev \
      make \
      python3 \
      python3-venv \
      python3-dev \
      libffi-dev \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /opt/klipper

ARG KLIPPER_COMMIT
RUN test -n "$KLIPPER_COMMIT" \
 && git init \
 && git remote add origin https://github.com/Klipper3d/klipper \
 && git fetch --depth 1 origin "$KLIPPER_COMMIT" \
 && git checkout --detach FETCH_HEAD \
 && test "$(git rev-parse HEAD)" = "$KLIPPER_COMMIT"

RUN python3 -m venv /opt/venv
ENV PATH="/opt/venv/bin:${PATH}"
RUN pip install --no-cache-dir -r scripts/klippy-requirements.txt \
 && python -c 'import sys; sys.path.insert(0,"klippy"); import chelper; chelper.get_ffi()'
