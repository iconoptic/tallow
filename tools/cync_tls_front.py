#!/usr/bin/env python3
"""TLS front for the Cync stand-in cloud.

A Cync Direct Connect bulb dials its vendor's cloud over TLS 1.2 and does not check the
certificate. On the isolated network that name resolves to this host. This terminates
that TLS on the AP address and pipes the plain bytes to the stand-in cloud inside
`tallowd panel` (host/tallowd/src/panel/cync_cloud.rs), which listens on loopback.

Standard library only. It never connects anywhere except the upstream you name, which
must be a loopback address.

Usage:
  cync_tls_front.py --cert C --key K [--listen 10.87.0.1:23779] [--upstream 127.0.0.1:23778]
"""

from __future__ import annotations

import argparse
import asyncio
import ipaddress
import logging
import signal
import ssl
import sys

LOG = logging.getLogger("cync-tls")


def split_addr(text: str) -> tuple[str, int]:
    host, _, port = text.rpartition(":")
    if not host or not port.isdigit():
        raise argparse.ArgumentTypeError(f"{text!r} is not host:port")
    return host, int(port)


def make_context(cert: str, key: str) -> ssl.SSLContext:
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(cert, key)
    context.verify_mode = ssl.CERT_NONE
    return context


async def pipe(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
    try:
        while True:
            data = await reader.read(4096)
            if not data:
                break
            writer.write(data)
            await writer.drain()
    except (ConnectionError, ssl.SSLError, asyncio.CancelledError):
        pass
    finally:
        try:
            writer.close()
        except Exception:  # noqa: BLE001 - closing a dead socket
            pass


def handler(upstream: tuple[str, int]):
    async def handle(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        peer = writer.get_extra_info("peername")
        ssl_object = writer.get_extra_info("ssl_object")
        LOG.info(
            "%s connected: %s %s",
            peer,
            ssl_object.version() if ssl_object else "?",
            ssl_object.cipher()[0] if ssl_object and ssl_object.cipher() else "?",
        )
        try:
            up_reader, up_writer = await asyncio.open_connection(*upstream)
        except OSError as error:
            LOG.warning("upstream %s:%s is down: %s", *upstream, error)
            writer.close()
            return
        down = asyncio.create_task(pipe(reader, up_writer))
        up = asyncio.create_task(pipe(up_reader, writer))
        await asyncio.wait({down, up}, return_when=asyncio.FIRST_COMPLETED)
        for task in (down, up):
            task.cancel()
        LOG.info("%s closed", peer)

    return handle


async def run(listen: tuple[str, int], upstream: tuple[str, int], context: ssl.SSLContext) -> None:
    server = await asyncio.start_server(handler(upstream), *listen, ssl=context)

    def log_handshake_error(loop, ctx):  # noqa: ANN001
        # A failed handshake is the most useful thing to see on first contact.
        error = ctx.get("exception")
        LOG.warning("%s: %s", ctx.get("message", "error"), error if error else "")

    asyncio.get_running_loop().set_exception_handler(log_handshake_error)
    LOG.info("listening on %s:%s, forwarding to %s:%s", *listen, *upstream)
    stop = asyncio.Event()
    for name in (signal.SIGINT, signal.SIGTERM):
        asyncio.get_running_loop().add_signal_handler(name, stop.set)
    async with server:
        await stop.wait()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--cert", required=True)
    parser.add_argument("--key", required=True)
    parser.add_argument("--listen", type=split_addr, default=("10.87.0.1", 23779))
    parser.add_argument("--upstream", type=split_addr, default=("127.0.0.1", 23778))
    args = parser.parse_args(argv)
    if not ipaddress.ip_address(args.upstream[0]).is_loopback:
        print("the upstream must be a loopback address", file=sys.stderr)
        return 2
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(message)s")
    asyncio.run(run(args.listen, args.upstream, make_context(args.cert, args.key)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
