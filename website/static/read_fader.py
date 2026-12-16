"""Read one input fader over UDP. No third-party dependencies or writes."""
import argparse
import ipaddress
import math
import socket
import struct
import time


def osc_string(text):
    encoded = text.encode('ascii') + b'\0'
    return encoded + b'\0' * (-len(encoded) % 4)


def query(surface, channel):
    if not 1 <= channel <= 60:
        raise ValueError('expected input 1 through 60')
    path = {'pad': f'/Input_Channels/{channel}/fader',
            'gp': f'/channel/{channel}/fader',
            'companion': f'/channel/{channel}/input/fader'}[surface]
    return path, osc_string(path + ('/?' if surface == 'pad' else '')) + osc_string(',')


def report(data, path):
    prefix = osc_string(path) + osc_string(',f')
    if len(data) != len(prefix) + 4 or not data.startswith(prefix):
        return None
    value = struct.unpack('>f', data[-4:])[0]
    return value if math.isfinite(value) else None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('surface', choices=['gp', 'companion', 'pad'])
    parser.add_argument('host', type=ipaddress.IPv4Address)
    parser.add_argument('desk_port', type=int)
    parser.add_argument('listen_port', type=int)
    parser.add_argument('input', type=int)
    args = parser.parse_args()
    if not all(1 <= p <= 65535 for p in (args.desk_port, args.listen_port)):
        parser.error('ports must be between 1 and 65535')
    path, packet = query(args.surface, args.input)
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        sock.bind(('', args.listen_port))
        sock.sendto(packet, (str(args.host), args.desk_port))
        deadline = time.monotonic() + 3
        while True:
            left = deadline - time.monotonic()
            if left <= 0:
                break
            sock.settimeout(left)
            try:
                data, peer = sock.recvfrom(65535)
            except socket.timeout:
                break
            if peer[0] != str(args.host):
                continue
            value = report(data, path)
            if value is not None:
                print(path, value, '(raw float)')
                return
    raise SystemExit('No matching standalone float report within three seconds')


if __name__ == '__main__':
    main()
