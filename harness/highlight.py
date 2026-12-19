"""Syntax highlighting for the case pages' code, at build time: `highlight(code, path)` is the
code as HTML, escaped, its tokens in <span>s whose classes style.css colours:

  c comment (and a Python docstring), s string, n number, k keyword, b a constant (true, None,
  self, an ALL_CAPS name, a Lean name quoted),
  t a type (a Capitalised name), f a function called or defined, m a macro or an attribute.

A language is told by the file's extension: Rust (.rs), Python (.py), Rhai (.rhai),
Firmament (.firmament), Solvent (.sv), Lean 4 (.lean) and JSON (.json); any other file comes back
escaped and nothing more.

JSON is laid out anew before it is marked (`json_layout`): a file written by a serialiser, one
number to a line (Concrete's recipes, `json.dump(indent=1)`), is read as the value it is and
written back to WIDTH columns, each number as the file spells it.  Its marks: p a key, f an
operation (an array's first element, a word: `["draai", …]`), m a formula (a string that starts
with `=`), s any other string, n a number, b true, false and null.  A file that is not JSON is
lexed as it stands.
`loc(code, path)` counts its lines of code by the same lexers, leaving out comments; JSON's as it
is laid out, the lines shown. A lexer here is a
list of patterns tried in order at each place, not a parser: it knows strings and comments from
code, and names by their spelling and by whether a `(` follows them (in Lean, which applies a
function without one, by whether a `def` or the like declares them). Standard library only."""
import html
import json
import os
import re

RUST_KEYWORDS = """as async await break const continue crate dyn else enum extern fn for if impl in
    let loop match mod move mut pub ref return static struct super trait type unsafe use where
    while""".split()
PYTHON_KEYWORDS = """and as assert async await break class continue def del elif else except
    finally for from global if import in is lambda nonlocal not or pass raise return try while
    with yield""".split()
RHAI_KEYWORDS = """as break catch const continue do else export fn for if import in let loop
    private return switch throw try until while""".split()
SOLVENT_KEYWORDS = """use unit param component in repeat cycle ring about as when claim fix private
    construction preview some not and or over at next prev""".split()
LEAN_KEYWORDS = """def theorem lemma abbrev instance structure class inductive where extends deriving
    namespace section end open import export variable universe let have show from fun λ do
    return if then else match with for in unless mut try catch finally break continue by at calc
    private protected noncomputable partial unsafe macro syntax macro_rules notation infix infixl
    infixr prefix postfix set_option attribute local scoped termination_by decreasing_by mutual
    example opaque axiom""".split()
# The keywords after which a Lean name is one being declared: a function, `f`, unless it is a type.
LEAN_DECLARES = "def theorem lemma abbrev instance opaque axiom".split()

NUMBER = r"\b(?:0[xob][0-9a-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*|\.(?![.\w]))?(?:[eE][+-]?\d[\d_]*)?)"
BLOCK = r"/\*[\s\S]*?\*/"
DQ = r'"(?:\\[\s\S]|[^"\\])*"'  # may span lines, as Rust's and Rhai's do


def lexer(rules, keywords, constants, declares=None):
    """A language's lexer: its token patterns, its keywords and constants, and `declares`, the
    keywords after which a name is a function defined, for a language whose calls take no `(`
    (None for one whose calls do, where a `(` after a name makes it a function)."""
    return re.compile("|".join(f"(?P<{name}>{pattern})" for name, pattern in rules)), \
        frozenset(keywords), frozenset(constants), \
        None if declares is None else frozenset(declares)


# A Lean name: letters (Greek too, but not λ, Π or Σ), digits, `_`, `'`, `!` and `?` (not as `!=`
# or `?=`), or any text in «»; its parts joined by dots (`Net.between`, `LeanKernel.Ellipsoid`).
LEAN_PART = r"(?:«[^»\n]*»|(?![λΠΣ])[^\W\d](?:[\w']|[!?](?!=))*)"


