"""Smoke tests for bundle tooling."""

from pathlib import Path


def test_validate_manifest_script_exists():
    p = Path(__file__).resolve().parents[1] / "bundle" / "validate_manifest.py"
    assert p.is_file()


def test_gen_module_importable():
    import bundle.gen as gen  # noqa: F401
