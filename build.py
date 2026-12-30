"""Build the Rust extension for this Python interpreter in the repository root."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import sysconfig
import tempfile

ROOT = Path(__file__).resolve().parent


def main():
    if sys.platform != "linux" or sys.implementation.name != "cpython":
        raise SystemExit("Use CPython on Linux to build this extension.")
    if not shutil.which("cargo"):
        raise SystemExit("Install Rust and Cargo from https://rustup.rs/ first.")

    target = ROOT / "target"
    env = os.environ.copy()
    env["PYO3_PYTHON"] = sys.executable
    env.setdefault("CARGO_NET_GIT_FETCH_WITH_CLI", "true")
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "--target-dir", str(target)],
        cwd=ROOT, env=env, check=True,
    )

    # Replace atomically so existing Python sessions can keep using the old inode.
    extension = ROOT / ("fountain_engine" + sysconfig.get_config_var("EXT_SUFFIX"))
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        new = Path(tmp) / extension.name
        shutil.copy2(target / "release" / "libfountain_engine.so", new)
        new.replace(extension)
    print(f"Built {extension.name}")


if __name__ == "__main__":
    main()
