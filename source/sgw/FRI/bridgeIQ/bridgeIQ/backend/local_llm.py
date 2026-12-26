# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import re
import urllib.error
import urllib.request

DEFAULTS = {"base_url": "http://127.0.0.1:11435/v1", "model": "", "api_key": "", "timeout_secs": 600,
            "max_tokens": 8192, "temperature": 0.2, "reasoning_effort": "none"}

class LocalLLMError(Exception):
    pass


def config():
    cfg = dict(DEFAULTS)
    base = os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    path = os.path.join(base, "sgw", "llm.toml")
    if os.path.isfile(path):
        try:
            import tomllib
            with open(path, "rb") as f:
                data = tomllib.load(f)
            cfg.update({k: v for k, v in data.items() if k in DEFAULTS})
        except Exception as e:
            cfg["config_error"] = "%s: %s" % (path, e)
    if os.environ.get("IQ_LLM_BASE_URL"):
        cfg["base_url"] = os.environ["IQ_LLM_BASE_URL"]
    if os.environ.get("IQ_LLM_MODEL"):
        cfg["model"] = os.environ["IQ_LLM_MODEL"]
    cfg["base_url"] = cfg["base_url"].rstrip("/")
    return cfg


def _request(cfg, path, payload=None, timeout=None):
    url = cfg["base_url"] + path
    data = None if payload is None else json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(url, data=data, method="GET" if payload is None else "POST")
    req.add_header("Content-Type", "application/json")
    if cfg.get("api_key"):
        req.add_header("Authorization", "Bearer " + cfg["api_key"])
    try:
        with urllib.request.urlopen(req, timeout=timeout or cfg["timeout_secs"]) as r:
            return json.loads(r.read().decode("utf-8"))
    except urllib.error.HTTPError as e:
        raise LocalLLMError("the model server answered %s at %s" % (e.code, url)) from e
    except (urllib.error.URLError, OSError) as e:
        raise LocalLLMError("no model server at %s (%s)" % (cfg["base_url"], getattr(e, "reason", e))) from e


def models(cfg=None):
    cfg = cfg or config()
    data = _request(cfg, "/models", timeout=3)
    return [m.get("id") for m in data.get("data", []) if m.get("id")]


def status():
    cfg = config()
    try:
        ms = models(cfg)
    except LocalLLMError as e:
        return False, "", str(e)
    model = cfg["model"] or (ms[0] if ms else "")
    if not model:
        return False, "", "the model server at %s lists no model" % cfg["base_url"]
    return True, model, "%s at %s" % (model, cfg["base_url"])


_THINK = re.compile(r"<think>.*?</think>", re.S)


def chat(messages, cfg=None, response_format=None, timeout=None, reasoning_effort=None):
    cfg = cfg or config()
    model = cfg["model"] or (models(cfg) or [""])[0]
    if not model:
        raise LocalLLMError("no model available at %s" % cfg["base_url"])
    effort = cfg.get("reasoning_effort", "") if reasoning_effort is None else reasoning_effort
    payload = {"model": model, "messages": messages, "temperature": cfg["temperature"],
               "max_tokens": cfg["max_tokens"], "stream": False}
    if effort:
        payload["reasoning_effort"] = effort
    if response_format is not None:
        payload["response_format"] = response_format
    data = _request(cfg, "/chat/completions", payload, timeout=timeout)
    try:
        choice = data["choices"][0]
        text = choice["message"].get("content") or ""
    except (KeyError, IndexError, TypeError) as e:
        raise LocalLLMError("the model's reply has no message") from e
    text = _THINK.sub("", text).strip()
    if not text and choice.get("finish_reason") == "length" and effort != "none":
        return chat(messages, cfg, response_format, timeout, reasoning_effort="none")
    if not text:
        raise LocalLLMError("the model gave an empty answer")
    return text


def extract_json(text):
    t = text.strip()
    m = re.search(r"```(?:json)?\s*(.*?)```", t, re.S)
    if m:
        t = m.group(1).strip()
    start = t.find("{")
    if start < 0:
        raise ValueError("no JSON object in the answer")
    depth, in_str, esc = 0, False, False
    for i in range(start, len(t)):
        c = t[i]
        if in_str:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
        elif c == '"':
            in_str = True
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return json.loads(t[start:i + 1])
    raise ValueError("the JSON object in the answer is not closed")


