#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: packaging/tools/strip_comments.py removes comments from source files at packaging time (PO 2026-12-17).
"""Remove comments from source files, keeping licence notices and BUILD: lines.

Usage:
    strip_comments.py [--check] FILE...          strip in place (or only report with --check)
    strip_comments.py --stdin LANG               strip stdin to stdout

Languages: rust, c (C/C++), slint, wgsl, js, python, shell, toml, yaml, cmake, gdscript, julia.
Every strip can be verified with verify(); source_ship.py ships the original file when a check fails.
"""
import ast
import io
import os
import re
import subprocess
import sys
import tokenize
from dataclasses import dataclass, field

VERSION = "1.0.0"

SENT = "\ue000"

LICENCE_WORDS = (
    "\u00a9", "spdx-license-identifier", "all rights reserved", "registered trademark", "\u2122",
    "permission is hereby granted", "free software; you can redistribute", "licensed under",
    "gnu general public license", "gnu lesser general public license", "mozilla public license",
    "this source code form is subject", "apache license", "licence agreement", "license agreement",
)

DOC_READING_DERIVES = {
    "Parser", "Args", "Subcommand", "ValueEnum", "StructOpt", "FromArgs", "Bpaf", "JsonSchema",
    "ToSchema", "Reflect", "EnumMessage", "Documented", "DocumentedFields",
}

EXT_LANG = {
    ".rs": "rust", ".c": "c", ".h": "c", ".cc": "c", ".cpp": "c", ".cxx": "c", ".hpp": "c", ".hh": "c",
    ".hxx": "c", ".inl": "c", ".slint": "slint", ".wgsl": "wgsl", ".wesl": "wgsl", ".py": "python",
    ".pyw": "python", ".spec": "python", ".sh": "shell", ".bash": "shell", ".toml": "toml", ".yml": "yaml",
    ".yaml": "yaml", ".cmake": "cmake", ".gd": "gdscript", ".jl": "julia", ".js": "js",
}
NAME_LANG = {"CMakeLists.txt": "cmake", "meson.build": "meson", "Cargo.lock": None}


def detect_lang(path, data=None):
    base = os.path.basename(path)
    if base in NAME_LANG:
        return NAME_LANG[base]
    ext = os.path.splitext(base)[1].lower()
    if ext in EXT_LANG:
        return EXT_LANG[ext]
    if ext == "" and data is not None:
        first = data.split(b"\n", 1)[0]
        if first.startswith(b"#!"):
            if re.search(rb"\b(ba)?sh\b", first):
                return "shell"
            if b"python" in first:
                return "python"
    return None


@dataclass
class Comment:
    start: int
    end: int
    kind: str
    doc: str = None
    directive: bool = False
    docstring: bool = False
    replace_with: str = None


@dataclass
class Lexed:
    comments: list = field(default_factory=list)
    protected: list = field(default_factory=list)
    error: str = None


class LexError(Exception):
    pass


def nl_lines(text):
    parts = text.split("\n")
    out = [p + "\n" for p in parts[:-1]]
    if parts[-1]:
        out.append(parts[-1])
    return out


def is_ident(ch):
    return ch.isalnum() or ch == "_"


