#!/usr/bin/env python3
# BUILD: python3 packaging/tools/test_strip_comments.py
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import strip_comments as sc


def strip(text, lang, **kw):
    return sc.strip_text(text, lang, **kw).text


class Rust(unittest.TestCase):
    def test_line_block_nested_doc(self):
        src = (
            "//! crate doc\n"
            "/// item doc\n"
            "fn a() { /* outer /* inner */ still */ let x = 1; // trailing\n"
            "    x\n"
            "}\n"
        )
        self.assertEqual(strip(src, "rust"), "fn a() {  let x = 1;\n    x\n}\n")

    def test_strings_hold_markers(self):
        src = 'let s = "// not /* a comment"; let r = r#"a "// x" b"#; let b = b"/*"; let u = "http://x.org";\n'
        self.assertEqual(strip(src, "rust"), src)

    def test_char_vs_lifetime(self):
        src = "fn f<'a>(x: &'a str) -> char { let q = '\"'; let s = '/'; let t = '\\''; 'x' } // c\n"
        self.assertEqual(strip(src, "rust"), "fn f<'a>(x: &'a str) -> char { let q = '\"'; let s = '/'; let t = '\\''; 'x' }\n")

    def test_multiline_string_blank_lines_kept(self):
        src = 'let s = "a\n\n\n\nb";\n// gone\n\n\n\nfn x() {}\n'
        self.assertEqual(strip(src, "rust"), 'let s = "a\n\n\n\nb";\n\nfn x() {}\n')

    def test_licence_and_spdx_kept(self):
        src = "// SPDX-License-Identifier: MPL-2.0\n//! about the crate\nfn a() {}\n"
        self.assertEqual(strip(src, "rust"), "// SPDX-License-Identifier: MPL-2.0\nfn a() {}\n")

    def test_build_note_kept(self):
        src = "// BUILD: cargo build --release\n// other\nfn a() {}\n"
        self.assertEqual(strip(src, "rust"), "// BUILD: cargo build --release\nfn a() {}\n")

    def test_doc_not_doc(self):
        src = "//// four\n/***/\n/**/\nfn a() {}\n"
        self.assertEqual(strip(src, "rust"), "fn a() {}\n")

    def test_clap_docs_converted(self):
        src = (
            "/// The tool\n"
            "#[derive(Parser, Debug)]\n"
            "struct Cli {\n"
            "    /// the \"input\" file\n"
            "    input: String, // plain\n"
            "}\n"
            "/// other docs\n"
            "fn x() {}\n"
        )
        r = sc.strip_text(src, "rust")
        self.assertEqual(r.text, '#[doc = " The tool"]\n#[derive(Parser, Debug)]\nstruct Cli {\n    #[doc = " the \\"input\\" file"]\n    input: String,\n}\nfn x() {}\n')
        self.assertEqual(len(r.converted), 2)

    def test_raw_ident(self):
        src = "let r#type = 1; // c\n"
        self.assertEqual(strip(src, "rust"), "let r#type = 1;\n")


class C(unittest.TestCase):
    def test_basic(self):
        src = "int a; // x\n/* b\n c */\nint b;\n"
        self.assertEqual(strip(src, "c"), "int a;\nint b;\n")

    def test_strings_raw_chars_include(self):
        src = ('#include <a//b.h>\nconst char* s = "/* no */ // no";\nauto r = R"d(// no\n/* no */)d";\n'
               "char c = '/'; int n = 1'000'000; // yes\n")
        self.assertEqual(strip(src, "c"), src.replace(" // yes", ""))

    def test_splice_continues_line_comment(self):
        src = "int a; // c \\\n still comment\nint b;\n"
        self.assertEqual(strip(src, "c"), "int a;\nint b;\n")

    def test_token_separation(self):
        self.assertEqual(strip("int b/**/c;\n", "c"), "int b c;\n")

    def test_if0_left(self):
        src = "#if 0\nnot code\n#endif\n"
        self.assertEqual(strip(src, "c"), src)

    def test_copyright_anywhere(self):
        src = "int a;\n/* Copyright (C) 2000 Empire Interactive */\n// note\nint b;\n"
        self.assertEqual(strip(src, "c"), "int a;\n/* Copyright (C) 2000 Empire Interactive */\nint b;\n")

    def test_crlf(self):
        src = "int a; // x\r\n// y\r\nint b;\r\n"
        self.assertEqual(strip(src, "c"), "int a;\r\nint b;\r\n")

    def test_gcc_oracle(self):
        src = "#define X 1 /* c\n d */ + 2\nint a; // t \\\n cont\nint b/**/c;\n"
        ok, how = sc.verify(src, strip(src, "c"), "c", "t.cpp")
        self.assertTrue(ok, how)


