import hashlib
import importlib.util
import json
import pathlib
import sys

spec = importlib.util.spec_from_file_location("g", sys.argv[1])
g = importlib.util.module_from_spec(spec)
spec.loader.exec_module(g)
header = g.HEADER.read_text(encoding="utf-8")
laws, functions = g.parse_header(header)
g.attach_comments(header, functions)
d = dict(g.sources(laws, functions))
try:
    lang, foot = g.load_pages()
    d["README"] = g.readme_text(laws, functions, lang, foot, g.intro_paragraph())
except Exception as e:
    d["README"] = "ERR " + repr(e)
pathlib.Path(sys.argv[2]).write_text(json.dumps(d, sort_keys=True))
print(len(d), hashlib.sha256(json.dumps(d, sort_keys=True).encode()).hexdigest())
