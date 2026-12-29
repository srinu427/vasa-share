import logging
import socket

HOST = "0.0.0.0"
PORT = 5005

logging.basicConfig(level="INFO")
logger = logging.getLogger(__name__)


with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
    sock.bind((HOST, PORT))
    print(f"UDP server listening on {HOST}:{PORT}")

    while True:
        data, addr = sock.recvfrom(1500)
        logger.info(f"Received from {addr}: {data.decode('utf-8')}")
        sock.sendto(f"{addr}".encode(), addr)
