"""Local verdict attachment; shares the trajectory recorder's privacy boundaries."""
import fcntl
import json
import os
from pathlib import Path
import re
import tempfile

LIMIT = 64 * 1024
HEADERS = {"cookie", "cookie2", "set-cookie", "set-cookie2", "authorization", "proxy-authorization"}
HEADER_LINE = re.compile(r"\b(cookie2?|set-cookie2?|authorization|proxy-authorization)\b[^\r\n]*[:=]", re.I)


def sanitize(value, truncated, path=""):
    if isinstance(value, dict):
        return {k: "<redacted>" if k.lower() in HEADERS else sanitize(v, truncated, path + "/" + k.replace("~", "~0").replace("/", "~1")) for k, v in value.items()}
    if isinstance(value, list):
        return [sanitize(v, truncated, f"{path}/{i}") for i, v in enumerate(value)]
    if isinstance(value, str):
        value = "".join(("<redacted header line>\n" if line.endswith("\n") else "<redacted header line>") if HEADER_LINE.search(line) else line for line in value.splitlines(keepends=True))
        for key, secret in os.environ.items():
            if secret and key.endswith(("_API_KEY", "_AUTH_TOKEN", "_PASSWORD")):
                value = value.replace(secret, "<redacted>")
        if len(value.encode()) > LIMIT:
            value = value.encode()[:LIMIT].decode("utf-8", errors="ignore")
            truncated.append(path)
    return value


def attach_judges(row):
    """Atomically merge under a lock so parallel graders cannot lose labels."""
    if not row.get("trajectory_path"):
        return
    path = Path(row["trajectory_path"])
    trajectory = json.loads(path.read_text())
    run_id = trajectory["run_id"]
    if row.get("run_id") and row["run_id"] != run_id:
        raise ValueError("trajectory run id mismatch")
    verdict = {k: row.get(k) for k in ("judge_a", "judge_b", "judge_model", "judge_stages")}
    verdict.update(run_id=run_id, evidence_version=row.get("judge_b_evidence_version"))
    truncated = []
    verdict = sanitize(verdict, truncated)
    verdict.update(truncated=bool(truncated), truncated_values=truncated)
    sidecar = path.with_name("judge.json")
    fd = os.open(path.with_name(".judge.lock"), os.O_CREAT | os.O_RDWR, 0o600)
    with os.fdopen(fd, "a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        judges = json.loads(sidecar.read_text()) if sidecar.exists() else {}
        judges[run_id] = verdict
        temp = None
        try:
            with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, prefix=".judge-", delete=False) as stream:
                temp = Path(stream.name)
                json.dump(judges, stream, ensure_ascii=True)
                stream.write("\n")
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(temp, sidecar)
        finally:
            if temp:
                temp.unlink(missing_ok=True)
