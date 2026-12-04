# P16-A — Headless Chrome through the P08 proxy

Requires Chrome (see `run.py` for the path), `python3`, and the `websockets==12.0` package. A clean machine **does not** have this package, so create a virtual environment first.

```sh
cd poc/P16-browser
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python -B run.py
```

If the package is missing, `run.py` exits with code 1 and prints the exact commands above. Keep `.venv` out of commits.
