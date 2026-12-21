+++
title = "Environments, packaging and locks"
npc = "Master Odette Pinwell"
hello = [
  "Come in, but wipe your boots. Every project in this workshop has its own bench, and one bench's tools never end up in another's drawer.",
  "Today you learn to create an environment, to declare what a project needs, to lock versions with hashes and to distrust a name that is almost right.",
]
after = "Clean bench. One environment per project, exact versions in what you deploy and a lock with hashes, so that tomorrow installs what today did."

[techniques.one-environment-per-project]
name = "One environment per project"
desc = "Create a `.venv` for each project and install only into it. One project's packages cannot upgrade or break another's, and the system Python stays untouched."

[techniques.lock-with-hashes]
name = "Lock with hashes"
desc = "Commit a lock that records each package, its exact version and the SHA-256 of its files. The install refuses a file that has changed."

[techniques.exact-versions-for-applications]
name = "Exact versions for applications"
desc = "A deployed application installs exact versions, taken from the lock. Ranges stay in `pyproject.toml`, and an upgrade becomes a reviewed change, never a surprise."
+++

# Virtual environments

- A virtual environment is a folder with its own packages.
- Installing into the system Python mixes projects and can break the system.
- `sys.prefix` differing from `sys.base_prefix` shows an environment.

## ideia.md

```md
# Virtual environments
- `python3 -m venv .venv` creates a virtual environment: a folder with its own Python and `site-packages`, where installed packages live.
- `source .venv/bin/activate` puts the environment's `bin` first on `PATH`. Activating is a convenience: calling `.venv/bin/python3` directly does the same.
- `pip` is Python's package installer. Without an environment, it writes into a place that every project shares.
- Many systems mark their Python as `externally-managed` (PEP 668). There `pip install` stops with an error, so that system tools are not broken.
- `ensurepip` puts `pip` into an existing Python, and `sysconfig` shows how it was built; neither creates an environment.
- `.venv` is disposable. It does not go into git: recreate it from what the project declares.
- See the Python docs, "Virtual Environments and Packages", and PEP 668.
```

```notes
2 = "One command, one folder per project."
3 = "Activation only changes `PATH`."
5 = "The system protects its own Python."
```

## venv_check.py

```python
import sys


def in_virtual_environment() -> bool:
    return sys.prefix != sys.base_prefix


print("virtual environment:", in_virtual_environment())
print("version:", f"{sys.version_info.major}.{sys.version_info.minor}")
```

```output
virtual environment: True
version: 3.15
```

```notes
5 = "In an environment, `sys.prefix` is the `.venv` folder; `base_prefix` is the interpreter it came from."
```

## create_env.sh

```bash
python3 -m venv .venv
source .venv/bin/activate
python3 -m pip install "pytest==9.2.0"
deactivate
```

```notes
3 = "`python3 -m pip` installs for exactly that interpreter."
4 = "Restores the previous `PATH`."
```

## shared_env_incident.log

{{quiz:c1-incident-1}}

# pyproject.toml

- `pyproject.toml` describes the project in one file (PEP 621).
- `[build-system]` says who packages it; dependency groups keep development tools apart.
- `requires-python` and `dependencies` are the contract.

## ideia.md

```md
# pyproject.toml
- The `[project]` table (PEP 621) holds `name`, `version`, `requires-python` and `dependencies`.
- `dependencies` holds ranges, such as `httpx>=0.29,<0.30`: the minimum that works and a ceiling before the next release that may break.
- `[build-system]` picks the build backend, such as `hatchling`, which turns the code into an installable package.
- `[dependency-groups]` (PEP 735) lists what only development uses, such as tests and lint. Those groups stay out of the published package's metadata.
- `[project.scripts]` creates a command: `name = "module:function"`.
- `uv add httpx` edits the file and the lock together; `uv add --dev pytest` uses the `dev` group.
- See the Python Packaging User Guide, "Writing your pyproject.toml".
```

```notes
2 = "The standard metadata table."
3 = "Ranges here, exact versions in the lock."
5 = "Development tools do not reach your users."
```

## pyproject.toml

```toml
[project]
name = "shop"
version = "1.2.0"
requires-python = ">=3.15"
dependencies = ["httpx>=0.29,<0.30"]

[project.scripts]
shop = "shop.cli:main"

[dependency-groups]
dev = ["pytest>=9", "ruff>=0.17"]

[build-system]
requires = ["hatchling"]
build-backend = "hatchling.build"
```

```notes
4 = "The interpreters this project accepts."
8 = "Installing creates the command `shop`, which calls `main`."
11 = "A group, not part of the package."
15 = "Who builds the wheel."
```

## read_project.py

```python
import tomllib

TEXT = """
[project]
name = "shop"
requires-python = ">=3.15"
dependencies = ["httpx>=0.29,<0.30"]

[dependency-groups]
dev = ["pytest>=9"]
"""

data = tomllib.loads(TEXT)
print(data["project"]["name"])
print(data["project"]["dependencies"])
print(sorted(data["dependency-groups"]))
```

```output
shop
['httpx>=0.29,<0.30']
['dev']
```

```notes
1 = "The standard library reads TOML."
16 = "Each key of the table is one group."
```

# Locks with hashes

- Ranges say what is accepted; the lock says what was chosen.
- The lock keeps exact versions and hashes of every package, indirect ones too.
- Applications deploy the lock.

## ideia.md

