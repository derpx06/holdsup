"""The `holdsup` command, and `python -m holdsup`: the engine, set up for this Python and its packages."""

import os
import subprocess
import sys

from .testing import _engine


def main() -> int:
    try:
        command, env = _engine()
        return subprocess.run([command, *sys.argv[1:]], env={**os.environ, "HOLDSUP_PYTHON3": sys.executable, **env}).returncode
    except KeyboardInterrupt:
        return 130
    except RuntimeError as e:
        print(e, file=sys.stderr)
        return 3
    except OSError as e:
        print(f"holdsup's engine was not found. Install it, or set HOLDSUP_BIN to where it is.\n{e}", file=sys.stderr)
        return 3


if __name__ == "__main__":
    sys.exit(main())