class Python(unittest.TestCase):
    def test_comments_docstrings(self):
        src = ('#!/usr/bin/env python3\n# -*- coding: utf-8 -*-\n"""Module doc."""\nimport os  # trailing\n\n\n'
               '# block\n\n\ndef f():\n    """Only a docstring."""\n\n\ndef g():\n    """Doc."""\n    return "# not"\n')
        out = strip(src, "python")
        self.assertEqual(out, '#!/usr/bin/env python3\n# -*- coding: utf-8 -*-\nimport os\n\ndef f():\n    pass\n\n\ndef g():\n    return "# not"\n')
        self.assertTrue(sc.verify(src, out, "python")[0])

    def test_doc_used_kept(self):
        src = '"""Usage: x"""\nimport argparse\np = argparse.ArgumentParser(description=__doc__)  # c\n'
        self.assertEqual(strip(src, "python"), '"""Usage: x"""\nimport argparse\np = argparse.ArgumentParser(description=__doc__)\n')

    def test_module_docstring_only(self):
        src = '"""Package doc."""\n'
        out = strip(src, "python")
        self.assertEqual(out, "")
        self.assertTrue(sc.verify(src, out, "python")[0])

    def test_licence_header(self):
        src = "# SPDX-License-Identifier: MPL-2.0\n# Copyright 2026 X\n\n# note\nx = 1\n"
        self.assertEqual(strip(src, "python"), "# SPDX-License-Identifier: MPL-2.0\n# Copyright 2026 X\n\nx = 1\n")

    def test_form_feed_is_not_a_line_break(self):
        src = "x = 1\n\x0c\n# c\ny = 2\n"
        out = strip(src, "python")
        self.assertEqual(out, "x = 1\n\x0c\ny = 2\n")
        self.assertTrue(sc.verify(src, out, "python")[0])

    def test_multiline_string_kept(self):
        src = 'x = """a\n# not a comment\n\n\nb"""\n'
        self.assertEqual(strip(src, "python"), src)


class Shell(unittest.TestCase):
    def test_basic(self):
        src = ('#!/bin/bash\n# header\nset -e  # trailing\necho "a # b" \'c # d\' e#f ${#x} ${x#y} $#\n'
               'cat <<EOF\n# kept in heredoc\nEOF\nx=$(echo a # inner\n)\n')
        out = strip(src, "shell")
        self.assertEqual(out, '#!/bin/bash\nset -e\necho "a # b" \'c # d\' e#f ${#x} ${x#y} $#\ncat <<EOF\n# kept in heredoc\nEOF\nx=$(echo a\n)\n')
        self.assertTrue(sc.verify(src, out, "shell")[0])

    def test_case_in_cmdsub(self):
        src = 'y=$(case $x in a) echo 1 ;; # c\nesac)\n'
        out = strip(src, "shell")
        self.assertEqual(out, 'y=$(case $x in a) echo 1 ;;\nesac)\n')

    def test_build_kept(self):
        src = "#!/bin/sh\n# BUILD: run ./build.sh\n# not this\nmake\n"
        self.assertEqual(strip(src, "shell"), "#!/bin/sh\n# BUILD: run ./build.sh\nmake\n")

    def test_herestring_is_not_heredoc(self):
        src = 'read -r a b <<< "$row"  # split\necho "$a"\n'
        self.assertEqual(strip(src, "shell"), 'read -r a b <<< "$row"\necho "$a"\n')

    def test_heredoc_quoted_tabs(self):
        src = "cat <<-'X'\n\t# a\n\tX\n# gone\necho\n"
        self.assertEqual(strip(src, "shell"), "cat <<-'X'\n\t# a\n\tX\necho\n")


