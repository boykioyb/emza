# P16-A — Chrome headless qua proxy P08

Cần Chrome (đường dẫn trong `run.py`), `python3` và gói `websockets==12.0`. Gói này **không** có sẵn trên máy trần; tạo venv trước:

```sh
cd poc/P16-browser
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python -B run.py
```

Thiếu gói thì `run.py` thoát với mã 1 và in đúng các lệnh trên. Không commit `.venv`.