def validate(value, schema, path="answer"):
    errs = []
    t = schema.get("type")
    types = {"object": dict, "array": list, "string": str, "boolean": bool, "integer": int, "number": (int, float)}
    if t in types and (not isinstance(value, types[t]) or (t in ("integer", "number") and isinstance(value, bool))):
        return ["%s should be %s" % (path, t)]
    if "enum" in schema and value not in schema["enum"]:
        errs.append("%s must be one of %s" % (path, ", ".join(map(str, schema["enum"]))))
    if t == "string" and "maxLength" in schema and len(value) > schema["maxLength"]:
        errs.append("%s is longer than %d characters" % (path, schema["maxLength"]))
    if t == "object":
        for k in schema.get("required", []):
            if k not in value:
                errs.append("%s is missing %s" % (path, k))
        for k, sub in schema.get("properties", {}).items():
            if k in value:
                errs += validate(value[k], sub, "%s.%s" % (path, k))
    if t == "array":
        if "minItems" in schema and len(value) < schema["minItems"]:
            errs.append("%s needs at least %d items" % (path, schema["minItems"]))
        if "maxItems" in schema and len(value) > schema["maxItems"]:
            errs.append("%s has more than %d items" % (path, schema["maxItems"]))
        for i, item in enumerate(value):
            errs += validate(item, schema.get("items", {}), "%s[%d]" % (path, i))
    return errs


def ask_json(prompt, schema, system="", retries=2, check=None, cfg=None):
    cfg = cfg or config()
    sys_text = (system + "\n\n" if system else "") + (
        "Answer with ONE JSON object only, no other text. It must match this JSON schema:\n"
        + json.dumps(schema, ensure_ascii=False))
    messages = [{"role": "system", "content": sys_text}, {"role": "user", "content": prompt}]
    fmt = {"type": "json_schema", "json_schema": {"name": "answer", "schema": schema}}
    last = ""
    for attempt in range(retries + 1):
        text = chat(messages, cfg, response_format=fmt)
        try:
            ans = extract_json(text)
            errs = validate(ans, schema) + (check(ans) if check else [])
        except (ValueError, json.JSONDecodeError) as e:
            ans, errs = None, [str(e)]
        if not errs:
            return ans
        last = "; ".join(errs[:8])
        messages += [{"role": "assistant", "content": text},
                     {"role": "user", "content": "That answer is not valid: %s. Answer again with the corrected JSON "
                                                 "object only." % last}]
    raise LocalLLMError("the model's answer did not fit after %d tries (%s)" % (retries + 1, last))

def _ollama_root(cfg) -> str:
    base = cfg["base_url"]
    return base[:-3] if base.endswith("/v1") else base


def warm_once(cfg=None, keep_alive: str = "20m") -> bool:
    cfg = cfg or config()
    try:
        ms = models(cfg)
        model = cfg["model"] or (ms[0] if ms else "")
        if not model:
            return False
        _request(dict(cfg, base_url=_ollama_root(cfg)), "/api/generate",
                 {"model": model, "keep_alive": keep_alive}, timeout=cfg["timeout_secs"])
        return True
    except LocalLLMError:
        return False


def _marker_path() -> str:
    base = os.environ.get("XDG_CACHE_HOME") or os.path.join(os.path.expanduser("~"), ".cache")
    return os.path.join(base, "sgw", "llm-keepwarm.%d" % os.getpid())


class KeepWarm:
    GAME = "bridgeIQ"

    def __init__(self, interval: float = 300.0, keep_alive: str = "20m"):
        import threading
        self._threading = threading
        self.interval, self.keep_alive = interval, keep_alive
        self._stop = None
        self.sent = 0

    def enabled(self) -> bool:
        return os.environ.get("IQ_LLM_KEEP_WARM", "1") != "0"

    def running(self) -> bool:
        return self._stop is not None and not self._stop.is_set()

    def start(self) -> None:
        if not self.enabled() or self.running():
            return
        stop = self._stop = self._threading.Event()
        self._write_marker()
        self._threading.Thread(target=self._loop, args=(stop,), name="llm-keep-warm", daemon=True).start()

    def stop(self) -> None:
        if self._stop is not None:
            self._stop.set()
        self._remove_marker()

    def _write_marker(self) -> None:
        try:
            path = _marker_path()
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w") as f:
                f.write(self.GAME + "\n")
            if not getattr(self, "_atexit", False):
                import atexit
                atexit.register(self._remove_marker)
                self._atexit = True
        except OSError:
            pass

    def _remove_marker(self) -> None:
        try:
            os.unlink(_marker_path())
        except OSError:
            pass

    def _loop(self, stop) -> None:
        while not stop.is_set():
            try:
                if warm_once(keep_alive=self.keep_alive) and not stop.is_set():
                    self.sent += 1
            except Exception:
                pass
            if stop.wait(self.interval):
                break


KEEP_WARM = KeepWarm()


def keep_warm(on: bool) -> None:
    if on:
        KEEP_WARM.start()
    else:
        KEEP_WARM.stop()
