#!/usr/bin/env python3
"""Machine acceptance for the install, play, uninstall roundtrip (0.6-am).

The 0.6 exit asks that a machine installs, plays, saves state, and uninstalls
cleanly. The release workflow already covers install and play. This covers the
end of that sentence, which nothing tested: that uninstalling removes the
program, removes its human launcher, and keeps the player.

The uninstaller prints "Your play history stays" as it finishes. That is a
promise made to someone deciding whether it is safe to remove this, and until
now it was only a sentence. Here it is checked: every player-owned file is
hashed before the uninstall and must still be present and byte-identical after,
while the install root and installer-owned platform launchers must be gone.

`numinous uninstall` returns as soon as the helper is started. This waits for
that process to exit, requires it to say the helper will continue, and then
waits separately for the installation to disappear. On Windows the helper
inherits a capturing parent's pipes, so waiting for end of stdout would wait
for the helper instead.

On Windows the Installed Apps registration is a HKCU key. Overriding
USERPROFILE does not move that key, so this saves it before install and
writes it back after the helper finishes. A roundtrip must not leave the
signed-in user's entry pointed at the temporary install.

All five of the files the promise names must be there before the uninstall
runs, not merely one of them. Playing a room writes the journey and nothing
else, so for a long time this proved a third of the promise and reported it as
the whole thing. A scored game now writes the scoreboard too, and the Cairn
drafts, journal, and settings are seeded directly, since a short roundtrip
cannot earn or exercise each of those paths.

Run from a clone with a packaged archive:

    python scripts/uninstall-roundtrip.py \\
        --release-archive dist/numinous-v0.3.0-alpha.2-x86_64-unknown-linux-gnu.tar.gz

Linux and macOS archives are `.tar.gz`; Windows ones are `.zip`. Either works,
since the platform decides which installer runs.

Nightly packages an archive of its own and runs this against it, so a change
that breaks uninstalling is caught the next morning rather than at the next
tag. The release workflow still runs it too, against the artifact it is
actually about to publish, which is the only run that proves the shipped thing.

This is machine evidence for one platform per run, the one it executes on. It
says nothing about a genuinely clean machine, about signing, or about the
window opening, which are separate 0.6 gates.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / ".agent" / "tester-cohort" / "uninstall-roundtrip"

# Files the player owns. The uninstaller names these as the ones it keeps, so
# these are exactly what the promise covers.
PLAYER_STATE = (
    ".numinous-journey",
    ".numinous-scores",
    ".numinous-cairn",
    ".numinous-journal",
    ".numinous-preferences",
)

# The installer writes this key in the signed-in user's hive. A profile
# override does not redirect HKCU, so the roundtrip saves and restores it.
WINDOWS_UNINSTALL_REGISTRATION = (
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Numinous"
)
RegistryTree = tuple[dict[str, tuple[Any, int]], dict[str, "RegistryTree"]]

# A room to play so there is state worth keeping. Times Tables is a flagship
# and its render is deterministic.
PLAY_ROOM = "times-tables"


class RoundtripError(RuntimeError):
    """A step of the roundtrip did not hold."""


class SavedWindowsRegistration:
    """One Windows registry key, saved so a roundtrip can put it back.

    The installer's Installed Apps entry lives in HKCU. A profile override
    does not redirect that hive, so the roundtrip would otherwise replace
    the signed-in user's entry with the temporary install.
    """

    def __init__(self, key: str) -> None:
        self.key = key
        self._captured = False
        self._export: bytes | None = None
        self._original: RegistryTree | None = None

    def capture(self) -> None:
        """Remember the key, including the fact that it was absent."""
        if platform.system() != "Windows":
            return
        self._captured = False
        self._original = _registry_snapshot(self.key)
        self._export = (
            None if self._original is None else _export_registry_key(self.key)
        )
        if _registry_snapshot(self.key) != self._original:
            raise RoundtripError("Windows registration changed while being saved")
        self._captured = True

    def restore(self) -> None:
        """Put the captured key back. Absence is restored by deleting it."""
        if not self._captured:
            return
        if self._export is None:
            if _registry_snapshot(self.key) is not None:
                deleted = _reg(["delete", self.key, "/f"])
                if deleted.returncode != 0:
                    raise RoundtripError(
                        f"could not remove the temporary Windows registration: "
                        f"{_reg_text(deleted)}"
                    )
            if _registry_snapshot(self.key) is not None:
                raise RoundtripError("temporary Windows registration still exists")
            return
        handle, name = tempfile.mkstemp(prefix="numinous-reg-", suffix=".reg")
        os.close(handle)
        path = Path(name)
        try:
            path.write_bytes(self._export)
        except OSError as error:
            path.unlink(missing_ok=True)
            raise RoundtripError(
                "could not write the registration recovery backup; restore not attempted"
            ) from error
        try:
            imported = _reg(["import", str(path)])
            if imported.returncode != 0:
                raise RoundtripError(
                    f"could not restore the Windows registration {self.key}: "
                    f"{_reg_text(imported)}"
                )
            assert self._original is not None
            _prune_registry_additions(self.key, self._original)
            if _registry_snapshot(self.key) != self._original:
                raise RoundtripError("restored Windows registration differs from its backup")
        except (OSError, RoundtripError) as error:
            raise RoundtripError(
                f"{error}; original registration backup retained at {path}"
            ) from error
        else:
            path.unlink(missing_ok=True)


def _registry_snapshot(key: str) -> RegistryTree | None:
    """Read typed data; only a missing root key means absence, in any locale."""
    if sys.platform != "win32":
        raise RoundtripError("Windows registry inspection requires Windows")
    import winreg

    def read(handle: Any) -> RegistryTree:
        children_count, values_count, _ = winreg.QueryInfoKey(handle)
        values = {}
        children = {}
        for index in range(values_count):
            name, data, kind = winreg.EnumValue(handle, index)
            values[name] = (data, kind)
        for index in range(children_count):
            name = winreg.EnumKey(handle, index)
            with winreg.OpenKey(handle, name) as child:
                children[name] = read(child)
        return values, children

    if not key.startswith("HKCU\\"):
        raise RoundtripError("registration backup requires an HKCU key")
    try:
        handle = winreg.OpenKey(winreg.HKEY_CURRENT_USER, key[5:])
    except OSError as error:
        if error.winerror in (2, 3):
            return None
        raise RoundtripError(f"could not open Windows registration: {error}") from error
    try:
        with handle:
            return read(handle)
    except OSError as error:
        raise RoundtripError(f"could not read Windows registration: {error}") from error


def _prune_registry_additions(key: str, original: RegistryTree) -> None:
    """Remove added data after import, without deleting a captured original key."""
    if sys.platform != "win32":
        raise RoundtripError("Windows registry cleanup requires Windows")
    import winreg

    def prune(path: str, expected: RegistryTree) -> None:
        with winreg.OpenKey(
            winreg.HKEY_CURRENT_USER, path, 0, winreg.KEY_READ | winreg.KEY_WRITE
        ) as handle:
            child_count, value_count, _ = winreg.QueryInfoKey(handle)
            values = [winreg.EnumValue(handle, i)[0] for i in range(value_count)]
            children = [winreg.EnumKey(handle, i) for i in range(child_count)]
            expected_values = {name.casefold() for name in expected[0]}
            expected_children = {name.casefold(): tree for name, tree in expected[1].items()}
            for name in values:
                if name.casefold() not in expected_values:
                    winreg.DeleteValue(handle, name)
            for name in children:
                child_path = path + "\\" + name
                if name.casefold() in expected_children:
                    prune(child_path, expected_children[name.casefold()])
                else:
                    prune(child_path, ({}, {}))
                    winreg.DeleteKey(handle, name)

    try:
        prune(key[5:], original)
    except OSError as error:
        raise RoundtripError(f"could not restore Windows registration contents: {error}") from error


def _reg(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        ["reg", *args],
        capture_output=True,
        text=True,
        check=False,
    )


def _reg_text(result: subprocess.CompletedProcess[str]) -> str:
    return f"{result.stdout or ''}{result.stderr or ''}".strip()


def _export_registry_key(key: str) -> bytes:
    handle, name = tempfile.mkstemp(prefix="numinous-reg-", suffix=".reg")
    os.close(handle)
    path = Path(name)
    try:
        exported = _reg(["export", key, str(path), "/y"])
        if exported.returncode != 0:
            raise RoundtripError(
                f"could not save the Windows registration {key}: {_reg_text(exported)}"
            )
        return path.read_bytes()
    finally:
        path.unlink(missing_ok=True)


def native_tool_env(env: dict[str, str]) -> dict[str, str]:
    r"""Make sure the platform's own archive tools win on PATH.

    The installers shell out to `tar`. Run from a Unix-like shell on Windows,
    PATH can put a GNU tar first, and GNU tar reads `C:\...` as a remote
    host and fails with "Cannot connect to C:". Putting System32 in front
    resolves `tar` to the one Windows ships, which understands the paths the
    installer hands it. Everywhere else this is a no-op.
    """
    if platform.system() != "Windows":
        return env
    system32 = Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32"
    windows_modules = system32 / "WindowsPowerShell" / "v1.0" / "Modules"
    patched = dict(env)
    patched["PATH"] = str(system32) + os.pathsep + patched.get("PATH", "")
    patched["PSModulePath"] = (
        str(windows_modules) + os.pathsep + patched.get("PSModulePath", "")
    )
    return patched


def protect_private_workspace(path: Path) -> None:
    """Apply the installer's private-directory policy to one workspace.

    Windows refuses an install whose ancestor another account can replace. A
    directory created under a profile inherits replacement rights that the
    profile itself exposes only as inherit-only rules, and the ancestor check
    ignores those inherit-only rules. This calls the installer's own protect
    mode, so the roundtrip meets that check without weakening it. Other
    platforms do not walk directory ACLs.
    """
    if platform.system() != "Windows":
        return
    run(
        [
            "powershell",
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            str(ROOT / "scripts" / "install.ps1"),
            "-ProtectDirectory",
            str(path),
        ],
        dict(os.environ),
        "protect the roundtrip workspace",
    )


def isolated_profile_env(
    base: dict[str, str], profile: Path, install_root: Path
) -> dict[str, str]:
    """Return an install and player environment confined to one test profile."""
    env = dict(base)
    env["NUMINOUS_HOME"] = str(install_root)
    env["HOME"] = str(profile)
    env["USERPROFILE"] = str(profile)
    env["XDG_DATA_HOME"] = str(profile / ".local" / "share")
    if platform.system() == "Windows":
        env["APPDATA"] = str(profile / "AppData" / "Roaming")
        env["LOCALAPPDATA"] = str(profile / "AppData" / "Local")
    for variable in (
        "NUMINOUS_JOURNEY",
        "NUMINOUS_SCORES",
        "NUMINOUS_CAIRN",
        "NUMINOUS_JOURNAL",
        "NUMINOUS_PREFERENCES",
    ):
        env.pop(variable, None)
    return env


def run(
    command: list[str],
    env: dict[str, str],
    step: str,
    stdin: str | None = None,
    timeout_seconds: float = 900.0,
) -> str:
    """Run one step, giving it keystrokes only when it is meant to read any.

    `stdin` is passed through only when a caller asks for it. Handing every step
    a pipe that closes immediately would change what the installers see: a
    program that asks whether its input is a terminal gets a different answer,
    and the installers do ask, so a step that reads nothing must keep inheriting
    the stdin it would have had.
    """
    extra: dict[str, Any] = {} if stdin is None else {"input": stdin}
    try:
        result = subprocess.run(
            command,
            env=native_tool_env(env),
            capture_output=True,
            text=True,
            cwd=ROOT,
            timeout=timeout_seconds,
            **extra,
        )
    except subprocess.TimeoutExpired as error:
        raise RoundtripError(
            f"{step} exceeded {timeout_seconds:g} seconds"
        ) from error
    if result.returncode != 0:
        raise RoundtripError(
            f"{step} failed with exit {result.returncode}\n"
            f"stdout:\n{result.stdout[-2000:]}\nstderr:\n{result.stderr[-2000:]}"
        )
    return str(result.stdout)


def _pump_ready_bytes(
    pipe: Any,
    parts: list[bytes],
    lock: threading.Lock,
    stop: threading.Event,
    problems: list[BaseException],
) -> None:
    """Append bytes the process has already written, until `stop` is set.

    `BufferedReader.read` keeps calling the raw stream until its buffer is
    full or the pipe closes. A helper can hold the write end open, so that
    call would leave the text inside the buffer. A raw read returns what is
    already there and does not wait for the helper.
    """
    if pipe is None:
        return
    try:
        fd = pipe.fileno()
        os.set_blocking(fd, False)
        while True:
            try:
                chunk = os.read(fd, 65536)
            except BlockingIOError:
                if stop.is_set():
                    return
                stop.wait(0.02)
                continue
            if chunk == b"":
                return
            with lock:
                parts.append(chunk)
    except (OSError, ValueError) as error:
        with lock:
            problems.append(error)


def _captured_text(parts: list[bytes], lock: threading.Lock) -> str:
    with lock:
        data = b"".join(parts)
    return data.decode("utf-8", "replace")


def _finish_readers(
    process: subprocess.Popen[bytes],
    readers: list[threading.Thread],
    stop: threading.Event,
) -> None:
    """Stop the readers and close the pipes without waiting for a helper."""
    stop.set()
    for reader in readers:
        reader.join(timeout=2)
    for pipe in (process.stdout, process.stderr):
        if pipe is None:
            continue
        try:
            pipe.close()
        except OSError:
            pass


def run_until_the_process_exits(
    command: list[str],
    env: dict[str, str],
    step: str,
    timeout_seconds: float,
) -> str:
    """Wait until the process exits, and return the text it already wrote.

    `numinous uninstall` starts a helper and returns. On Windows that helper
    inherits every inheritable handle, including a capturing parent's pipes,
    so waiting for end of stdout waits until the helper finishes. The command
    has returned when its process exits. The helper is judged separately.

    Output is collected while the process runs, so a full pipe cannot stall
    it, and the readers stop when the process exits rather than when the
    helper closes the inherited handles.
    """
    process = subprocess.Popen(
        command,
        env=native_tool_env(env),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        cwd=ROOT,
    )
    lock = threading.Lock()
    stop = threading.Event()
    problems: list[BaseException] = []
    stdout_parts: list[bytes] = []
    stderr_parts: list[bytes] = []
    readers = [
        threading.Thread(
            target=_pump_ready_bytes,
            args=(process.stdout, stdout_parts, lock, stop, problems),
            daemon=True,
        ),
        threading.Thread(
            target=_pump_ready_bytes,
            args=(process.stderr, stderr_parts, lock, stop, problems),
            daemon=True,
        ),
    ]
    for reader in readers:
        reader.start()
    timed_out: subprocess.TimeoutExpired | None = None
    try:
        try:
            process.wait(timeout=timeout_seconds)
        except subprocess.TimeoutExpired as error:
            timed_out = error
            try:
                process.kill()
            except OSError:
                pass
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                pass
    finally:
        _finish_readers(process, readers, stop)
    stdout = _captured_text(stdout_parts, lock)
    stderr = _captured_text(stderr_parts, lock)
    if problems:
        raise RoundtripError(f"{step} could not read output: {problems[0]}") from problems[0]
    if timed_out is not None:
        raise RoundtripError(
            f"{step} exceeded {timeout_seconds:g} seconds"
        ) from timed_out
    if process.returncode != 0:
        raise RoundtripError(
            f"{step} failed with exit {process.returncode}\n"
            f"stdout:\n{stdout[-2000:]}\nstderr:\n{stderr[-2000:]}"
        )
    return stdout


def build_local_soundtrack(output_dir: Path) -> tuple[Path, Path, Path]:
    """Package a one-track soundtrack so the install needs no network.

    Without a soundtrack on disk the installer downloads the shipped one, which
    would make this gate depend on the network and on a published release. CI's
    release smoke solves it the same way, with a single track standing in for
    the full set: what is under test here is the install and uninstall, not the
    music.
    """
    radio = output_dir / "radio"
    radio.mkdir(parents=True, exist_ok=True)
    shutil.copy2(ROOT / "assets" / "radio" / "ASSET-LICENSE.txt", radio)
    tracks = sorted((ROOT / "assets" / "radio").glob("*.mp3"))
    if not tracks:
        raise RoundtripError("no radio track to package under assets/radio")
    shutil.copy2(tracks[0], radio)
    run(
        [sys.executable, str(ROOT / "scripts" / "package-release.py"),
         "--kind", "soundtrack", "--target", "all",
         "--radio-dir", str(radio), "--output-dir", str(output_dir)],
        dict(os.environ),
        "package the local soundtrack",
    )
    try:
        archive = next(output_dir.glob("numinous-v*-soundtrack.tar.gz"))
    except StopIteration:
        raise RoundtripError(
            f"packaging reported success but wrote no soundtrack under {output_dir}"
        ) from None
    return archive, Path(f"{archive}.sha256"), Path(f"{archive}.content.sha256")


def installer_command(
    archive: Path,
    checksum: Path,
    tag: str,
    soundtrack: tuple[Path, Path, Path],
    uninstall: bool,
) -> list[str]:
    """The platform's installer invocation.

    Windows ships a PowerShell installer and everything else a shell one, and
    they take differently spelled but equivalent switches.
    """
    track, track_sum, track_content = soundtrack
    if platform.system() == "Windows":
        base = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                str(ROOT / "scripts" / "install.ps1"), "-NoModifyPath"]
        if uninstall:
            return base + ["-Uninstall"]
        return base + [
            "-ReleaseArchive", str(archive),
            "-ReleaseChecksum", str(checksum),
            "-SoundtrackArchive", str(track),
            "-SoundtrackChecksum", str(track_sum),
            "-SoundtrackContentChecksum", str(track_content),
            "-ReleaseTag", tag,
        ]
    base = ["bash", str(ROOT / "scripts" / "install.sh"), "--no-modify-path"]
    if uninstall:
        return base + ["--uninstall"]
    return base + [
        "--release-archive", str(archive),
        "--release-checksum", str(checksum),
        "--soundtrack-archive", str(track),
        "--soundtrack-checksum", str(track_sum),
        "--soundtrack-content-checksum", str(track_content),
        "--release-tag", tag,
    ]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def player_state(profile: Path) -> dict[str, str]:
    """Hash every player-owned file that exists."""
    return {
        name: digest(profile / name)
        for name in PLAYER_STATE
        if (profile / name).is_file()
    }


def seed_state_not_reached_by_roundtrip(profile: Path) -> None:
    """Write player files a short noninteractive run cannot produce here.

    The Journey and scoreboard are earned above by playing. Cairn drafts open
    only at journey level 42, while journal entries and App settings need
    separate interactive paths that are not part of this install lifecycle.

    Writing them directly is the right substitute rather than a shortcut, because
    what is under test is the uninstaller, not how the file came to exist. The
    uninstaller looks at a path and decides whether to delete it; it neither
    knows nor cares which face wrote it. The fixtures use their real formats so
    a later lifecycle step can safely read them if the roundtrip grows.
    """
    fixtures = {
        ".numinous-cairn": "a visitor\tthe proof was the program\n",
        ".numinous-journal": "numinous-journal-v2\n",
        ".numinous-preferences": (
            "NUMINOUS_PREFERENCES 1\n"
            "volume_percent 45\n"
            "muted false\n"
            "era modern\n"
            "window_mode windowed\n"
        ),
    }
    for name, content in fixtures.items():
        path = profile / name
        if not path.exists():
            path.write_text(content, encoding="utf-8")


def installed_cli(install_root: Path) -> Path:
    for name in ("numinous.exe", "numinous"):
        candidate = install_root / "bin" / name
        if candidate.is_file():
            return candidate
    raise RoundtripError(f"no installed CLI under {install_root / 'bin'}")


def launcher_artifacts(profile: Path) -> tuple[Path, ...]:
    """Platform launchers created for one isolated player profile."""
    system = platform.system()
    if system == "Windows":
        return (
            profile / "Desktop" / "Numinous.lnk",
            profile
            / "AppData"
            / "Roaming"
            / "Microsoft"
            / "Windows"
            / "Start Menu"
            / "Programs"
            / "Numinous.lnk",
        )
    if system == "Darwin":
        return (
            profile / "Applications" / "Numinous.app",
            profile / "Desktop" / "Numinous.app",
        )
    return (
        profile / ".local" / "share" / "applications" / "numinous.desktop",
        profile / "Desktop" / "Numinous.desktop",
    )


def path_or_link_exists(path: Path) -> bool:
    """Return true for an existing path or a dangling symbolic link."""
    return os.path.lexists(path)


def wait_until_removed(paths: tuple[Path, ...], timeout_seconds: float = 30.0) -> None:
    """Wait for the detached maintenance helper to remove every path."""
    deadline = time.monotonic() + timeout_seconds
    while any(path_or_link_exists(path) for path in paths):
        if time.monotonic() >= deadline:
            retained = [str(path) for path in paths if path_or_link_exists(path)]
            raise RoundtripError(
                f"uninstall helper did not remove: {', '.join(retained)}"
            )
        time.sleep(0.1)


def roundtrip(
    archive: Path,
    checksum: Path,
    tag: str,
    soundtrack: tuple[Path, Path, Path] | None = None,
) -> list[dict[str, Any]]:
    checks: list[dict[str, Any]] = []
    # Save the signed-in user's Installed Apps entry before any installer
    # runs. The restore stays outside the workspace cleanup, and it runs
    # even when a later step fails.
    registration = SavedWindowsRegistration(WINDOWS_UNINSTALL_REGISTRATION)
    registration.capture()
    # A shared temporary directory can grant other accounts replacement rights.
    # Exercise the same private ancestry required of a real installation.
    workspace = Path(tempfile.mkdtemp(
        prefix=".numinous-uninstall-roundtrip-", dir=Path.home()
    ))
    try:
        # Protect before any child is created, so the workspace the ancestor
        # check walks is already private. NUMINOUS_HOME stays workspace/install.
        protect_private_workspace(workspace)
        install_root = workspace / "install"
        profile = workspace / "profile"
        profile.mkdir(parents=True)
        (profile / "Desktop").mkdir()
        if platform.system() == "Windows":
            (
                profile
                / "AppData"
                / "Roaming"
                / "Microsoft"
                / "Windows"
                / "Start Menu"
                / "Programs"
            ).mkdir(parents=True)
        # A caller testing a published release supplies that release's own
        # soundtrack, so the install exercises the shipped music rather than a
        # stand-in. Without one, a single local track is packaged here, which keeps
        # this gate off the network when it is run from a clone.
        if soundtrack is None:
            soundtrack = build_local_soundtrack(workspace / "soundtrack-src")

        # Isolate shell launchers, Windows profile caches, and every player-owned
        # file so the roundtrip cannot touch whoever is running it.
        env = isolated_profile_env(dict(os.environ), profile, install_root)

        run(
            installer_command(archive, checksum, tag, soundtrack, uninstall=False),
            env,
            "install",
        )
        checks.append({
            "name": "install",
            "passed": install_root.is_dir(),
            "detail": f"install root present at {install_root}",
        })
        # Launchers count only inside the isolated profile. On Windows the
        # signed-in user's desktop can be a known folder outside USERPROFILE,
        # and a shortcut placed there is not this gate's launcher.
        launchers = launcher_artifacts(profile)
        missing_launchers = [
            str(path) for path in launchers if not path_or_link_exists(path)
        ]
        checks.append({
            "name": "install creates a human launcher",
            "passed": not missing_launchers,
            "detail": (
                f"missing launcher artifacts: {', '.join(missing_launchers)}"
                if missing_launchers
                else f"all {len(launchers)} platform launcher artifact(s) are present"
            ),
        })

        cli = installed_cli(install_root)
        run([str(cli), "render", PLAY_ROOM, "--width", "40", "--height", "20"], env, "play")
        # A scored game as well as a room, because a room only writes the
        # journey. Munch writes the journey and the scoreboard, which is two of
        # the three files the uninstaller promises to keep. It reads a line at a
        # time and leaves on end of input, so a closed stdin plays and stops.
        run([str(cli), "munch"], env, "play a scored game", stdin="\n\n\n")
        seed_state_not_reached_by_roundtrip(profile)

        before = player_state(profile)
        expected = set(PLAYER_STATE)
        absent = sorted(expected - set(before))
        checks.append({
            "name": "play saves state",
            "passed": not absent,
            "detail": (
                f"nothing wrote {', '.join(absent)}, so the promise about "
                "them would go unchecked"
                if absent
                else f"all {len(before)} player files present: {sorted(before)}"
            ),
        })

        # The command returns before the helper finishes. On Windows the
        # helper inherits these pipes, so judging end of stdout would time
        # out on the helper instead of on the command.
        uninstall_output = run_until_the_process_exits(
            [str(cli), "uninstall"],
            env,
            "uninstall through the installed CLI",
            10.0,
        )
        if "The helper will continue after this command closes." not in uninstall_output:
            raise RoundtripError(
                "uninstall through the installed CLI returned without "
                "reporting that the helper will continue\n"
                f"stdout:\n{uninstall_output[-2000:]}"
            )
        wait_until_removed((install_root, *launchers))

        checks.append({
            "name": "uninstall removes the program",
            "passed": not install_root.exists(),
            "detail": f"install root {'gone' if not install_root.exists() else 'still present'}",
        })
        retained_launchers = [
            str(path) for path in launchers if path_or_link_exists(path)
        ]
        checks.append({
            "name": "uninstall removes the human launcher",
            "passed": not retained_launchers,
            "detail": (
                f"retained launcher artifacts: {', '.join(retained_launchers)}"
                if retained_launchers
                else "all platform launcher artifacts are gone"
            ),
        })

        after = player_state(profile)
        missing = sorted(set(before) - set(after))
        changed = sorted(name for name in set(before) & set(after) if before[name] != after[name])
        reasons = []
        if missing:
            reasons.append(f"uninstall deleted player state: {', '.join(missing)}")
        if changed:
            reasons.append(f"uninstall altered player state: {', '.join(changed)}")
        checks.append({
            "name": "uninstall keeps the player",
            "passed": not reasons,
            "detail": "; ".join(reasons)
            or f"{len(after)} player file(s) survived byte-identical",
        })
    finally:
        shutil.rmtree(workspace, ignore_errors=True)
        registration.restore()
    return checks


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release-archive", required=True, type=Path)
    parser.add_argument(
        "--release-checksum",
        type=Path,
        help="defaults to the archive path plus .sha256",
    )
    parser.add_argument("--release-tag", help="defaults to v plus the packaged version")
    parser.add_argument(
        "--soundtrack-archive",
        type=Path,
        help="published soundtrack archive; omit to package one local track instead",
    )
    parser.add_argument("--soundtrack-checksum", type=Path)
    parser.add_argument("--soundtrack-content-checksum", type=Path)
    args = parser.parse_args(argv)

    archive = args.release_archive
    checksum = args.release_checksum or Path(str(archive) + ".sha256")
    OUT.mkdir(parents=True, exist_ok=True)
    # Everything that can fail runs inside this, so a failure always leaves the
    # structured record behind rather than a traceback and no evidence.
    try:
        tag = args.release_tag
        if tag is None:
            version = run(
                [sys.executable, str(ROOT / "scripts" / "package-release.py"),
                 "--print-version"],
                dict(os.environ),
                "read the packaged version",
            ).strip()
            tag = f"v{version}"
        supplied = (
            args.soundtrack_archive,
            args.soundtrack_checksum,
            args.soundtrack_content_checksum,
        )
        if any(supplied) and not all(supplied):
            raise RoundtripError(
                "a supplied soundtrack needs its archive, checksum, and content checksum"
            )
        checks = roundtrip(
            archive,
            checksum,
            tag,
            (supplied[0], supplied[1], supplied[2]) if all(supplied) else None,
        )
    except RoundtripError as error:
        checks = [{"name": "roundtrip", "passed": False, "detail": str(error)}]

    failed = [check for check in checks if not check["passed"]]
    summary: dict[str, Any] = {
        "suite": "uninstall-roundtrip",
        "passed": not failed,
        "platform": platform.system(),
        "check_count": len(checks),
        "failed_count": len(failed),
        "results": checks,
        "evidence_class": "agent-machine",
    }
    path = OUT / "summary.json"
    path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {path}")
    print(f"{summary['check_count'] - summary['failed_count']}/{summary['check_count']} PASS")
    for check in checks:
        print(f"  {'PASS' if check['passed'] else 'FAIL'}  {check['name']}: {check['detail']}")
    print("--- summary.json ---")
    print(json.dumps(
        {k: summary[k] for k in ("suite", "passed", "check_count", "failed_count", "platform")},
        sort_keys=True,
    ))
    return 0 if summary["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
