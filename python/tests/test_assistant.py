"""Given the package, check that it holds the assistant descriptions of the repository."""

import importlib.resources
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_assistant_json_is_in_the_package() -> None:
    """Given the package, when assistant.json is opened, then it equals docs/assistant/functions.json."""
    text = (importlib.resources.files("pyrmathfluidparticles") / "assistant.json").read_text(
        encoding="utf-8"
    )
    assert text == (ROOT / "docs/assistant/functions.json").read_text(encoding="utf-8")
    data = json.loads(text)
    assert data["library"] == "ricemath-fluid-particles"
    assert [e["function"] for e in data["functions"]] == sorted(e["function"] for e in data["functions"])