def lex_c(text, lang="c"):
    nested = lang in ("rust", "slint", "wgsl")
    out = Lexed()
    n = len(text)
    i = 0
    line_start = True
    in_directive = False
    include_mode = False
    template_stack = []
    while i < n:
        c = text[i]
        if lang == "c" and c == "\\" and i + 1 < n and text[i + 1] in "\r\n":
            i += 2 if text[i + 1] == "\n" else (3 if text[i + 2:i + 3] == "\n" else 2)
            continue
        if c == "\n":
            line_start = True
            in_directive = False
            include_mode = False
            i += 1
            continue
        if c in " \t\r\f\v":
            i += 1
            continue
        if text.startswith("//", i):
            j = i + 2
            while True:
                k = text.find("\n", j)
                if k < 0:
                    k = n
                    break
                if lang == "c":
                    m = k - 1
                    while m >= i and text[m] in "\r \t":
                        m -= 1
                    if m >= i + 2 and text[m] == "\\":
                        j = k + 1
                        continue
                break
            end = k
            if end > i and end <= n and text[end - 1:end] == "\r":
                end -= 1
            doc = None
            if lang == "rust":
                if text.startswith("///", i) and not text.startswith("////", i):
                    doc = "outer"
                elif text.startswith("//!", i):
                    doc = "inner"
            out.comments.append(Comment(i, end, "line", doc, in_directive))
            i = end
            continue
        if text.startswith("/*", i):
            if nested:
                depth = 1
                j = i + 2
                while depth and j < n:
                    if text.startswith("/*", j):
                        depth += 1
                        j += 2
                    elif text.startswith("*/", j):
                        depth -= 1
                        j += 2
                    else:
                        j += 1
                if depth:
                    raise LexError("unterminated block comment at %d" % i)
                end = j
            else:
                k = text.find("*/", i + 2)
                if k < 0:
                    raise LexError("unterminated block comment at %d" % i)
                end = k + 2
            doc = None
            if lang == "rust":
                if text.startswith("/**", i) and not text.startswith("/***", i) and not text.startswith("/**/", i):
                    doc = "outer"
                elif text.startswith("/*!", i):
                    doc = "inner"
            out.comments.append(Comment(i, end, "block", doc, in_directive))
            i = end
            continue
        if lang == "wgsl":
            i += 1
            line_start = False
            continue
        if lang == "c" and line_start and c == "#":
            in_directive = True
            j = i + 1
            while j < n and text[j] in " \t":
                j += 1
            k = j
            while k < n and is_ident(text[k]):
                k += 1
            include_mode = text[j:k] in ("include", "include_next", "import")
            line_start = False
            i = k
            continue
        line_start = False
        if lang == "c" and include_mode and c == "<":
            k = text.find(">", i)
            nl = text.find("\n", i)
            if k > 0 and (nl < 0 or k < nl):
                i = k + 1
                continue
        if lang == "slint" and template_stack and c in "{}":
            if c == "{":
                template_stack[-1] += 1
            else:
                if template_stack[-1] == 0:
                    template_stack.pop()
                    i = lex_slint_string(text, i + 1, out, template_stack)
                    continue
                template_stack[-1] -= 1
            i += 1
            continue
        if c == '"':
            if lang == "slint":
                i = lex_slint_string(text, i + 1, out, template_stack, start=i)
            elif lang == "rust":
                i = scan_quoted(text, i, '"', out, multiline=True)
            elif lang == "js":
                i = scan_quoted(text, i, '"', out, multiline=False)
            else:
                i = scan_quoted(text, i, '"', out, multiline=False)
            continue
        if c == "'":
            if lang == "rust":
                i = lex_rust_quote(text, i, out)
            elif lang == "c":
                i = scan_quoted(text, i, "'", out, multiline=False)
            elif lang == "js":
                i = scan_quoted(text, i, "'", out, multiline=False)
            else:
                i += 1
            continue
        if lang == "js" and c == "`":
            i = lex_js_template(text, i, out)
            continue
        if c.isdigit() or (c == "." and i + 1 < n and text[i + 1].isdigit()):
            j = i + 1
            while j < n:
                d = text[j]
                if d in "eEpP" and j + 1 < n and text[j + 1] in "+-" and lang == "c":
                    j += 2
                elif is_ident(d) or d == ".":
                    if lang == "rust" and d == "." and j + 1 < n and (text[j + 1] == "." or text[j + 1].isalpha() or text[j + 1] == "_"):
                        break
                    j += 1
                elif lang == "c" and d == "'" and j + 1 < n and is_ident(text[j + 1]):
                    j += 2
                else:
                    break
            i = j
            continue
        if is_ident(c):
            j = i
            while j < n and is_ident(text[j]):
                j += 1
            word = text[i:j]
            nxt = text[j] if j < n else ""
            if lang == "c":
                if word in ("R", "LR", "uR", "UR", "u8R") and nxt == '"':
                    i = lex_cpp_raw(text, j, out, i)
                    continue
                if word in ("L", "u", "U", "u8") and nxt in "\"'":
                    i = scan_quoted(text, j, nxt, out, multiline=False, start=i)
                    continue
            if lang == "rust":
                if word in ("r", "br", "cr") and nxt in '#"':
                    k = j
                    while k < n and text[k] == "#":
                        k += 1
                    if k < n and text[k] == '"':
                        hashes = k - j
                        close = '"' + "#" * hashes
                        e = text.find(close, k + 1)
                        if e < 0:
                            raise LexError("unterminated raw string at %d" % i)
                        e += len(close)
                        add_protected(out, text, i, e)
                        i = e
                        continue
                    if word == "r" and k == j + 1 and k < n and is_ident(text[k]):
                        k2 = k
                        while k2 < n and is_ident(text[k2]):
                            k2 += 1
                        i = k2
                        continue
                if word in ("b", "c") and nxt == '"':
                    i = scan_quoted(text, j, '"', out, multiline=True, start=i)
                    continue
                if word == "b" and nxt == "'":
                    i = lex_rust_quote(text, j, out)
                    continue
            i = j
            continue
        if lang == "js" and c == "/":
            prev = text[:i].rstrip()
            pc = prev[-1:] if prev else ""
            if not pc or pc in "(,=:[!&|?{};+-*%<>~^" or re.search(r"\b(return|typeof|case|do|else|in|of|new|delete|void|throw|instanceof)$", prev):
                i = lex_js_regex(text, i)
                continue
        i += 1
    return out


def add_protected(out, text, a, b):
    if "\n" in text[a:b]:
        out.protected.append((a, b))


def scan_quoted(text, i, q, out, multiline, start=None):
    if start is None:
        start = i
    n = len(text)
    j = i + 1
    while j < n:
        ch = text[j]
        if ch == "\\":
            j += 2
            continue
        if ch == q:
            j += 1
            add_protected(out, text, start, j)
            return j
        if ch == "\n" and not multiline:
            return j
        j += 1
    if multiline:
        raise LexError("unterminated string at %d" % start)
    return n


def lex_cpp_raw(text, j, out, start):
    k = text.find("(", j + 1)
    if k < 0 or k - j - 1 > 16:
        return j + 1
    delim = text[j + 1:k]
    close = ")" + delim + '"'
    e = text.find(close, k + 1)
    if e < 0:
        raise LexError("unterminated raw string at %d" % start)
    e += len(close)
    add_protected(out, text, start, e)
    return e