LEXERS = {
    ".rs": lexer([
        ("c", r"//[^\n]*|" + BLOCK),
        ("s", r'b?r(?P<hashes>#*)"[\s\S]*?"(?P=hashes)|b?' + DQ
              + r"|b?'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'"),
        ("m", r"#!?\[[^\]\n]*\]|\b[a-z_]\w*!(?!=)"),
        ("lifetime", r"'[A-Za-z_]\w*"),
        ("n", NUMBER + r"(?:_?(?:f32|f64|[iu](?:8|16|32|64|128|size)))?"),
        ("id", r"[A-Za-z_]\w*"),
    ], RUST_KEYWORDS, ["true", "false", "self", "Self"]),
    ".py": lexer([
        ("c", r"#[^\n]*"),
        ("s", r"(?i:[rbuf]{0,2})(?:\"\"\"[\s\S]*?\"\"\"|'''[\s\S]*?'''"
              r"|\"(?:\\.|[^\"\\\n])*\"|'(?:\\.|[^'\\\n])*')"),
        ("m", r"(?m:^[ \t]*@[\w.]+)"),
        ("n", NUMBER + "j?"),
        ("id", r"[A-Za-z_]\w*"),
    ], PYTHON_KEYWORDS, ["True", "False", "None", "self", "cls"]),
    ".rhai": lexer([
        ("c", r"//[^\n]*|" + BLOCK),
        ("s", DQ + r"|`[^`]*`|'(?:\\.|[^'\\\n])'"),
        ("n", NUMBER),
        ("id", r"[A-Za-z_]\w*"),
    ], RHAI_KEYWORDS, ["true", "false", "this"]),
    ".firmament": lexer([
        ("c", r"//[^\n]*|" + BLOCK),
        ("s", DQ),
        ("n", NUMBER + r"(?:[a-zA-Z]+\b)?"),  # a length or an angle with its unit: 5mm, 90deg
        ("id", r"[A-Za-z_]\w*"),
    ], [], ["true", "false"]),
    ".sv": lexer([
        ("c", r"//[^\n]*|" + BLOCK),
        ("s", DQ),
        ("n", NUMBER + r"(?:[a-zA-Z]+\b)?"),  # a length or an angle with its unit: 5mm, 90deg
        ("id", r"[A-Za-z_]\w*"),
    ], SOLVENT_KEYWORDS, ["true", "false"]),
    ".lean": lexer([
        # A block comment may hold one more within it; a doc comment (`/--`, `/-!`) is one too.
        ("c", r"--[^\n]*|/-(?:[^-/]|-(?!/)|/(?!-)|/-[\s\S]*?-/)*-/"),
        ("s", r'r(?P<hashes>#*)"[\s\S]*?"(?P=hashes)|(?:[sfm]!)?' + DQ
              + r"|'(?:\\(?:x[0-9a-fA-F]{2}|u[0-9a-fA-F]{4}|.)|[^'\\\n])'"),
        ("m", r"@\[[^\]\n]*\]|#[a-z_]\w*"),  # an attribute, a command (`#eval`); not `#[`
        ("b", r"`" + LEAN_PART + r"(?:\." + LEAN_PART + r")*"),  # a name quoted: `Nat.add
        ("n", NUMBER),
        ("id", LEAN_PART + r"(?:\." + LEAN_PART + r")*"),
    ], LEAN_KEYWORDS, ["true", "false", "sorry"], LEAN_DECLARES),
    # JSON that will not parse, lexed as it stands; JSON that does is laid out (json_layout)
    ".json": lexer([
        ("s", DQ),
        ("n", r"-?" + NUMBER),
        ("id", r"[A-Za-z_]\w*"),
    ], [], ["true", "false", "null"]),
}

# JSON is laid out to this many columns, the width of the code in this repository
WIDTH = 100
# an operation's name: the word an array starts with (`["schuif", [0, 0, 5]]`)
OPERATION = re.compile(r"[A-Za-z_][\w.]*\Z")


class _Number(str):
    """A JSON number as its file spells it (`0.0`, `1e-05`), so that laying it out changes none."""


class _Object(list):
    """A JSON object as its (key, value) pairs, in order, a key repeated kept."""


