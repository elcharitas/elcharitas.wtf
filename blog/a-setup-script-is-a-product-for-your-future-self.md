---
title: "A setup script is a product for your future self"
published_at: "2025-01-10"
status: published
category: engineering
read_time_in_minutes: 5
slug: a-setup-script-is-a-product-for-your-future-self
---

A setup script can reach its final line while its user still cannot start work. An installation may have failed earlier, a login may remain incomplete, or a new shell may not find the installed runtime. Finishing the command sequence and preparing a usable environment are different outcomes.

I’m building [Forger](https://github.com/elcharitas/forger) to make development setup consistent across my devices. Its scripts cover tool installation, shell and desktop configuration, account connection, and a container environment. Putting those tasks together also brings their assumptions and failure paths into one workflow.

## A machine has starting conditions

Forger's setup script checks for macOS before making changes:

```bash
if [[ "$OSTYPE" == "darwin"* ]]; then
  read -p "Are you ready to configure your Mac with Forge? (y/n) " response
  if [[ "$response" != "y" ]]; then
    echo "Aborting setup."
    exit 0
  fi
else
  echo "This setup script is intended for macOS only."
  exit 1
fi
```

That check gives the script a clear response to an unsupported platform. It does not cover every machine-specific assumption. A shell-profile path containing a fixed username, for example, ties configuration to one device even when both devices run macOS.

The desired operation is to configure the current user's shell. Deriving that user's profile location or requesting it explicitly makes the operation clearer than treating a path from the author's machine as a universal destination.

The same reasoning applies to architecture, available permissions, and required tools. Stating those starting conditions lets a setup tool stop before a later command fails for an unrelated-looking reason.

## Installing a tool does not connect an account

A package can exist while its user remains signed out. A signed-in host account can also remain inaccessible to a container. These are separate outcomes, even when all of them contribute to a working development environment.

Forger's Compose configuration makes some host configuration available through mounted directories:

```yaml
volumes:
  - ~/.ssh:/root/.ssh:ro
  - ~/.gitconfig:/root/.gitconfig:ro
  - ~/.config/gh:/root/.config/gh:ro
  - ~/.oh-my-zsh:/root/.oh-my-zsh:ro
  - ~/.zshrc:/root/.zshrc:ro
  - ~/Workspace:/workspace
```

The `ro` flag makes those mounts read-only. It prevents changes through the mount, but the container can still read the files. Read-only access therefore still exposes the mounted identity information.

A setup workflow needs to know which capability the container requires. An agent connection, selected configuration, or an explicit login may provide that capability without exposing the same collection of host files. The appropriate choice follows from the actual development workflow.

Separating installation from account connection also improves recovery. The setup tool can report a failed login while retaining the completed installation status.

## The second run starts from a partially changed machine

A person often reruns setup because a later stage failed. Earlier changes remain, so the second run no longer starts from the original machine state.

Forger appends some shell configuration as part of its sequence. This excerpt shows how a successful append can happen again on a repeated run:

```bash
if [ -d ~/Workspace/scripts ]; then
  echo "source ~/Workspace/scripts/scripts.sh" >> ~/.zshrc
else
  echo "Scripts directory does not exist, skipping addition to .zshrc"
fi
```

A repeatable setup stage needs a way to recognise its own completed work. Package setup can inspect the required executable and version. Shell setup can manage an identifiable section. The repository stage can distinguish an absent directory from a checkout containing local changes.

These checks let an interrupted run report what completed, where it stopped, and which stage can resume safely. Without them, the user must reconstruct the outcome by reading commands and inspecting the machine manually.

## Current tools and fixed dependencies are different goals

Forger updates and upgrades packages. That supports a preference for current workstation tooling, but two devices running the same script on different days can receive different versions.

A project that needs a fixed runtime version has another requirement. The workstation can provide a shell, editor, package manager, and container runtime, while the project defines the versions and services its behaviour depends on. Separating those responsibilities makes an upgrade easier to investigate.

A container image does not describe every host relationship either. Paths, permissions, networking, and architecture still cross into the environment. Recording those assumptions helps explain why an image behaves differently on another machine.

## Preferences change an existing workflow

Dock position, Finder settings, shell plugins, and editor choices may be useful personal defaults. They can also replace choices on a machine that already contains work. Preparing development capabilities does not inherently require applying every desktop preference.

Reversing a preference change requires its previous value. A stage that does not preserve that value cannot honestly promise to restore the original configuration. Global Git settings deserve particular attention because an editor or push default can affect every repository on the machine.

## Readiness needs evidence from useful work

A short verification task can establish more than a list of installed packages. A fresh shell must find the selected tools, a sample project must run its intended verification command, and the container must see the expected workspace.

Failure messages can then identify the missing capability. “Could not start the container runtime” describes a different situation from “The repository contains local changes.” One requires recovery; the other requires preserving existing work.

Recording the setup definition's revision and selected versions provides a basis for comparing machines. That is more useful than declaring them identical because they ran the same file. Forger's most valuable next improvement would be clearer completion and safer repetition, rather than a longer list of applications to install.