class Others(unittest.TestCase):
    def test_toml(self):
        src = '# top\n[a] # t\nb = "x # y" # z\nc = """\n# in\n"""\nd = \'#\'\n'
        out = strip(src, "toml")
        self.assertEqual(out, '[a]\nb = "x # y"\nc = """\n# in\n"""\nd = \'#\'\n')
        self.assertTrue(sc.verify(src, out, "toml")[0])

    def test_yaml(self):
        src = "# c\na: 1 # t\nb: 'x # y'\nc: |\n  # kept\n  z\nd: e#f\n"
        out = strip(src, "yaml")
        self.assertEqual(out, "a: 1\nb: 'x # y'\nc: |\n  # kept\n  z\nd: e#f\n")
        self.assertTrue(sc.verify(src, out, "yaml")[0])

    def test_slint(self):
        src = 'Text { text: "a // b \\{ f("/*") } c"; /* x /* y */ z */ } // t\n'
        self.assertEqual(strip(src, "slint"), 'Text { text: "a // b \\{ f("/*") } c";  }\n')

    def test_cmake(self):
        src = '#[[ block\n]]\nset(A "# no" [[# no]]) # yes\n'
        self.assertEqual(strip(src, "cmake"), 'set(A "# no" [[# no]])\n')

    def test_gdscript(self):
        src = '## doc\nvar a = "#x" # c\nvar b = &"#y"\n'
        self.assertEqual(strip(src, "gdscript"), 'var a = "#x"\nvar b = &"#y"\n')

    def test_julia(self):
        src = '#= a #= nested =# b =#\nx = "$(f("#"))" # c\ny = a\' # t\nz = \'#\'\n'
        self.assertEqual(strip(src, "julia"), 'x = "$(f("#"))"\ny = a\'\nz = \'#\'\n')

    def test_wgsl(self):
        src = "fn f() -> f32 { /* a /* b */ */ return 1.0; } // c\n"
        self.assertEqual(strip(src, "wgsl"), "fn f() -> f32 {  return 1.0; }\n")

    def test_patch_mode_keeps_upstream(self):
        src = "// upstream\nint a; // ours\n// ours too\nint b;\n"
        self.assertEqual(strip(src, "c", added_lines={2, 3}), "// upstream\nint a;\nint b;\n")

    def test_patch_text(self):
        import source_ship as ss
        patch = ("--- a/x.cpp\n+++ b/x.cpp\n@@ -1,3 +1,6 @@\n // upstream comment\n int a;\n"
                 "+// our note\n+int b; // why\n+/* block\n+   more */\n int c;\n")
        new, n = ss.strip_patch_text(patch)
        self.assertEqual(n, 3)
        self.assertEqual(new, "--- a/x.cpp\n+++ b/x.cpp\n@@ -1,3 +1,4 @@\n // upstream comment\n int a;\n+int b;\n int c;\n")

    def test_patch_new_file_stripped_whole(self):
        import source_ship as ss
        patch = ('--- /dev/null\n+++ b/n.py\n@@ -0,0 +1,5 @@\n+"""Module doc."""\n+# note\n+def f():\n'
                 '+    """Doc."""\n+    return 1  # one\n')
        new, n = ss.strip_patch_text(patch)
        self.assertEqual(new, "--- /dev/null\n+++ b/n.py\n@@ -0,0 +1,2 @@\n+def f():\n+    return 1\n")

    def test_mpl_header_inserted_after_shebang_and_cookie(self):
        src = "#!/usr/bin/env python3\n# -*- coding: utf-8 -*-\nx = 1\n"
        out = sc.add_mpl(src, "python")
        self.assertTrue(out.startswith("#!/usr/bin/env python3\n# -*- coding: utf-8 -*-\n# SPDX-License-Identifier: MPL-2.0\n"))
        self.assertTrue(sc.verify(src, out, "python")[0])
        self.assertTrue(sc.has_mpl(out))
        r = sc.add_mpl("fn a() {}\r\n", "rust")
        self.assertTrue(r.startswith("// SPDX-License-Identifier: MPL-2.0\r\n// This Source Code Form"))

    def test_stripper_keeps_mpl_header(self):
        for lang, body in (("rust", "// note\nfn a() {}\n"), ("shell", "#!/bin/sh\n# note\necho\n"), ("toml", "# note\na = 1\n"),
                           ("c", "/* note */\nint a;\n"), ("slint", "// note\nexport component A {}\n")):
            src = sc.add_mpl(body, lang)
            out = strip(src, lang)
            self.assertTrue(sc.has_mpl(out), lang)
            self.assertIn("https://mozilla.org/MPL/2.0/", out, lang)
            self.assertNotIn("note", out, lang)

    def test_lang_detect(self):
        self.assertEqual(sc.detect_lang("x/CMakeLists.txt"), "cmake")
        self.assertEqual(sc.detect_lang("bin/tool", b"#!/bin/bash\n"), "shell")
        self.assertEqual(sc.detect_lang("bin/tool", b"#!/usr/bin/env python3\n"), "python")
        self.assertIsNone(sc.detect_lang("a.md"))


if __name__ == "__main__":
    unittest.main()
