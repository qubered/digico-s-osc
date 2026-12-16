"""Exercise the shipped reader using an isolated local UDP responder."""
import socket
import subprocess
import struct
import sys

for surface, address in [('gp', '/channel/2/fader'),
                         ('companion', '/channel/2/input/fader'),
                         ('pad', '/Input_Channels/2/fader')]:
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as desk:
        desk.bind(('127.0.0.1', 0))
        desk.settimeout(5)
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as reserve:
            reserve.bind(('127.0.0.1', 0))
            local_port = reserve.getsockname()[1]
        with subprocess.Popen([sys.executable, 'build/read_fader.py', surface,
                               '127.0.0.1', str(desk.getsockname()[1]),
                               str(local_port), '2'], stdout=subprocess.PIPE) as client:
            data, peer = desk.recvfrom(1024)
            expected = (address + ('/?' if surface == 'pad' else '')).encode()
            assert data == expected.ljust((len(expected)//4+1)*4, b'\0') + b',\0\0\0'
            prefix = address.encode().ljust((len(address)//4+1)*4, b'\0') + b',f\0\0'
            for val in (float('nan'), -12.5):
                desk.sendto(prefix + struct.pack('>f', val), peer)
            out, _ = client.communicate(timeout=5)
            assert client.returncode == 0 and b'-12.5' in out
print('UDP loopback passed for GP, Companion and Pad.')
