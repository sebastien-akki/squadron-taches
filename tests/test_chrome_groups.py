import hashlib
import json
import os
import struct
import subprocess
import tempfile
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "bin", "chrome-groups")


def cmd(cid, body):
    return struct.pack("<HB", len(body) + 1, cid) + body


def pad(b):
    return b + b"\0" * (-len(b) % 4)


def pickle(*fields):
    payload = b"".join(fields)
    return struct.pack("<i", len(payload)) + payload


def s8(s):
    b = s.encode()
    return struct.pack("<i", len(b)) + pad(b)


def s16(s):
    return struct.pack("<i", len(s)) + pad(s.encode("utf-16-le"))


def snss(commands):
    return b"SNSS" + struct.pack("<i", 3) + b"".join(cmd(c, b) for c, b in commands)


def tab(t, win, idx, url, title, group=None, pinned=False):
    out = [
        (0, struct.pack("<ii", win, t)),
        (2, struct.pack("<ii", t, idx)),
        (6, pickle(struct.pack("<ii", t, 0), s8(url), s16(title))),
        (7, struct.pack("<ii", t, 0)),
    ]
    if pinned:
        out.append((12, struct.pack("<i", t) + b"\1"))
    if group:
        hi, lo = group
        out.append((25, struct.pack("<i", t) + b"\0" * 4 + struct.pack("<QQ", hi, lo) + b"\1"))
    return out


def group(g, name):
    return (27, pickle(struct.pack("<QQ", *g), s16(name)))


def gid(g):
    return f"{g[0]:016x}{g[1]:016x}"


ACME, PRIV, ANON = (1, 10), (2, 20), (3, 30)


def session():
    c = []
    c += tab(1, 1, 0, "https://pinned.test", "Pinned", pinned=True)
    c += tab(2, 1, 1, "https://free.test", "Free")
    c += tab(3, 1, 2, "https://acme.test/a", "Acme a", ACME)
    c += tab(4, 1, 3, "https://holiday.test", "Holiday tab", PRIV)
    c += tab(5, 1, 4, "https://acme.test/b", "Acme b", ACME)
    c += tab(6, 1, 5, "https://anon.test", "Anon tab", ANON)
    c += [group(ACME, "ACME-12 Export"), group(PRIV, "Holiday plans"), group(ANON, "")]
    return snss(c)


def run(data, stdin):
    with tempfile.TemporaryDirectory() as d:
        if data is not None:
            os.makedirs(os.path.join(d, "Sessions"))
            with open(os.path.join(d, "Sessions", "Session_1"), "wb") as f:
                f.write(data)
        p = subprocess.run(
            ["python3", "-I", SCRIPT], input=json.dumps({"profile": d, **stdin}),
            capture_output=True, text=True,
        )
    return p.returncode, json.loads(p.stdout)


def run_raw(stdin, env=None):
    with tempfile.TemporaryDirectory() as home:
        env = env or {"HOME": home, "PATH": os.environ["PATH"]}
        p = subprocess.run(["python3", "-I", SCRIPT], input=stdin, capture_output=True, text=True, env=env)
    return p.returncode, json.loads(p.stdout)


class ChromeGroups(unittest.TestCase):
    def test_names_only_until_read(self):
        code, out = run(session(), {"read": []})
        self.assertEqual(code, 0)
        self.assertEqual([g["name"] for g in out["groups"]], ["ACME-12 Export", "Holiday plans"])
        self.assertTrue(all(g["tabs"] == [] for g in out["groups"]))
        self.assertEqual(out["groups"][0]["id"], gid(ACME))
        self.assertEqual(out["groups"][1]["hash"], hashlib.sha256(b"Holiday plans").hexdigest())
        self.assertIsInstance(out["at"], int)

    def test_reads_only_requested_groups(self):
        _, out = run(session(), {"read": [gid(ACME)]})
        acme, priv = out["groups"]
        self.assertEqual(acme["tabs"], [
            {"url": "https://acme.test/a", "title": "Acme a"},
            {"url": "https://acme.test/b", "title": "Acme b"},
        ])
        self.assertEqual(priv["tabs"], [])

    def test_skips_private_by_id_and_hash(self):
        _, out = run(session(), {"skip": [gid(PRIV)]})
        self.assertEqual([g["name"] for g in out["groups"]], ["ACME-12 Export"])
        _, out = run(session(), {"skip": [gid((9, 9))], "skip_hashes": [hashlib.sha256(b"Holiday plans").hexdigest()]})
        self.assertEqual([g["name"] for g in out["groups"]], ["ACME-12 Export"])

    def test_ignores_pinned_ungrouped_and_unnamed(self):
        _, out = run(session(), {"read": [gid(ACME), gid(PRIV), gid(ANON)]})
        self.assertEqual(out["unnamed"], 1)
        urls = [t["url"] for g in out["groups"] for t in g["tabs"]]
        self.assertEqual(sorted(urls), ["https://acme.test/a", "https://acme.test/b", "https://holiday.test"])

    def test_closed_tab_and_pinned_only_group_do_not_exist(self):
        c = tab(1, 1, 0, "https://a.test", "A", ACME) + [(16, struct.pack("<i", 1))]
        c += tab(2, 1, 1, "https://b.test", "B", PRIV, pinned=True)
        c += [group(ACME, "Gone"), group(PRIV, "PinnedOnly")]
        _, out = run(snss(c), {})
        self.assertEqual(out["groups"], [])

    def test_no_session(self):
        code, out = run(None, {})
        self.assertEqual((code, out), (1, {"error": "no-session"}))

    def test_runs_despite_a_foreign_python_environment(self):
        with tempfile.TemporaryDirectory() as home:
            env = {"HOME": home, "PATH": os.environ["PATH"], "PYTHONHOME": "/nonexistent", "PYTHONPATH": "/nonexistent"}
            p = subprocess.run([SCRIPT], input=json.dumps({"profile": home}), capture_output=True, text=True, env=env)
        self.assertEqual((p.returncode, p.stdout), (1, '{"error": "no-session"}\n'))

    def test_unreadable(self):
        code, out = run(b"garbage", {})
        self.assertEqual((code, out), (1, {"error": "unreadable"}))

    def test_read_never_overrides_skip(self):
        priv_hash = hashlib.sha256(b"Holiday plans").hexdigest()
        _, out = run(session(), {"read": [gid(ACME), gid(PRIV)], "skip": [gid(ACME)], "skip_hashes": [priv_hash]})
        self.assertEqual(out["groups"], [])
        self.assertNotIn("acme.test", json.dumps(out))
        self.assertNotIn("holiday.test", json.dumps(out))

    def test_bad_stdin_is_unreadable(self):
        for raw in ["[]", "null", '"x"', '{"profile": 5}', "not json", ""]:
            self.assertEqual(run_raw(raw), (1, {"error": "unreadable"}), raw)

    def test_garbage_stdin_never_reads_default_profile(self):
        with tempfile.TemporaryDirectory() as home:
            sessions = os.path.join(home, ".config", "google-chrome", "Default", "Sessions")
            os.makedirs(sessions)
            with open(os.path.join(sessions, "Session_1"), "wb") as f:
                f.write(session())
            env = {"HOME": home, "PATH": os.environ["PATH"]}
            self.assertEqual(run_raw("garbage", env), (1, {"error": "unreadable"}))
            self.assertEqual(run_raw("{}", env)[0], 0)


if __name__ == "__main__":
    unittest.main()
