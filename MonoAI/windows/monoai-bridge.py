#!/usr/bin/env python3
"""
MonoAI Local Shell, Disk & CORS-Free Streaming API Proxy (Zero-dependency, Python 3.8+)
Works on Windows, Linux, macOS, and Android Termux.
"""
import argparse
import gzip
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
APP_ROOT = SCRIPT_DIR.parent
HTML_CANDIDATES = [APP_ROOT / "monoai.html", SCRIPT_DIR / "monoai.html", Path.cwd() / "monoai.html"]
WORKSPACE_ROOT = Path.cwd().resolve()


def find_monoai_html():
    for cand in HTML_CANDIDATES:
        if cand.is_file():
            return cand
    return None


def safe_resolve(rel_path: str) -> Path:
    target = (WORKSPACE_ROOT / rel_path.lstrip("/\\")).resolve()
    if target != WORKSPACE_ROOT and WORKSPACE_ROOT not in target.parents:
        raise ValueError("Path escapes workspace root.")
    return target


class BridgeHandler(BaseHTTPRequestHandler):
    def _cors(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type, Authorization")

    def _send_json(self, code: int, payload: dict):
        body = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.send_response(code)
        self._cors()
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_OPTIONS(self):
        self.send_response(204)
        self._cors()
        self.end_headers()

    def do_GET(self):
        if self.path in ("/", "/index.html", "/monoai.html"):
            hp = find_monoai_html()
            if not hp:
                self._send_json(404, {"ok": False, "error": "monoai.html not found"})
                return
            data = hp.read_bytes()
            self.send_response(200)
            self._cors()
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return

        if self.path == "/ping":
            self._send_json(200, {
                "ok": True,
                "cwd": str(WORKSPACE_ROOT),
                "platform": sys.platform,
                "python": sys.version.split()[0],
                "proxy": True,
            })
            return

        if self.path == "/files":
            files = {}
            ignore = {".git", "node_modules", "__pycache__", ".venv", "venv", "dist", "build", ".gradle"}
            count = 0
            for root, dirs, filenames in os.walk(WORKSPACE_ROOT):
                dirs[:] = [d for d in dirs if d not in ignore and not d.startswith(".")]
                for fn in filenames:
                    if count >= 200:
                        break
                    p = Path(root) / fn
                    try:
                        if p.stat().st_size > 200_000:
                            continue
                        rel = p.relative_to(WORKSPACE_ROOT).as_posix()
                        files[rel] = p.read_text(encoding="utf-8")
                        count += 1
                    except Exception:
                        pass
            self._send_json(200, {"ok": True, "cwd": str(WORKSPACE_ROOT), "files": files})
            return

        self._send_json(404, {"ok": False, "error": "Not found"})

    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        raw = self.rfile.read(length) if length > 0 else b"{}"
        try:
            data = json.loads(raw.decode("utf-8"))
        except Exception as exc:
            self._send_json(400, {"ok": False, "error": f"Invalid JSON: {exc}"})
            return

        if self.path == "/proxy":
            target_url = str(data.get("url", "")).strip()
            if not (target_url.startswith("https://") or target_url.startswith("http://")):
                self._send_json(400, {"ok": False, "error": "Invalid proxy target URL"})
                return
            method = str(data.get("method", "GET")).upper()
            req_headers = {k: v for k, v in dict(data.get("headers") or {}).items() if k.lower() != "origin"}
            req_headers.setdefault("User-Agent", "MonoAI-Harness/3.7")
            req_body = data.get("body")
            body_bytes = None
            if req_body is not None:
                body_bytes = req_body.encode("utf-8") if isinstance(req_body, str) else json.dumps(req_body).encode("utf-8")
            req = urllib.request.Request(target_url, data=body_bytes, headers=req_headers, method=method)
            try:
                with urllib.request.urlopen(req, timeout=120) as resp:
                    ctype = resp.headers.get("Content-Type", "application/json")
                    cenc = (resp.headers.get("Content-Encoding") or "").lower()
                    self.send_response(resp.status)
                    self._cors()
                    self.send_header("Content-Type", ctype)
                    self.end_headers()
                    stream = gzip.GzipFile(fileobj=resp) if "gzip" in cenc else resp
                    if "text/event-stream" in ctype.lower():
                        while True:
                            line = stream.readline()
                            if not line:
                                break
                            self.wfile.write(line)
                            self.wfile.flush()
                    else:
                        while True:
                            chunk = stream.read(8192)
                            if not chunk:
                                break
                            self.wfile.write(chunk)
                            self.wfile.flush()
            except urllib.error.HTTPError as exc:
                err_body = exc.read()
                if "gzip" in (exc.headers.get("Content-Encoding") or "").lower():
                    try:
                        err_body = gzip.decompress(err_body)
                    except Exception:
                        pass
                self.send_response(exc.code)
                self._cors()
                self.send_header("Content-Type", exc.headers.get("Content-Type", "application/json"))
                self.send_header("Content-Length", str(len(err_body)))
                self.end_headers()
                self.wfile.write(err_body)
            except Exception as exc:
                self._send_json(502, {"error": {"message": f"Proxy error: {exc}"}})
            return

        if self.path == "/exec":
            cmd = str(data.get("cmd", "")).strip()
            timeout = min(int(data.get("timeout", 30)), 120)
            if not cmd:
                self._send_json(400, {"ok": False, "error": "Empty command"})
                return
            try:
                proc = subprocess.run(
                    cmd,
                    shell=True,
                    cwd=str(WORKSPACE_ROOT),
                    capture_output=True,
                    text=True,
                    timeout=timeout,
                )
                self._send_json(200, {
                    "ok": proc.returncode == 0,
                    "exitCode": proc.returncode,
                    "stdout": proc.stdout[-24000:],
                    "stderr": proc.stderr[-12000:],
                })
            except subprocess.TimeoutExpired:
                self._send_json(200, {"ok": False, "exitCode": -1, "stdout": "", "stderr": f"Timed out after {timeout}s"})
            except Exception as exc:
                self._send_json(500, {"ok": False, "error": str(exc)})
            return

        if self.path == "/write":
            try:
                target = safe_resolve(str(data.get("path", "")))
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(str(data.get("content", "")), encoding="utf-8")
                self._send_json(200, {"ok": True, "path": target.relative_to(WORKSPACE_ROOT).as_posix()})
            except Exception as exc:
                self._send_json(400, {"ok": False, "error": str(exc)})
            return

        if self.path == "/delete":
            try:
                target = safe_resolve(str(data.get("path", "")))
                if target.is_file():
                    target.unlink()
                self._send_json(200, {"ok": True})
            except Exception as exc:
                self._send_json(400, {"ok": False, "error": str(exc)})
            return

        self._send_json(404, {"ok": False, "error": "Not found"})

    def log_message(self, fmt, *args):
        sys.stderr.write(f"[MonoBridge] {fmt % args}\n")


def main():
    global WORKSPACE_ROOT
    parser = argparse.ArgumentParser(description="MonoAI Local Server & CORS-Free Proxy Bridge")
    parser.add_argument("--port", type=int, default=4731)
    parser.add_argument("--cwd", type=str, default=".")
    args = parser.parse_args()
    WORKSPACE_ROOT = Path(args.cwd).resolve()
    server = ThreadingHTTPServer(("127.0.0.1", args.port), BridgeHandler)
    print(f"MonoAI Harness running at http://127.0.0.1:{args.port}/")
    print(f"Workspace root: {WORKSPACE_ROOT}")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.")


if __name__ == "__main__":
    main()
