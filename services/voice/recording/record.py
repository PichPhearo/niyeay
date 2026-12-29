"""Records sentences for testing voice typing.

    python recording/record.py --speaker me

Opens a page in the browser that shows one sentence after the other. The
recordings stay on this computer, in data/local/voice, which Git ignores. Only
the Python standard library is needed.
"""

from __future__ import annotations

import argparse
import io
import json
import re
import sys
import wave
import webbrowser
from http import HTTPStatus
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
RECORDINGS = HERE.parents[2] / "data/local/voice"
SAMPLE_RATE = 16_000
LARGEST_BYTES = 60 * SAMPLE_RATE * 2


def read_sentences(file: Path) -> list[dict[str, str]]:
    lines = file.read_text(encoding="utf-8").splitlines()
    rows = [line.split("\t", 1) for line in lines if line and not line.startswith("#")]
    return [{"kind": kind, "text": text} for kind, text in rows]


class Recordings:
    """The recordings of one person: 01.wav with the sound, 01.txt with the words."""

    def __init__(self, folder: Path, sentences: list[dict[str, str]]) -> None:
        self._folder = folder
        self._sentences = sentences

    def list(self) -> list[dict[str, object]]:
        return [
            {**sentence, "text": self._text(number) or sentence["text"], "done": self._sound(number).exists()}
            for number, sentence in enumerate(self._sentences, 1)
        ]

    def save(self, number: int, text: str, sound: bytes) -> None:
        if not 1 <= number <= len(self._sentences) or not text.strip() or len(sound) % 2:
            raise ValueError("this recording cannot be saved")
        self._folder.mkdir(parents=True, exist_ok=True)
        buffer = io.BytesIO()
        with wave.open(buffer, "wb") as file:
            file.setnchannels(1)
            file.setsampwidth(2)
            file.setframerate(SAMPLE_RATE)
            file.writeframes(sound)
        self._sound(number).write_bytes(buffer.getvalue())
        self._sound(number).with_suffix(".txt").write_text(f"{text.strip()}\n", encoding="utf-8")

    def _sound(self, number: int) -> Path:
        return self._folder / f"{number:02}.wav"

    def _text(self, number: int) -> str | None:
        file = self._sound(number).with_suffix(".txt")
        return file.read_text(encoding="utf-8").strip() if file.exists() else None


def handler(recordings: Recordings) -> type[BaseHTTPRequestHandler]:
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            if not self._is_ours():
                self._answer(HTTPStatus.FORBIDDEN)
            elif self.path == "/":
                self._answer(HTTPStatus.OK, (HERE / "page.html").read_bytes(), "text/html")
            elif self.path == "/sentences":
                self._answer(HTTPStatus.OK, json.dumps(recordings.list()).encode(), "application/json")
            else:
                self._answer(HTTPStatus.NOT_FOUND)

        def do_POST(self) -> None:
            size = int(self.headers.get("Content-Length") or 0)
            # Other web pages must not be able to write files here.
            if not self._is_ours() or self.headers.get("Origin") != self._address():
                self._answer(HTTPStatus.FORBIDDEN)
                return
            if not 0 < size <= LARGEST_BYTES + 10_000:
                self._answer(HTTPStatus.REQUEST_ENTITY_TOO_LARGE)
                return
            # The first line says which sentence it is, the rest is the sound.
            head, _, sound = self.rfile.read(size).partition(b"\n")
            try:
                about = json.loads(head)
                recordings.save(int(about["number"]), str(about["text"]), sound)
            except (ValueError, KeyError, TypeError):
                self._answer(HTTPStatus.BAD_REQUEST)
                return
            self._answer(HTTPStatus.NO_CONTENT)

        def _address(self) -> str:
            return f"http://localhost:{self.server.server_address[1]}"

        def _is_ours(self) -> bool:
            return f"http://{self.headers.get('Host')}" == self._address()

        def _answer(self, status: HTTPStatus, body: bytes = b"", kind: str = "text/plain") -> None:
            self.send_response(status)
            self.send_header("Content-Type", f"{kind}; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_: object) -> None:
            pass

    return Handler


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    parser.add_argument("--speaker", default="me", help="a short name for the person who speaks")
    parser.add_argument("--no-browser", action="store_true", help="only print the address")
    options = parser.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9-]{1,30}", options.speaker):
        print("Use only letters, digits and - for the speaker.")
        return 1
    folder = RECORDINGS / options.speaker
    recordings = Recordings(folder, read_sentences(HERE / "sentences.tsv"))
    server = ThreadingHTTPServer(("localhost", 0), handler(recordings))
    address = f"http://localhost:{server.server_address[1]}"
    print(f"Record at {address}\nSaved to {folder}\nPress Ctrl+C here when you are done.", flush=True)
    if not options.no_browser:
        webbrowser.open(address)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("Done.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
