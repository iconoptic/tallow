"""The Cync TLS front: a TLS 1.2 client with no certificate check, as the bulb is,
reaches a plain upstream through it. Uses the openssl CLI to make a throwaway cert."""

from __future__ import annotations

import asyncio
import importlib.util
import shutil
import ssl
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("cync_tls_front", ROOT / "tools" / "cync_tls_front.py")
front = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(front)


@unittest.skipUnless(shutil.which("openssl"), "needs the openssl CLI")
class TlsFront(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.cert = Path(self.tmp.name) / "cert.pem"
        self.key = Path(self.tmp.name) / "key.pem"
        subprocess.run(
            [
                "openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2",
                "-subj", "/CN=cm.gelighting.com", "-keyout", str(self.key), "-out", str(self.cert),
            ],
            check=True,
            capture_output=True,
        )

    def test_a_client_that_trusts_nothing_reaches_the_upstream(self) -> None:
        async def scenario() -> bytes:
            async def upstream(reader, writer):
                data = await reader.read(5)
                writer.write(b"ack:" + data)
                await writer.drain()
                writer.close()

            plain = await asyncio.start_server(upstream, "127.0.0.1", 0)
            up_port = plain.sockets[0].getsockname()[1]
            context = front.make_context(str(self.cert), str(self.key))
            tls = await asyncio.start_server(
                front.handler(("127.0.0.1", up_port)), "127.0.0.1", 0, ssl=context
            )
            tls_port = tls.sockets[0].getsockname()[1]
            client = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
            client.check_hostname = False
            client.verify_mode = ssl.CERT_NONE
            client.maximum_version = ssl.TLSVersion.TLSv1_2
            reader, writer = await asyncio.open_connection("127.0.0.1", tls_port, ssl=client)
            self.assertEqual(writer.get_extra_info("ssl_object").version(), "TLSv1.2")
            writer.write(b"\x23\x00\x00\x00\x1a"[:5])
            await writer.drain()
            reply = await asyncio.wait_for(reader.read(100), 5)
            writer.close()
            tls.close()
            plain.close()
            return reply

        self.assertEqual(asyncio.run(scenario()), b"ack:\x23\x00\x00\x00\x1a")

    def test_an_upstream_that_is_not_loopback_is_refused(self) -> None:
        self.assertEqual(
            front.main(["--cert", "x", "--key", "y", "--upstream", "192.168.86.3:1"]), 2
        )

    def test_a_listen_address_must_be_host_and_port(self) -> None:
        with self.assertRaises(Exception):
            front.split_addr("nonsense")


if __name__ == "__main__":
    unittest.main()