def lex_rust_quote(text, i, out):
    n = len(text)
    if i + 1 < n and text[i + 1] == "\\":
        j = i + 3
        if text[i + 2:i + 3] == "u":
            k = text.find("}", j)
            j = k + 1 if k > 0 else j
        else:
            while j < n and text[j] != "'" and text[j] != "\n":
                j += 1
        if j < n and text[j] == "'":
            return j + 1
        raise LexError("bad char literal at %d" % i)
    if i + 2 < n and text[i + 2] == "'" and text[i + 1] != "\n":
        return i + 3
    j = i + 1
    while j < n and is_ident(text[j]):
        j += 1
    return j


def lex_slint_string(text, i, out, template_stack, start=None):
    n = len(text)
    j = i
    while j < n:
        ch = text[j]
        if ch == "\\":
            if text[j + 1:j + 2] == "{":
                template_stack.append(0)
                return j + 2
            j += 2
            continue
        if ch == '"':
            if start is not None:
                add_protected(out, text, start, j + 1)
            return j + 1
        j += 1
    raise LexError("unterminated slint string at %d" % i)


def lex_js_template(text, i, out):
    n = len(text)
    j = i + 1
    while j < n:
        ch = text[j]
        if ch == "\\":
            j += 2
            continue
        if ch == "`":
            add_protected(out, text, i, j + 1)
            return j + 1
        if text.startswith("${", j):
            depth = 1
            j += 2
            while j < n and depth:
                if text[j] == "{":
                    depth += 1
                elif text[j] == "}":
                    depth -= 1
                elif text[j] in "\"'":
                    j = scan_quoted(text, j, text[j], Lexed(), multiline=False) - 1
                elif text[j] == "`":
                    j = lex_js_template(text, j, Lexed()) - 1
                j += 1
            continue
        j += 1
    raise LexError("unterminated template literal at %d" % i)


def lex_js_regex(text, i):
    n = len(text)
    j = i + 1
    in_class = False
    while j < n:
        ch = text[j]
        if ch == "\\":
            j += 2
            continue
        if ch == "\n":
            return i + 1
        if ch == "[":
            in_class = True
        elif ch == "]":
            in_class = False
        elif ch == "/" and not in_class:
            j += 1
            while j < n and is_ident(text[j]):
                j += 1
            return j
        j += 1
    return i + 1


def lex_hash_generic(text, lang):
    out = Lexed()
    n = len(text)
    i = 0
    if text.startswith("#!"):
        k = text.find("\n")
        i = n if k < 0 else k
    while i < n:
        c = text[i]
        if lang == "cmake":
            if c == "#":
                m = re.compile(r"#\[(=*)\[").match(text, i)
                if m:
                    close = "]" + m.group(1) + "]"
                    e = text.find(close, m.end())
                    if e < 0:
                        raise LexError("unterminated bracket comment")
                    out.comments.append(Comment(i, e + len(close), "block"))
                    i = e + len(close)
                    continue
                i = line_comment(text, i, out)
                continue
            if c == "\\":
                i += 2
                continue
            if c == '"':
                i = scan_quoted(text, i, '"', out, multiline=True)
                continue
            m = re.compile(r"\[(=*)\[").match(text, i)
            if m:
                close = "]" + m.group(1) + "]"
                e = text.find(close, m.end())
                if e < 0:
                    raise LexError("unterminated bracket argument")
                add_protected(out, text, i, e + len(close))
                i = e + len(close)
                continue
            i += 1
            continue
        if lang == "toml":
            if c == "#":
                i = line_comment(text, i, out)
                continue
            if text.startswith('"""', i) or text.startswith("'''", i):
                q = text[i:i + 3]
                j = i + 3
                while j < n:
                    if q[0] == '"' and text[j] == "\\":
                        j += 2
                        continue
                    if text.startswith(q, j):
                        break
                    j += 1
                if j >= n:
                    raise LexError("unterminated toml string")
                j += 3
                while j < n and text[j] == q[0] and j - i < 8:
                    j += 1
                add_protected(out, text, i, j)
                i = j
                continue
            if c == '"':
                i = scan_quoted(text, i, '"', out, multiline=False)
            elif c == "'":
                k = text.find("'", i + 1)
                i = (k + 1) if k > 0 else n
            else:
                i += 1
            continue
        if lang in ("gdscript", "meson"):
            if c == "#":
                i = line_comment(text, i, out)
                continue
            if lang == "gdscript" and c in "r&^" and i + 1 < n and text[i + 1] in "\"'" and (i == 0 or not is_ident(text[i - 1])):
                i += 1
                c = text[i]
            if c in "\"'":
                q3 = c * 3
                if text.startswith(q3, i):
                    j = i + 3
                    while j < n:
                        if text[j] == "\\" and lang == "gdscript":
                            j += 2
                            continue
                        if text.startswith(q3, j):
                            break
                        j += 1
                    if j >= n:
                        raise LexError("unterminated triple string")
                    add_protected(out, text, i, j + 3)
                    i = j + 3
                    continue
                i = scan_quoted(text, i, c, out, multiline=False)
                continue
            i += 1
            continue
        if lang == "julia":
            i = lex_julia_step(text, i, out)
            continue
        raise LexError("no lexer for " + lang)
    return out


