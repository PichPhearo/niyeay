"""Starts the service: python -m niyeay_voice --model FOLDER"""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from .model_files import SOURCE, ModelDamaged, ModelMissing, check_contents
from .protocol import NobodyListens
from .service import Service

if TYPE_CHECKING:
    from .transcriber import SpeechModel


def main() -> int:
    parser = argparse.ArgumentParser(prog="niyeay_voice", description=__doc__)
    parser.add_argument("--model", type=Path, required=True, help="folder with the model files")
    parser.add_argument("--check", action="store_true", help="only check the model files")
    options = parser.parse_args()
    if options.check:
        return _check(options.model)

    def load_model() -> SpeechModel:
        # Loading ONNX Runtime takes time and memory, so it waits for the first use.
        from .model import KramaModel

        return KramaModel(options.model)

    # Only answers may reach Niyeay. Anything a library prints goes to the error output.
    answers = os.fdopen(os.dup(sys.stdout.fileno()), "wb")
    os.dup2(sys.stderr.fileno(), sys.stdout.fileno())
    try:
        return Service(sys.stdin.buffer, answers, load_model).run()
    except (NobodyListens, KeyboardInterrupt):
        # A normal exit would try to send the unsent answer once more.
        os._exit(0)


def _check(folder: Path) -> int:
    try:
        check_contents(folder)
    except (ModelMissing, ModelDamaged) as error:
        print(f"{error}. The files come from {SOURCE}", file=sys.stderr)
        return 1
    print("The model files are complete.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