def _parse(code):
    """The JSON value `code` holds, its numbers spelled as written, or None if it holds none."""
    try:
        return json.loads(code, parse_int=_Number, parse_float=_Number,
                          parse_constant=_Number, object_pairs_hook=_Object)
    except ValueError:
        return None


def _flat(v, head=False):
    """Value `v` on one line, as (text, class) pieces; `head` marks it the first element of an
    array, where a word names an operation."""
    if isinstance(v, _Object):
        out = [("{", None)]
        for i, (key, x) in enumerate(v):
            out += [(", " if i else "", None), (json.dumps(key, ensure_ascii=False), "p"),
                    (": ", None)] + _flat(x)
        return out + [("}", None)]
    if isinstance(v, list):
        out = [("[", None)]
        for i, x in enumerate(v):
            out += [(", " if i else "", None)] + _flat(x, i == 0)
        return out + [("]", None)]
    if isinstance(v, _Number):
        return [(str(v), "n")]
    if isinstance(v, str):
        cls = "f" if head and OPERATION.match(v) else "m" if v.startswith("=") else "s"
        return [(json.dumps(v, ensure_ascii=False), cls)]
    return [(json.dumps(v), "b")]  # true, false, null


def _width(pieces):
    return sum(len(t) for t, _ in pieces)


def _scalar(v):
    return not isinstance(v, list)  # an _Object is a list


def _packed(v):
    """Whether array `v` is laid out packed, as many elements to a line as fit: numbers, or
    tuples of them (points, knots)."""
    return all(_scalar(x) or (isinstance(x, list) and not isinstance(x, _Object)
                              and all(_scalar(y) for y in x)) for x in v)


def _layout(v, col, indent, tail, head=False):
    """Value `v` laid out from column `col`, its lines broken at `indent`, with `tail` columns
    after it on its last line (a comma, closing brackets): on one line where it fits in WIDTH;
    else an array of numbers or points packed, its rows under its first element; else an element
    or a key to a line, an operation's name kept beside its `[`."""
    flat = _flat(v, head)
    if not isinstance(v, list) or not v or col + _width(flat) + tail <= WIDTH:
        return flat
    inner = indent + 2
    if isinstance(v, _Object):
        out = [("{", None)]
        for i, (key, x) in enumerate(v):
            k = json.dumps(key, ensure_ascii=False)
            last = i == len(v) - 1
            out += [("\n" + " " * inner, None), (k, "p"), (": ", None)]
            out += _layout(x, inner + len(k) + 2, inner, 0 if last else 1)
            out += [] if last else [(",", None)]
        return out + [("\n" + " " * indent + "}", None)]
    if _packed(v):
        # numpy's way: the rows under the first element, unless that is too far right to leave
        # room, when they start a line of their own
        hug = col + 1 <= WIDTH // 2
        at = col + 1 if hug else inner
        out = [("[", None)] if hug else [("[\n" + " " * at, None)]
        x0 = at
        for i, x in enumerate(v):
            last = i == len(v) - 1
            reserve = (1 + tail if hug else 0) if last else 1
            pieces = _flat(x, i == 0)
            if x0 > at and x0 + 2 + _width(pieces) + reserve > WIDTH:
                out.append((",\n" + " " * at, None))
                x0 = at
            elif x0 > at:
                out.append((", ", None))
                x0 += 2
            if x0 == at:  # too wide for a row of its own only: a point longer than the line
                pieces = _layout(x, x0, at, reserve, i == 0)
            out += pieces
            # after an element broken over lines, the next starts a row of its own
            x0 = WIDTH if any("\n" in t for t, _ in pieces) else x0 + _width(pieces)
        return out + [("]" if hug else "\n" + " " * indent + "]", None)]
    out = [("[", None)]
    rest = v
    if isinstance(v[0], str) and OPERATION.match(v[0]):
        out += _flat(v[0], True)
        rest = v[1:]
        if not rest:
            return out + [("]", None)]
        out.append((",", None))
    x0 = None  # the column after the last of a run of numbers and words on one line, or None
    for i, x in enumerate(rest):
        last = i == len(rest) - 1
        reserve = 0 if last else 1
        if _scalar(x) and not isinstance(x, _Object):
            pieces = _flat(x)
            if x0 is not None and x0 + 1 + _width(pieces) + reserve <= WIDTH:
                out.append((" ", None))
                x0 += 1
            else:
                out.append(("\n" + " " * inner, None))
                x0 = inner
            out += pieces
            x0 += _width(pieces)
        else:
            out.append(("\n" + " " * inner, None))
            out += _layout(x, inner, inner, reserve)
            x0 = None
        if not last:
            out.append((",", None))
            x0 = None if x0 is None else x0 + 1
    return out + [("\n" + " " * indent + "]", None)]


