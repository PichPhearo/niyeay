import subprocess
import sys
from pathlib import Path

SRC = Path(__file__).resolve().parents[1] / "src"


def test_import_does_not_load_ai_runtimes() -> None:
    """A fresh interpreter must be able to import the package cheaply."""
    code = (
        "import sys; sys.path.insert(0, sys.argv[1]); import niyeay_voice; "
        "heavy = {'torch', 'transformers', 'onnxruntime'} & set(sys.modules); "
        "sys.exit(f'loaded: {heavy}' if heavy else 0)"
    )
    result = subprocess.run(
        [sys.executable, "-c", code, str(SRC)], capture_output=True, text=True
    )
    assert result.returncode == 0, result.stderr
