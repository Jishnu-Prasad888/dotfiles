# dotfiles

Personal config for Pop!_OS 24.04 (COSMIC, zsh + oh-my-zsh + p10k).

- `home/` mirrors `$HOME` — shell rc files, git config, COSMIC settings (keyboard shortcuts, panel, theme, window rules), autostart entries, VS Code / Sublime / Warp settings, btop/htop, Claude Code settings.
- `home/dconf-dump.ini` — `dconf dump /` (restore with `dconf load / < home/dconf-dump.ini`).
- `flatpaks.txt` — installed Flatpak apps (`xargs flatpak install -y flathub < flatpaks.txt`).

## Update the backup

```sh
./sync.sh && git add -A && git commit -m "sync" && git push
```

## Restore

```sh
cp -a home/. ~/
```

Secrets (`.ssh`, `.git-credentials`, `gh` tokens, shell history) are intentionally not included.
