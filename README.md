# Septum Piercer

## Description

`sp` is a CLI tool for creating containers (or `chroot jails`) in which you would run unpriviledged commands.

## Install

Firtsly, clone the repo:

```sh
git clone https://github.com/kickhead13/septum-piercer
```

And build the project:
```sh
cd septum-piercer
cargo build --release
```

Now you should find an executable called `sp` at `./target/realease/sp`.

## Usage

For help message run:
```sh
sp -h
```

A bare bones jail:

```sh
sp --ro-bind  /proc:/proc \
   --rwx-bind /bin:/bin   \
   -C /bin/bash
```

Running processes in the background:
```sh
sp --ro-bind  /proc:/proc                                         \
   --rwx-bind /bin:/bin                                           \
   -C "/run/current-system/sw/bin/bash -c 'timeout 10s watch ls'" \
   --detached
```
