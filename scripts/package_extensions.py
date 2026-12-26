"""Stage the pinned default extensions for a clean desktop package."""

import argparse
import hashlib
import json
from pathlib import Path


def unique_keys(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate key in bundle baseline: {key}")
        result[key] = value
    return result


def stage(source, destinations, windows):
    baseline = Path(__file__).with_name("default-extensions.json")
    defaults = json.loads(baseline.read_bytes(), object_pairs_hook=unique_keys)
    if len(defaults) != 2:
        raise ValueError("Expected exactly two default extensions")

    payload = {}
    for ext_id, spec in defaults.items():
        if not ext_id or ext_id in (".", "..") or Path(ext_id).name != ext_id:
            raise ValueError(f"Invalid extension ID: {ext_id}")
        if set(spec["files"]) != {"manifest.json", "main.js"}:
            raise ValueError(f"Unexpected file list for {ext_id}")
        folder = source / ext_id
        if folder.is_symlink() or {p.name for p in folder.iterdir()} != set(spec["files"]):
            raise ValueError(f"Unexpected contents of {folder}")
        for name, expected in spec["files"].items():
            path = folder / name
            if path.is_symlink() or not path.is_file():
                raise ValueError(f"Expected a regular file: {path}")
            data = path.read_bytes()
            if name == "manifest.json":
                manifest = json.loads(data)
                if manifest["id"] != ext_id or manifest["version"] != spec["version"]:
                    raise ValueError(f"Manifest mismatch: {path}")
            # The release baseline uses Windows CRLF. Compare the pinned Unix LF
            # checkout against it in memory while shipping its original bytes.
            reference = data if windows else data.replace(b"\n", b"\r\n")
            if hashlib.sha256(reference).hexdigest() != expected:
                raise ValueError(f"SHA-256 mismatch: {path}")
            payload[Path(ext_id) / name] = data

    if not windows:
        # Preserve the existing Linux/macOS starter order and settings.
        seed = [{"id": key, "enabled": True, "settings": {}} for key in defaults]
        payload[Path("extensions.json")] = (json.dumps(seed) + "\n").encode()

    for dest in destinations:
        dest.mkdir(parents=True, exist_ok=True)
        if dest.is_symlink() or any(dest.iterdir()):
            raise ValueError(f"Expected empty staging directory: {dest}")
        for relative, data in payload.items():
            target = dest / relative
            target.parent.mkdir(exist_ok=True)
            with target.open("xb") as stream:
                stream.write(data)
            if target.read_bytes() != data:
                raise ValueError(f"Staged bytes differ: {target}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--windows", action="store_true")
    parser.add_argument("source", type=Path)
    parser.add_argument("destinations", type=Path, nargs="+")
    args = parser.parse_args()
    stage(args.source, args.destinations, args.windows)