def line_comment(text, i, out, directive=False):
    k = text.find("\n", i)
    if k < 0:
        k = len(text)
    end = k - 1 if k > i and text[k - 1] == "\r" else k
    out.comments.append(Comment(i, end, "line", None, directive))
    return end


def lex_julia_step(text, i, out):
    n = len(text)
    c = text[i]
    if text.startswith("#=", i):
        depth = 1
        j = i + 2
        while j < n and depth:
            if text.startswith("#=", j):
                depth += 1
                j += 2
            elif text.startswith("=#", j):
                depth -= 1
                j += 2
            else:
                j += 1
        if depth:
            raise LexError("unterminated #= comment")
        out.comments.append(Comment(i, j, "block"))
        return j
    if c == "#":
        return line_comment(text, i, out)
    if c == '"':
        prefixed = i > 0 and is_ident(text[i - 1])
        return julia_string(text, i, out, raw=prefixed)
    if c == "`":
        return julia_string(text, i, out, raw=False, q="`")
    if c == "'":
        prev = text[i - 1] if i > 0 else ""
        if prev and (is_ident(prev) or prev in ")]}'."):
            return i + 1
        j = i + 1
        if text[j:j + 1] == "\\":
            j += 2
        else:
            j += 1
        while j < n and text[j] != "'" and text[j] != "\n":
            j += 1
        return j + 1
    return i + 1


def julia_string(text, i, out, raw, q='"'):
    n = len(text)
    triple = text.startswith(q * 3, i)
    j = i + (3 if triple else 1)
    while j < n:
        ch = text[j]
        if ch == "\\":
            j += 2
            continue
        if triple and text.startswith(q * 3, j):
            j += 3
            while j < n and text[j] == q:
                j += 1
            add_protected(out, text, i, j)
            return j
        if not triple and ch == q:
            add_protected(out, text, i, j + 1)
            return j + 1
        if not raw and ch == "$" and text[j + 1:j + 2] == "(":
            depth = 1
            j += 2
            sub = Lexed()
            while j < n and depth:
                if text[j] == "(":
                    depth += 1
                    j += 1
                elif text[j] == ")":
                    depth -= 1
                    j += 1
                elif text[j] in "\"`#'":
                    j = lex_julia_step(text, j, sub)
                else:
                    j += 1
            continue
        j += 1
    raise LexError("unterminated julia string at %d" % i)


WORDSTART = set(" \t\n;&|()<>")


