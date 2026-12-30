"""Writes THIRD_PARTY_LIBRARIES.md: the code libraries inside Niyeay with their licenses.

It needs Rust, `npm ci` in apps/desktop, and only the Python standard library.
Run it from anywhere, after a library was added or updated:

    python scripts/list_libraries.py
    python scripts/list_libraries.py --check

`--check` changes nothing. It fails if the file is not up to date. The script
also stops at a license it does not know, so that a person looks at it.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "apps/desktop"
OUTPUT = ROOT / "THIRD_PARTY_LIBRARIES.md"
# Licenses for packages that come without their text.
OWN_COPIES = ROOT / "scripts/licenses"
# Niyeay is made for Windows and for Macs with an Apple chip.
TARGETS = ("x86_64-pc-windows-msvc", "aarch64-apple-darwin")

# Known licenses, with words that only their own text contains. If a library
# offers several, the first one here is used.
LICENSES = {
    "Apache-2.0": ("Apache License 2.0", "Apache License"),
    "MIT": ("MIT License", "Permission is hereby granted, free of charge"),
    "Zlib": ("zlib License", "This software is provided 'as-is'"),
    "BSD-3-Clause": ("BSD 3-Clause License", "Redistribution and use in source and binary forms"),
    "Unicode-3.0": ("Unicode License v3", "UNICODE LICENSE V3"),
    "MPL-2.0": ("Mozilla Public License 2.0", "Mozilla Public License"),
}
LICENSE_FILE = re.compile(r"licen[sc]e|copying|unlicense", re.IGNORECASE)
# These have no text of their own, but belong to the same project as another one.
SAME_PROJECT = {
    "alloc-stdlib": "alloc-no-stdlib",
    "block2": "objc2",
    "objc2-encode": "objc2",
    "objc2-foundation": "objc2",
    "webview2-com-sys": "webview2-com",
}
# Tailwind only runs while building, but writes part of the styles.
ALSO_IN_PAGES = ("tailwindcss",)


@dataclass(frozen=True)
class Library:
    name: str
    version: str
    license: str
    folder: Path
    home: str


def run(*command: str, folder: Path = ROOT) -> str:
    program = shutil.which(command[0]) or command[0]
    done = subprocess.run([program, *command[1:]], cwd=folder, capture_output=True, check=True)
    return done.stdout.decode("utf-8")


def rust_libraries() -> list[Library]:
    """The crates that become part of the program, without tools for building."""
    targets = [part for target in TARGETS for part in ("--target", target)]
    scope = ("--locked", *targets, "--edges", "normal,no-proc-macro")
    tree = run("cargo", "tree", "--package", "desktop", *scope, "--prefix", "none", "--format", "{p}")
    used = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    metadata = json.loads(run("cargo", "metadata", "--format-version", "1", "--locked"))
    libraries = []
    for package in metadata["packages"]:
        is_used = (package["name"], "v" + package["version"]) in used
        if is_used and package["source"] is not None:
            folder = Path(package["manifest_path"]).parent
            home = package["repository"] or f"https://crates.io/crates/{package['name']}"
            license = package["license"] or ""
            libraries.append(Library(package["name"], package["version"], license, folder, home))
    return libraries


def page_libraries() -> list[Library]:
    """The npm packages that become part of the pages."""
    tree = json.loads(run("npm", "ls", "--omit=dev", "--all", "--json", folder=APP))
    names = set(ALSO_IN_PAGES)

    def collect(dependencies: dict[str, dict]) -> None:
        for name, package in dependencies.items():
            names.add(name)
            collect(package.get("dependencies", {}))

    collect(tree.get("dependencies", {}))
    libraries = []
    for name in names:
        folder = APP / "node_modules" / name
        package = json.loads((folder / "package.json").read_text(encoding="utf-8"))
        home = f"https://www.npmjs.com/package/{name}"
        libraries.append(Library(name, package["version"], package["license"], folder, home))
    return libraries


def offered_licenses(expression: str) -> list[list[str]]:
    """The known licenses in an expression. One of each inner list must be followed.

    `(MIT OR Apache-2.0) AND Zlib` gives `[["Apache-2.0", "MIT"], ["Zlib"]]`.
    """
    result = []
    for part in expression.replace("/", " OR ").split(" AND "):
        offered = {name.strip(" ()") for name in part.split(" OR ")}
        known = [name for name in LICENSES if name in offered]
        if not known:
            raise ValueError(f"no known license in “{expression}”")
        result.append(known)
    return result


def license_text(library: Library, license: str, folders: dict[str, Path]) -> str | None:
    """The text that came with the library, or None if it is missing."""
    if license == "Apache-2.0":
        # Niyeay has the same license, so its text is already there.
        return ""
    name = SAME_PROJECT.get(library.name, library.name)
    files = [OWN_COPIES / f"{name}.txt"]
    for folder in (library.folder, folders.get(name)):
        if folder is not None:
            files += sorted(f for f in folder.iterdir() if LICENSE_FILE.search(f.name))
    for file in files:
        if file.is_file():
            text = file.read_text(encoding="utf-8-sig")
            if LICENSES[license][1].lower() in " ".join(text.split()).lower():
                return "\n".join(line.rstrip() for line in text.strip().splitlines())
    return None


def check_notice(library: Library) -> None:
    """The Apache License asks to pass on a NOTICE file."""
    if any(f.name.lower().startswith("notice") for f in library.folder.iterdir()):
        raise ValueError("has a NOTICE file, which must be passed on")


def names(libraries: list[Library]) -> str:
    ordered = sorted(libraries, key=lambda library: (library.name.lower(), library.version))
    return ", ".join(f"{library.name} {library.version}" for library in ordered)


def document(libraries: list[Library]) -> str:
    folders = {library.name: library.folder for library in libraries}
    # license -> text without line breaks -> (text, libraries)
    texts: defaultdict[str, dict[str, tuple[str, list[Library]]]] = defaultdict(dict)
    problems = []
    for library in sorted(libraries, key=lambda library: (library.name.lower(), library.version)):
        try:
            check_notice(library)
            for offered in offered_licenses(library.license):
                found = ((name, license_text(library, name, folders)) for name in offered)
                license, text = next((f for f in found if f[1] is not None), (None, None))
                if license is None or text is None:
                    raise ValueError(f"no text for {' or '.join(offered)}")
                texts[license].setdefault(" ".join(text.split()), (text, []))[1].append(library)
        except ValueError as problem:
            problems.append(f"{library.name} {library.version}: {problem}")
    if problems:
        sys.exit("\n".join(problems))

    lines = [
        "# Libraries inside Niyeay",
        "",
        "Written by `scripts/list_libraries.py`. Do not change it by hand.",
        "Other works, such as the word list, are in `THIRD_PARTY_NOTICES.md`.",
        "Some of the libraries are only in the version for Windows or only in the one for the Mac.",
    ]
    for license, (title, _) in LICENSES.items():
        if license not in texts:
            continue
        lines += ["", f"## Libraries: {title}"]
        for text, users in texts[license].values():
            lines += ["", names(users)]
            if license == "Apache-2.0":
                lines += ["", "The text is the same as the license of Niyeay, in the file `LICENSE`."]
            if license == "MPL-2.0":
                lines += ["", "Used without changes. The source code is here:"]
                lines += [library.home for library in users]
            if text:
                lines += ["", *(f"> {line}".rstrip() for line in text.splitlines())]
    return "\n".join(lines) + "\n"


def main(arguments: list[str]) -> None:
    if arguments not in ([], ["--check"]):
        sys.exit(__doc__)
    libraries = rust_libraries() + page_libraries()
    text = document(libraries)
    if not arguments:
        OUTPUT.write_text(text, encoding="utf-8", newline="\n")
        print(f"{len(libraries)} libraries")
    elif not OUTPUT.is_file() or OUTPUT.read_text(encoding="utf-8") != text:
        sys.exit(f"{OUTPUT.name} is not up to date. Run scripts/list_libraries.py.")
    else:
        print(f"{OUTPUT.name} is up to date")


if __name__ == "__main__":
    main(sys.argv[1:])
