#!/usr/bin/env python3
"""
MonoAI Local Shell & Disk Bridge (Zero-dependency, Python 3.8+)
Works on Windows (CMD/PowerShell), Linux, macOS, and Android Termux!

Usage:
  cd /path/to/your/project
  python monoai-bridge.py --port 4731

Binds strictly to 127.0.0.1 (local device only).
Connect from MonoAI Harness -> Workspace -> Terminal tab.
"""
import argparse
import json
import os
import subprocess
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

WORKSPACE_ROOT = Path.cwd().resolve()


def safe_resolve(rel_path: str) -> Path:
    target = (WORKSPACE_ROOT / rel_path.lstrip("/\\")).resolve()
    if target != WORKSPACE_ROOT and WORKSPACE_ROOT not in target.parents:
        raise ValueError("Path escapes workspace root.")
    return target


class BridgeHandler(BaseHTTPRequestHandler):
    def _cors(self):
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
        self.send_header("Access-Control-Allow-Headers", "Content-Type")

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
        if self.path == "/ping":
            self._send_json(200, {
                "ok": True,
                "cwd": str(WORKSPACE_ROOT),
                "platform": sys.platform,
                "python": sys.version.split()[0],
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
    parser = argparse.ArgumentParser(description="MonoAI Local Shell & Disk Bridge")
    parser.add_argument("--port", type=int, default=4731)
    parser.add_argument("--cwd", type=str, default=".")
    args = parser.parse_args()
    WORKSPACE_ROOT = Path(args.cwd).resolve()
    server = ThreadingHTTPServer(("127.0.0.1", args.port), BridgeHandler)
    print(f"MonoAI Bridge listening on http://127.0.0.1:{args.port}")
    print(f"Workspace root: {WORKSPACE_ROOT}")
    print("Press Ctrl+C to stop.")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nStopped.")


if __name__ == "__main__":
    main()
