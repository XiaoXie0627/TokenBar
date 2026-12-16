"""Check a clean TokenBar deb release directory and generate its update metadata."""
import base64
import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def prepare(dist, public_key):
    version = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text())["version"]
    notes = (ROOT / f"release-notes/v{version}.md").read_text().strip()
    deb = dist / f"TokenBar_{version}_amd64.deb"
    signature = deb.with_suffix(".deb.sig")
    allowed = {deb, signature, dist / "latest.json", dist / "SHA256SUMS.txt"}
    if not notes or not deb.is_file() or set(dist.iterdir()) - allowed:
        raise ValueError("Expected one matching TokenBar deb and nonempty release notes")
    if bool(public_key) != signature.exists():
        raise ValueError("The public key and package signature must be supplied together")
    files = [deb]
    manifest = dist / "latest.json"
    if public_key:
        encoded = signature.read_text().strip()
        with tempfile.TemporaryDirectory() as tmp:
            key_path, sig_path = Path(tmp) / "pub", Path(tmp) / "sig"
            key_path.write_bytes(base64.b64decode(public_key, validate=True))
            sig_path.write_bytes(base64.b64decode(encoded, validate=True))
            subprocess.run(["minisign", "-V", "-m", deb, "-p", key_path, "-x", sig_path], check=True)
            if f"version:{version}" not in sig_path.read_text().splitlines()[2].split("\t"):
                raise ValueError("Signature does not contain the release version")
        url = f"https://github.com/XiaoXie0627/TokenBar/releases/download/v{version}/{deb.name}"
        metadata = {
            "version": version,
            "notes": notes,
            "pub_date": datetime.datetime.now(datetime.timezone.utc).isoformat(),
            "platforms": {"linux-x86_64-deb": {"url": url, "signature": encoded}},
        }
        manifest.write_text(json.dumps(metadata, ensure_ascii=False, indent=2) + "\n")
        files.extend([signature, manifest])
    elif manifest.exists():
        raise ValueError("Refusing to publish a stale update manifest")
    checksums = [f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n" for path in files]
    (dist / "SHA256SUMS.txt").write_text("".join(checksums))


if __name__ == "__main__":
    prepare(ROOT / "dist", os.environ.get("TOKENBAR_UPDATER_PUBKEY", "").strip())