def lex_shell(text):
    out = Lexed()
    n = len(text)
    i = 0
    if text.startswith("#!"):
        k = text.find("\n")
        i = n if k < 0 else k
    pending = []
    stack = [[0, 0]]
    prev = "\n"

    def read_heredocs(i):
        while pending:
            delim, tabs = pending.pop(0)
            start = i
            while True:
                if i >= n:
                    raise LexError("unterminated heredoc " + delim)
                k = text.find("\n", i)
                line = text[i:(n if k < 0 else k)].rstrip("\r")
                if (line.lstrip("\t") if tabs else line) == delim:
                    i = n if k < 0 else k
                    break
                i = n if k < 0 else k + 1
            if i > start:
                out.protected.append((start, i))
        return i

    def skip_dq(j):
        while j < n:
            ch = text[j]
            if ch == "\\":
                j += 2
                continue
            if ch == '"':
                return j + 1
            if ch == "`":
                j = skip_backtick(j)
                continue
            if text.startswith("$((", j):
                j = skip_arith(j + 3)
                continue
            if text.startswith("$(", j):
                j = sub_lex(j + 2)
                continue
            if text.startswith("${", j):
                j = skip_param(j + 2)
                continue
            j += 1
        raise LexError("unterminated double quote")

    def skip_backtick(j):
        k = j + 1
        while k < n:
            if text[k] == "\\":
                k += 2
                continue
            if text[k] == "`":
                return k + 1
            k += 1
        raise LexError("unterminated backtick")

    def skip_arith(j):
        depth = 2
        while j < n:
            ch = text[j]
            if ch == "(":
                depth += 1
            elif ch == ")":
                depth -= 1
                if depth == 0:
                    return j + 1
            j += 1
        raise LexError("unterminated arithmetic")

    def skip_param(j):
        depth = 1
        while j < n:
            ch = text[j]
            if ch == "\\":
                j += 2
                continue
            if ch == "'" and depth:
                k = text.find("'", j + 1)
                j = k + 1 if k > 0 else n
                continue
            if ch == '"':
                j = skip_dq(j + 1)
                continue
            if text.startswith("${", j):
                depth += 1
                j += 2
                continue
            if text.startswith("$(", j):
                j = sub_lex(j + 2)
                continue
            if ch == "}":
                depth -= 1
                if depth == 0:
                    return j + 1
            j += 1
        raise LexError("unterminated ${")

    def sub_lex(j):
        return lex_body(j, closing=True)

    def lex_body(i, closing):
        nonlocal prev
        parens = 0
        cases = 0
        prev = "("
        while i < n:
            c = text[i]
            if c == "\n":
                i += 1
                prev = "\n"
                if pending:
                    i = read_heredocs(i)
                continue
            if c == "\\":
                i += 2
                prev = "x"
                continue
            if c == "#" and prev in WORDSTART:
                i = line_comment(text, i, out)
                continue
            if c == "'":
                k = text.find("'", i + 1)
                if k < 0:
                    raise LexError("unterminated single quote")
                add_protected(out, text, i, k + 1)
                i = k + 1
                prev = "'"
                continue
            if c == "$" and text[i + 1:i + 2] == "'":
                k = i + 2
                while k < n and text[k] != "'":
                    k += 2 if text[k] == "\\" else 1
                add_protected(out, text, i, k + 1)
                i = k + 1
                prev = "'"
                continue
            if c == '"':
                k = skip_dq(i + 1)
                add_protected(out, text, i, k)
                i = k
                prev = '"'
                continue
            if c == "`":
                k = skip_backtick(i)
                add_protected(out, text, i, k)
                i = k
                prev = "`"
                continue
            if text.startswith("$((", i):
                i = skip_arith(i + 3)
                prev = ")"
                continue
            if text.startswith("((", i) and prev in WORDSTART:
                i = skip_arith(i + 2)
                prev = ")"
                continue
            if text.startswith("$(", i):
                saved = prev
                i = sub_lex(i + 2)
                prev = ")" if saved else ")"
                continue
            if text.startswith("${", i):
                i = skip_param(i + 2)
                prev = "}"
                continue
            if c in "<>" and text.startswith("(", i + 1) and prev in WORDSTART:
                i = sub_lex(i + 2)
                prev = ")"
                continue
            if text.startswith("<<<", i):
                i += 3
                prev = " "
                continue
            if text.startswith("<<", i):
                j = i + 2
                tabs = False
                if text[j:j + 1] == "-":
                    tabs = True
                    j += 1
                while j < n and text[j] in " \t":
                    j += 1
                k = j
                word = []
                while k < n and text[k] not in " \t\n;&|<>()":
                    ch = text[k]
                    if ch in "'\"":
                        e = text.find(ch, k + 1)
                        word.append(text[k + 1:e])
                        k = e + 1
                        continue
                    if ch == "\\":
                        word.append(text[k + 1:k + 2])
                        k += 2
                        continue
                    word.append(ch)
                    k += 1
                if word:
                    pending.append(("".join(word), tabs))
                i = k
                prev = "x"
                continue
            if c == "(":
                parens += 1
                i += 1
                prev = "("
                continue
            if c == ")":
                if parens:
                    parens -= 1
                    i += 1
                    prev = ")"
                    continue
                if cases:
                    i += 1
                    prev = ")"
                    continue
                if closing:
                    return i + 1
                i += 1
                prev = ")"
                continue
            if is_ident(c) and prev in WORDSTART:
                k = i
                while k < n and (is_ident(text[k]) or text[k] in "-."):
                    k += 1
                w = text[i:k]
                if w == "case":
                    cases += 1
                elif w == "esac" and cases:
                    cases -= 1
                i = k
                prev = "x"
                continue
            prev = c
            i += 1
        if closing:
            raise LexError("unterminated $(")
        return i

    lex_body(i, closing=False)
    if pending:
        raise LexError("heredoc without body")
    return out


def lex_yaml(text):
    out = Lexed()
    lines = text.split("\n")
    pos = 0
    block_parent = None
    quote = None
    for line in lines:
        start = pos
        pos += len(line) + 1
        body = line.rstrip("\r")
        indent = len(body) - len(body.lstrip(" "))
        if block_parent is not None:
            if body.strip() == "" or indent > block_parent:
                out.protected.append((start, start + len(line)))
                continue
            block_parent = None
        j = 0
        cut = None
        while j < len(body):
            ch = body[j]
            if quote == "'":
                if ch == "'":
                    if body[j + 1:j + 2] == "'":
                        j += 2
                        continue
                    quote = None
                j += 1
                continue
            if quote == '"':
                if ch == "\\":
                    j += 2
                    continue
                if ch == '"':
                    quote = None
                j += 1
                continue
            if ch == "#" and (j == 0 or body[j - 1] in " \t"):
                cut = j
                break
            if ch in "'\"" and (j == 0 or body[j - 1] in " \t[{,:-?"):
                quote = ch
            j += 1
        if cut is not None:
            out.comments.append(Comment(start + cut, start + len(body), "line"))
            body = body[:cut]
        if quote is None and re.search(r"(^|[\s:\-?])[|>][0-9+\-]*\s*$", body):
            block_parent = indent
    return out


def lex_python(text):
    out = Lexed()
    offs = [0]
    for ln in nl_lines(text):
        offs.append(offs[-1] + len(ln))

    def off(rc):
        return offs[rc[0] - 1] + rc[1]

    try:
        toks = list(tokenize.generate_tokens(io.StringIO(text).readline))
    except (tokenize.TokenError, SyntaxError, IndentationError) as e:
        raise LexError("tokenize: %s" % e)
    fstart = []
    for t in toks:
        if t.type == tokenize.COMMENT:
            a = off(t.start)
            out.comments.append(Comment(a, off(t.end), "line"))
        elif t.type == tokenize.STRING:
            add_protected(out, text, off(t.start), off(t.end))
        elif t.type == getattr(tokenize, "FSTRING_START", -1) or t.type == getattr(tokenize, "TSTRING_START", -1):
            fstart.append(off(t.start))
        elif t.type == getattr(tokenize, "FSTRING_END", -1) or t.type == getattr(tokenize, "TSTRING_END", -1):
            add_protected(out, text, fstart.pop(), off(t.end))
    return out