```md
# Locks with hashes
- A lock records, for every package, including those that came along as dependencies, the exact version and the SHA-256 of each file.
- `uv lock` writes `uv.lock`. `uv sync --locked` installs what it says and fails when the lock no longer matches `pyproject.toml`.
- `pylock.toml` (PEP 751) is the standard lock format; `uv export --format pylock.toml` writes it.
- `pip install --require-hashes -r requirements.txt` demands every package with `==` and a hash, indirect ones included. It is not `--require-virtualenv`, which only refuses to install outside an environment.
- A deployed application uses exact versions. A library publishes ranges, so it does not fight whoever installs it.
- Upgrading is a commit: change the lock, run the tests, review the diff.
- In Lambdaria, the root `Cargo.toml` has ranges and `Cargo.lock` locks the choice (ADR 001); the Python pins live in `crates/content/data/python-examples/`.
- See the uv docs, "Locking and syncing", the pip docs, "Secure installs", and PEP 751.
```

```notes
2 = "Versions and hashes, for all of them."
3 = "A stale lock is an error, not a silent update."
5 = "One missing hash stops the install."
6 = "Applications and libraries differ."
```

## versions.py

```python
from importlib.metadata import PackageNotFoundError, version

for name in ("pytest", "pluggy", "missing-package"):
    try:
        print(name, version(name))
    except PackageNotFoundError:
        print(name, "not installed")
```

```output
pytest 9.2.0
pluggy 1.7.0
missing-package not installed
```

```notes
5 = "Reads the version actually installed in this environment."
3 = "`pluggy` came along with `pytest`; a lock records it too."
```

## lock_commands.sh

```bash
uv lock
uv sync --locked
uv export --format requirements.txt -o requirements.txt
python3 -m pip install --require-hashes -r requirements.txt
```

```notes
2 = "In CI: fail if the lock is stale."
3 = "Writes pinned versions with hashes for plain pip."
```

## requirements.txt

{{quiz:c3-trap-1}}

## new_major_incident.log

{{quiz:c3-incident-1}}

# Entry points and scripts

- `python3 -m module` runs a module by name.
- A script can declare its own dependencies in comments (PEP 723).
- `uv run` builds the script's environment.

## ideia.md

```md
# Entry points and scripts
- `python3 -m http.server` runs a module that the interpreter finds. With `-m`, the tool runs in the Python you picked. Do not mix it up with `-c`, which runs the given text, or `-W error`, which turns warnings into errors.
- A package may have `__main__.py`, which runs with `python3 -m package`.
- A one-file script can declare what it needs in a comment block between `# /// script` and `# ///` (PEP 723): `requires-python` and `dependencies`.
- To `python3` the block is just a comment. Tools such as `uv run` read it and build an environment for the script.
- `uv add --script report.py httpx` writes the dependency into the block.
- See PEP 723, "Inline script metadata".
```

```notes
2 = "`-m` picks the interpreter that runs the tool."
5 = "Plain Python ignores it."
```

## report.py

```python
# /// script
# requires-python = ">=3.15"
# dependencies = ["httpx>=0.29,<0.30"]
# ///
import tomllib
from pathlib import Path

lines = Path(__file__).read_text().splitlines()
start = lines.index("# /// script") + 1
end = lines.index("# ///")
block = "\n".join(line.removeprefix("# ") for line in lines[start:end])
meta = tomllib.loads(block)
print(meta["requires-python"])
print(meta["dependencies"])
```

```output
>=3.15
['httpx>=0.29,<0.30']
```

```notes
1 = "The block starts here; a tool looks for this line."
11 = "Without the `# `, the block is plain TOML."
```

## cron_script_incident.log

{{quiz:c4-incident-1}}

## run_script.sh

```bash
uv run report.py
uv add --script report.py rich
python3 -m venv --help
```

```notes
1 = "Builds an environment from the block, then runs the script."
3 = "Any module with a command line runs this way."
```

# Extra: wheels and the supply chain

- A wheel is a built package; an sdist is source that still has to be built.
- Building an sdist executes code.
- Look-alike names and swapped files are real risks.

## ideia.md

```md
# Wheels and the supply chain
- A wheel (`.whl`) comes already built: installing it copies files. Its name says which Python and platform it serves.
- An sdist (`.tar.gz`) is source. Installing it runs the build backend, which means package code on your machine.
- Typosquatting: someone publishes a name that looks like a popular one and waits for a typo. Check the name before you add it.
- The hash in the lock guarantees the file is the one that was locked. It does not say the package is honest: reviewing newcomers does.
- `pip install --only-binary :all:` refuses sdists.
- `--index-url` replaces the default index with another one.
- `--extra-index-url` adds an index to PyPI, and `pip` picks the highest release among all of them. A stranger can publish your internal package's name on PyPI (dependency confusion).
- See the pip docs, "Secure installs".
```

```notes
3 = "Installing can run code."
5 = "Same bytes, not proven good."
```

## wheel_name.py

```python
filename = "shop_util-1.4.0-py3-none-any.whl"
name, ver, python, abi, platform = filename.removesuffix(".whl").split("-")
print(name, ver)
print(python, abi, platform)
print("runs on any system:", platform == "any")
```

```output
shop_util 1.4.0
py3 none any
runs on any system: True
```

```notes
2 = "Five parts: name, version, Python tag, ABI tag, platform tag."
5 = "Pure Python: no compiled code."
```

## check_hash.py

```python
import hashlib

original = b"the package content"
locked = hashlib.sha256(original).hexdigest()

for received in (b"the package content", b"the package content!"):
    matches = hashlib.sha256(received).hexdigest() == locked
    print(len(received), "ok" if matches else "REFUSED")
```

```output
19 ok
20 REFUSED
```

```notes
4 = "The value the lock stores."
7 = "One extra byte gives a different hash."
```

## install_internal.sh

{{quiz:c5-trap-1}}

## lookalike_incident.log

{{quiz:c5-incident-1}}
