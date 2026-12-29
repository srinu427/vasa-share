import logging
import socket

HOST = "0.0.0.0"
PORT = 5006

logging.basicConfig(level="INFO")
logger = logging.getLogger(__name__)


with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
    sock.bind((HOST, PORT))
    sock.sendto(b"WHOAMI", ("16.4.42.43", 5005))
    data = sock.recv(1500)
    print(f"Response: {data}")