def python_docstrings(text, tree):
    lines = nl_lines(text)
    offs = [0]
    for ln in lines:
        offs.append(offs[-1] + len(ln))
    res = []
    for node in ast.walk(tree):
        if not isinstance(node, (ast.Module, ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            continue
        body = node.body
        if not body:
            continue
        first = body[0]
        if not (isinstance(first, ast.Expr) and isinstance(first.value, ast.Constant) and isinstance(first.value.value, str)):
            continue

        def coff(lineno, col):
            line = lines[lineno - 1]
            return offs[lineno - 1] + len(line.encode("utf-8")[:col].decode("utf-8", "replace"))

        a = coff(first.lineno, first.col_offset)
        b = coff(first.end_lineno, first.end_col_offset)
        res.append((a, b, len(body) == 1 and not isinstance(node, ast.Module), first.value.value))
    return res


def comment_body(raw):
    s = raw.strip()
    for p in ("///", "//!", "//", "/**", "/*!", "/*", "#=", "##", "#"):
        if s.startswith(p):
            s = s[len(p):]
            break
    for p in ("*/", "=#"):
        if s.endswith(p):
            s = s[:-len(p)]
    return s


NOTICE_RE = re.compile(r"(?i:copyright\s*(\(c\)|\u00a9|[0-9]{4}|:))|Copyright\s+(by\s+)?[A-Z]|(?i:\(c\)\s*(copyright|[0-9]{4}))|(?i:\btrademarks?\s+of\b|\(tm\))")


def is_licence(raw):
    low = raw.lower()
    return any(w in low for w in LICENCE_WORDS) or bool(NOTICE_RE.search(raw))


def is_build_note(raw):
    s = comment_body(raw).lstrip(" \t*")
    return s.startswith("BUILD:")


def line_of(text, pos):
    return text.count("\n", 0, pos) + 1


def whole_line(text, a, b):
    ls = text.rfind("\n", 0, a) + 1
    le = text.find("\n", b)
    le = len(text) if le < 0 else le
    return text[ls:a].strip() == "" and text[b:le].strip() == ""


def group_blocks(text, comments):
    blocks = []
    cur = []
    last_line = None
    for c in comments:
        wl = c.kind == "line" and whole_line(text, c.start, c.end)
        ln = line_of(text, c.start)
        if wl and cur and last_line == ln - 1 and cur[-1].kind == "line" and cur[-1].doc == c.doc and not cur[-1].docstring:
            cur.append(c)
        else:
            if cur:
                blocks.append(cur)
            cur = [c]
        last_line = line_of(text, c.end) if wl else None
    if cur:
        blocks.append(cur)
    return blocks


def rust_doc_regions(text, lexed):
    code = list(text)
    for c in lexed.comments:
        for k in range(c.start, c.end):
            code[k] = " "
    for a, b in lexed.protected:
        for k in range(a, b):
            if code[k] != "\n":
                code[k] = "x"
    code = "".join(code)
    regions = []
    for m in re.finditer(r"#\[derive\(([^\]]*)\)\]", code):
        names = {x.strip().split("::")[-1] for x in m.group(1).split(",")}
        if not names & DOC_READING_DERIVES:
            continue
        j = m.end()
        depth = 0
        end = len(code)
        while j < len(code):
            ch = code[j]
            if ch in "{([":
                depth += 1
            elif ch in "})]":
                depth -= 1
                if depth == 0 and ch == "}":
                    end = j + 1
                    break
            elif ch == ";" and depth == 0:
                end = j + 1
                break
            j += 1
        k = m.start()
        while True:
            t = code[:k].rstrip()
            a = re.search(r"#!?\[[^\[\]]*(\[[^\[\]]*\][^\[\]]*)*\]$", t)
            if a:
                k = a.start()
                continue
            k = len(t)
            break
        regions.append((k, end))
    return regions


def rust_doc_attr(text, c):
    raw = text[c.start:c.end]
    if c.kind == "line":
        body = raw[3:]
    else:
        body = raw[3:-2]
    lit = body.replace("\\", "\\\\").replace('"', '\\"').replace("\r", "\\r").replace("\n", "\\n")
    return ("#![doc = \"%s\"]" if c.doc == "inner" else "#[doc = \"%s\"]") % lit


def lex(text, lang):
    if lang in ("c", "rust", "slint", "wgsl", "js"):
        return lex_c(text, lang)
    if lang == "python":
        return lex_python(text)
    if lang == "shell":
        return lex_shell(text)
    if lang == "yaml":
        return lex_yaml(text)
    if lang in ("toml", "cmake", "gdscript", "julia", "meson"):
        return lex_hash_generic(text, lang)
    raise LexError("unknown language " + str(lang))


@dataclass
class Result:
    text: str
    removed: int = 0
    removed_lines: int = 0
    kept_licence: int = 0
    kept_build: int = 0
    kept_docstrings: int = 0
    converted: list = field(default_factory=list)


def strip_text(text, lang, added_lines=None, keep_docstrings=None):
    if SENT in text:
        raise LexError("text holds the private marker character")
    lexed = lex(text, lang)
    comments = sorted(lexed.comments, key=lambda c: c.start)
    res = Result(text)
    if lang == "python":
        if text.startswith("#!") and comments and comments[0].start == 0:
            comments = comments[1:]
        comments = [c for c in comments if not (line_of(text, c.start) <= 2 and re.match(r"^[ \t\f]*#.*?coding[:=]", text[c.start:c.end]))]
        try:
            tree = ast.parse(text)
        except SyntaxError as e:
            raise LexError("python syntax: %s" % e)
        if keep_docstrings is None:
            keep_docstrings = bool(re.search(r"__doc__|\bdoctest\b|^\s*(import|from)\s+(click|typer|fire|docopt)\b", text, re.M))
        for a, b, only, value in python_docstrings(text, tree):
            if keep_docstrings or is_licence(value):
                res.kept_docstrings += 1
                continue
            le = text.find("\n", b)
            le = len(text) if le < 0 else le
            if text[b:le].strip() not in ("",) and not text[b:le].strip().startswith("#"):
                res.kept_docstrings += 1
                continue
            c = Comment(a, b, "block", docstring=True)
            if only:
                c.replace_with = "pass"
            comments.append(c)
        comments.sort(key=lambda c: c.start)
    regions = rust_doc_regions(text, lexed) if lang == "rust" else []
    decisions = {}
    for block in group_blocks(text, comments):
        raw = "".join(text[c.start:c.end] for c in block)
        if any(c.docstring for c in block):
            for c in block:
                decisions[id(c)] = "replace" if c.replace_with else "remove"
            continue
        if is_licence(raw):
            cut = next((k for k, c in enumerate(block) if "mozilla.org/MPL/2.0" in text[c.start:c.end]), None)
            if cut is not None and cut + 1 < len(block) and not is_licence("".join(text[c.start:c.end] for c in block[cut + 1:])):
                rest = block[cut + 1:]
                block = block[:cut + 1]
            else:
                rest = []
            for c in block:
                decisions[id(c)] = "keep"
            res.kept_licence += 1
            if not rest:
                continue
            block = rest
        for c in block:
            if is_build_note(text[c.start:c.end]):
                decisions[id(c)] = "keep"
                res.kept_build += 1
            elif added_lines is not None and any(ln not in added_lines for ln in range(line_of(text, c.start), line_of(text, c.end) + 1)):
                decisions[id(c)] = "keep"
            elif c.doc and any(a <= c.start < b for a, b in regions):
                c.replace_with = rust_doc_attr(text, c)
                decisions[id(c)] = "replace"
                res.converted.append((line_of(text, c.start), c.replace_with))
            else:
                decisions[id(c)] = "remove"
    pieces = []
    pos = 0
    touched = set()
    for c in comments:
        d = decisions[id(c)]
        if d == "keep":
            continue
        pieces.append(text[pos:c.start])
        if d == "replace":
            pieces.append(c.replace_with)
        else:
            res.removed += 1
            res.removed_lines += text.count("\n", c.start, c.end) + 1
            before = text[c.start - 1] if c.start > 0 else " "
            after = text[c.end] if c.end < len(text) else " "
            sep = ""
            if c.kind == "block" and not before.isspace() and not after.isspace():
                if lang in ("c", "rust", "slint", "wgsl", "js"):
                    sep = " "
            pieces.append(sep + SENT)
        pos = c.end
    pieces.append(text[pos:])
    out = "".join(pieces)
    res.text = tidy(out) if SENT in out else out
    return res


def tidy(out):
    lines = nl_lines(out)
    items = []
    for ln in lines:
        if SENT in ln:
            body = ln.rstrip("\r\n")
            ending = ln[len(body):]
            body = body.replace(SENT, "")
            if body.strip() == "":
                items.append(None)
                continue
            items.append(body.rstrip(" \t") + ending)
        else:
            items.append(ln)
    res = []
    k = 0
    n = len(items)
    while k < n:
        it = items[k]
        if it is not None and it.strip() != "":
            res.append(it)
            k += 1
            continue
        j = k
        dropped = False
        blanks = []
        while j < n and (items[j] is None or items[j].strip() == ""):
            if items[j] is None:
                dropped = True
            else:
                blanks.append(items[j])
            j += 1
        if not dropped:
            res.extend(blanks)
        elif blanks and k > 0 and j < n and res:
            res.append(blanks[0])
        k = j
    text = "".join(res)
    if lines and lines[-1].endswith("\n") and text and not text.endswith("\n"):
        text += "\n"
    return text


MPL_LINES = (
    "SPDX-License-Identifier: MPL-2.0",
    "This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not",
    "distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.",
)
SLASH_LANGS = ("rust", "c", "slint", "wgsl", "js")


def mpl_header(lang, eol="\n"):
    mark = "//" if lang in SLASH_LANGS else "#"
    return "".join("%s %s%s" % (mark, ln, eol) for ln in MPL_LINES)


def has_mpl(text):
    return "SPDX-License-Identifier: MPL-2.0" in text[:3000]


def add_mpl(text, lang):
    lines = nl_lines(text)
    i = 0
    if lines and lines[0].startswith("#!") and lang not in SLASH_LANGS:
        i = 1
    if lang == "python":
        while i < len(lines) and i < 2 and re.match(r"^[ \t\f]*#.*?coding[:=]", lines[i]):
            i += 1
    eol = "\r\n" if lines and lines[0].endswith("\r\n") else "\n"
    return "".join(lines[:i]) + mpl_header(lang, eol) + "".join(lines[i:])


def splice(text):
    return re.sub(r"\\[ \t]*\r?\n", "", text)


def gcc_skeleton(text, path):
    ext = os.path.splitext(path)[1].lower()
    args = ["gcc", "-fpreprocessed", "-dD", "-E", "-P", "-w"]
    args += ["-x", "c", "-std=gnu17"] if ext == ".c" else ["-x", "c++", "-std=gnu++20"]
    p = subprocess.run(args + ["-"], input=splice(text).encode("utf-8", "surrogateescape"), capture_output=True)
    if p.returncode:
        return None
    raw = p.stdout.decode("latin-1")
    parts = []
    for ln in raw.split("\n"):
        s = ln.strip()
        if not s:
            continue
        if s.startswith("#"):
            parts.append("\n" + " ".join(s.split()) + "\n")
        else:
            parts.append(" ".join(s.split()))
    return " ".join(parts)


def py_norm(tree):
    for node in ast.walk(tree):
        if isinstance(node, (ast.Module, ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            b = node.body
            if b and isinstance(b[0], ast.Expr) and isinstance(b[0].value, ast.Constant) and isinstance(b[0].value.value, str):
                b = b[1:]
            if b and len(b) == 1 and isinstance(b[0], ast.Pass) and not isinstance(node, ast.Module):
                b = []
            node.body = b
    return ast.dump(tree)


def bash_canon(text):
    src = "shopt -s extglob\n__sgw_strip_check__() {\n" + text + "\n}\ndeclare -f __sgw_strip_check__\n"
    p = subprocess.run(["bash", "--noprofile", "--norc", "-s"], input=src.encode("utf-8", "surrogateescape"),
                       capture_output=True, env={"PATH": "/usr/bin:/bin", "LC_ALL": "C"})
    if p.returncode:
        return None, p.stderr.decode("utf-8", "replace")[-300:]
    return p.stdout, None


def code_lines(text, lang):
    lx = lex(text, lang)
    chars = list(text)
    for c in lx.comments:
        for k in range(c.start, c.end):
            chars[k] = " "
    return [ln.rstrip() for ln in "".join(chars).split("\n") if ln.strip()]


def verify(orig, new, lang, path=""):
    if orig == new:
        return True, "unchanged"
    if lang == "python":
        try:
            a = py_norm(ast.parse(orig))
            b = py_norm(ast.parse(new))
        except SyntaxError as e:
            return False, "python parse: %s" % e
        return (a == b), "ast.dump"
    if lang == "toml":
        import tomllib
        try:
            return tomllib.loads(orig) == tomllib.loads(new), "tomllib"
        except Exception as e:
            return False, "tomllib: %s" % e
    if lang == "yaml":
        import yaml
        try:
            return list(yaml.safe_load_all(orig)) == list(yaml.safe_load_all(new)), "yaml.safe_load_all"
        except Exception as e:
            return False, "yaml: %s" % e
    if lang == "c":
        a = gcc_skeleton(orig, path or "x.cpp")
        b = gcc_skeleton(new, path or "x.cpp")
        if a is None:
            try:
                return code_lines(orig, lang) == code_lines(new, lang), "code lines (gcc cannot read the original)"
            except LexError as e:
                return False, "relex: %s" % e
        if b is None:
            return False, "gcc -fpreprocessed failed on the stripped file"
        return a == b, "gcc -fpreprocessed -dD -E"
    if lang == "shell":
        a, ea = bash_canon(orig)
        b, eb = bash_canon(new)
        if a is None:
            return False, "bash parse of the original: " + ea
        if b is None:
            return False, "bash parse: " + eb
        return a == b, "bash declare -f"
    if lang in ("rust", "julia"):
        return None, "batch check"
    try:
        return code_lines(orig, lang) == code_lines(new, lang), "code lines"
    except LexError as e:
        return False, "relex: %s" % e


def decode(data):
    try:
        return data.decode("utf-8"), "utf-8"
    except UnicodeDecodeError:
        return data.decode("latin-1"), "latin-1"


def main(argv):
    if len(argv) >= 2 and argv[0] == "--stdin":
        text, enc = decode(sys.stdin.buffer.read())
        out = strip_text(text, argv[1]).text
        ok, how = verify(text, out, argv[1])
        if ok is False:
            sys.stderr.write("strip_comments: the stripped text differs (%s); the original is written\n" % how)
            out = text
        sys.stdout.buffer.write(out.encode(enc))
        return 0
    check = False
    if argv and argv[0] == "--check":
        check = True
        argv = argv[1:]
    bad = 0
    for path in argv:
        data = open(path, "rb").read()
        lang = detect_lang(path, data)
        if not lang:
            print("skip (no language): %s" % path)
            continue
        text, enc = decode(data)
        try:
            r = strip_text(text, lang)
        except LexError as e:
            print("FAIL %s: %s" % (path, e))
            bad += 1
            continue
        ok, how = verify(text, r.text, lang, path)
        print("%s %s: -%d comments (%s)" % ("ok" if ok is not False else "MISMATCH", path, r.removed, how))
        if ok is False:
            bad += 1
            continue
        if not check and r.text != text:
            with open(path, "wb") as f:
                f.write(r.text.encode(enc))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