def json_layout(code):
    """JSON `code` laid out to WIDTH columns as (text, class) pieces, or None if it is not JSON."""
    v = _parse(code)
    if v is None:
        return None
    return _layout(v, 0, 0, 0) + [("\n", None)]


def kind(name, after, keywords, constants, calls=True):
    """The class of the name `name`, `after` the code that follows it.  A dotted name (Lean's
    `Net.between`) is classed by its last part.  `calls` is False for a language whose calls take
    no `(`, which leaves a name with one after it plain."""
    if name in keywords:
        return "k"
    if name in constants:
        return "b"
    last = name.rsplit(".", 1)[-1].strip("«»")
    if not last:
        return None
    if len(last) > 1 and last.isupper():
        return "b"
    if last[0].isupper():
        return "t"
    if calls and after.lstrip(" ").startswith("("):
        return "f"
    return None


def tokens(code, lex):
    """Each token of `code` by the lexer `lex`, in order: (start, end, class), the class one of the
    module docstring's or None for a plain name. A Python docstring is prose: a comment, `c`."""
    pattern, keywords, constants, declares = lex
    previous, after = None, 0  # the last name and where it ends, for `declares`
    for match in pattern.finditer(code):
        start, end = match.span()
        text = match.group()
        cls = next(c for c in ("c", "s", "m", "lifetime", "b", "n", "id")
                   if c in match.re.groupindex and match.group(c) is not None)
        if cls == "lifetime":
            cls = "m"
        elif cls == "id":
            cls = kind(text, code[end:end + 40], keywords, constants, declares is None)
            if declares and cls is None and previous in declares \
                    and not code[after:start].strip():
                cls = "f"
        elif cls == "s" and text.startswith(('"""', "'''")) \
                and not code[code.rfind("\n", 0, start) + 1:start].strip():
            cls = "c"
        previous, after = (text, end) if match.group("id") is not None else (None, end)
        yield start, end, cls


def loc(code, path):
    """The lines of `code` that hold code: not blank, and not only comment (or a Python
    docstring). A file in no language known here counts its lines that are not blank."""
    ext = os.path.splitext(path)[1]
    laid = json_layout(code) if ext == ".json" else None
    if laid is not None:
        code = "".join(t for t, _ in laid)
    lex = None if laid is not None else LEXERS.get(ext)
    if lex:
        kept, at = [], 0
        for start, end, cls in tokens(code, lex):
            if cls == "c":  # left out, its line breaks kept
                kept += [code[at:start], "\n" * code.count("\n", start, end)]
                at = end
        kept.append(code[at:])
        code = "".join(kept)
    return sum(1 for line in code.splitlines() if line.strip())


def highlight(code, path):
    ext = os.path.splitext(path)[1]
    laid = json_layout(code) if ext == ".json" else None
    if laid is not None:
        return "".join(f"<span class={cls}>{html.escape(t)}</span>" if cls else html.escape(t)
                       for t, cls in laid if t)
    lex = LEXERS.get(ext)
    if not lex:
        return html.escape(code)
    out, at = [], 0
    for start, end, cls in tokens(code, lex):
        out.append(html.escape(code[at:start]))
        token = html.escape(code[start:end])
        out.append(f"<span class={cls}>{token}</span>" if cls else token)
        at = end
    out.append(html.escape(code[at:]))
    return "".join(out)
