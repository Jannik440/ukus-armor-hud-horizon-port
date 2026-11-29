#!/usr/bin/env python3
"""Delay client writes to a local LAN test host and print the local relay port."""

import argparse
import asyncio


async def relay(source, destination, delay):
    try:
        while data := await source.read(65536):
            if delay:
                await asyncio.sleep(delay)
            destination.write(data)
            await destination.drain()
    except ConnectionError:
        pass
    finally:
        destination.close()


async def serve(port, delay):
    async def connection(reader, writer):
        try:
            host_reader, host_writer = await asyncio.open_connection("127.0.0.1", port)
        except OSError:
            writer.close()
            return
        await asyncio.gather(
            relay(reader, host_writer, delay),
            relay(host_reader, writer, 0.0),
        )

    async with await asyncio.start_server(connection, "127.0.0.1", 0) as server:
        print(server.sockets[0].getsockname()[1], flush=True)
        await server.serve_forever()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host_port", type=int)
    parser.add_argument("--delay-ms", type=int, default=160)
    args = parser.parse_args()
    if not (1 <= args.host_port <= 65535 and args.delay_ms >= 0):
        parser.error("Supply an open localhost host port and a nonnegative delay.")
    asyncio.run(serve(args.host_port, args.delay_ms / 1000.0))


if __name__ == "__main__":
    main()
