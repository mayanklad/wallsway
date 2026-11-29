"""Per-user source installation removal; never follow directory symlinks."""
import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys


def fail(message):
    raise RuntimeError(message)


def base(name, default):
    p = Path(os.environ.get(name) or default)
    if not p.is_absolute() or '..' in p.parts or p == Path('/'):
        fail(f'Unsafe {name}: {p}')
    return p


def validate(p):
    for parent in p.parents:
        if parent.is_symlink():
            fail(f'Symlink ancestor: {parent}')
    if p.is_symlink():
        fail(f'Symlink target: {p}')
    if p.exists() and p.stat().st_uid != os.getuid():
        fail(f'Not owned by current user: {p}')


def systemctl(*args, check=True):
    return subprocess.run(['systemctl', '--user', *args], check=check,
                          text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def main():
    if os.getuid() == 0:
        fail('Do not run as root.')
    if sys.argv[1:] not in ([''], ['--purge']):
        fail('Invalid arguments.')
    purge = sys.argv[1:] == ['--purge']
    home = base('HOME', str(Path.home()))
    config = base('XDG_CONFIG_HOME', home / '.config')
    data = base('XDG_DATA_HOME', home / '.local/share')
    cache = base('XDG_CACHE_HOME', home / '.cache')
    runtime = base('XDG_RUNTIME_DIR', home / '.cache')
    files = [home / '.local/bin/wallsway', home / '.local/bin/wallsway-gui',
             data / 'applications/wallsway.desktop', config / 'systemd/user/wallsway.service',
             config / 'autostart/wallsway.desktop', data / 'wallsway/branding/app/icon-128.png']
    files += [data / f'wallsway/branding/tray/{m}.png' for m in ('default','light','dark')]
    files += [data / f'icons/hicolor/{s}x{s}/apps/wallsway.png' for s in (16,24,32,48,64,128,256,512)]
    trees = list(dict.fromkeys([config / 'wallsway', data / 'wallsway', cache / 'wallsway'])) if purge else []
    legacy = config / 'WallSway/WallSway.conf'
    if purge:
        files += [legacy, config / 'WallSway/WallSway.conf.lock']
    gui_lock = runtime / 'wallsway-gui.lock'
    op_lock = data / 'wallsway/operation.lock'
    for p in files + trees + [gui_lock, op_lock]:
        validate(p)
    for p in files:
        if p.exists() and not p.is_file():
            fail(f'Expected regular file: {p}')
    for p in trees:
        if p.exists() and not p.is_dir():
            fail(f'Expected directory: {p}')
        if p.exists() and any(os.path.ismount(x) for root, dirs, _ in os.walk(p, followlinks=False) for x in [Path(root)] + [Path(root)/d for d in dirs if not (Path(root)/d).is_symlink()]):
            fail(f'Mount point in removal tree: {p}')
    if purge:
        print('WARNING: permanently removes WallSway preferences, history, favorites and cached wallpapers. The current wallpaper may disappear.')
        try:
            answer = input('Continue? [y/N]: ')
        except EOFError:
            answer = ''
        if answer.strip().lower() not in ('y','yes'):
            print('Cancelled. Nothing changed.')
            return
    # Hold the GUI lock to prevent a new instance during removal. Existing GUI must quit normally.
    gui_lock.parent.mkdir(parents=True, exist_ok=True)
    with open(gui_lock, 'a') as guard:
        try:
            fcntl.flock(guard, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            fail('WallSway GUI is running. Quit from the tray and retry; nothing removed.')
        systemctl('show-environment')
        state = systemctl('show', 'wallsway.service', '-p', 'LoadState', '--value').stdout.strip()
        if state != 'not-found':
            systemctl('stop', 'wallsway.service')
            enabled = systemctl('is-enabled', 'wallsway.service', check=False).stdout.strip()
            if enabled in ('enabled', 'enabled-runtime', 'linked', 'linked-runtime', 'alias'):
                systemctl('disable', 'wallsway.service')
        active = systemctl('show', 'wallsway.service', '-p', 'ActiveState', '--value').stdout.strip()
        if active not in ('inactive', 'failed'):
            fail(f'Service not safely stopped: {active}')
        # Detect manually launched backend commands, including operations outside systemd.
        for proc in Path('/proc').iterdir():
            if not proc.name.isdigit():
                continue
            try:
                if proc.stat().st_uid != os.getuid():
                    continue
                exe = os.readlink(proc / 'exe').removesuffix(' (deleted)')
                if Path(exe).name == 'wallsway':
                    fail(f'WallSway backend still running (PID {proc.name}). Retry after it exits.')
            except (FileNotFoundError, PermissionError, ProcessLookupError):
                continue
        for p in files + trees:
            validate(p)
        for p in files:
            p.unlink(missing_ok=True)
        for p in trees:
            if p.exists():
                shutil.rmtree(p)
        if purge:
            try:
                legacy.parent.rmdir()
            except OSError:
                pass
        systemctl('daemon-reload')
    # Keep the empty lock inode to avoid races with a concurrent launcher.
    print('WallSway application removed.' + (' User data purged.' if purge else ' Preferences, history, favorites and cache retained.'))


if __name__ == '__main__':
    try:
        main()
    except (OSError, RuntimeError, subprocess.CalledProcessError) as exc:
        print(f'Uninstallation failed: {exc}', file=sys.stderr)
        if isinstance(exc, subprocess.CalledProcessError):
            print(exc.stderr, file=sys.stderr)
        sys.exit(1)
