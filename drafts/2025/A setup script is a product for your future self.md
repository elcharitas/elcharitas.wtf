---
title: "A setup script is a product for your future self"
period: "2025-01"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 4
---

# A setup script is a product for your future self

A setup script can reach its final line while its user still cannot start work. An earlier installation may have failed, a login may be incomplete, or the new shell may not find the installed runtime.

I started [Forger](https://github.com/elcharitas/forger) in January 2025 to make development setup consistent across my devices. The scripts installed tools, configured the shell and desktop, connected accounts, and prepared a container environment.

The next run starts from whatever the first attempt left behind. Recovery therefore belongs in the setup design from the beginning.

## Define the supported machine first

The script explicitly rejects unsupported platforms before changing the machine:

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

For example, a profile path that contains a fixed username makes sense on one device and becomes a hidden dependency elsewhere. The desired action is to configure the current user's shell. The implementation should derive the appropriate location from that supported context, or ask for it explicitly when the choice is ambiguous.

State the supported operating system, architecture, permissions, and categories of changes. Check essential prerequisites before starting.

## Installation and identity are different jobs

Installing software, connecting an account, and granting a container access are separate tasks. A successful package installation does not establish that authentication or resource access works.

Forger’s Compose configuration mounted host configuration into the container. This excerpt shows the access boundary:

```yaml
volumes:
  - ~/.ssh:/root/.ssh:ro
  - ~/.gitconfig:/root/.gitconfig:ro
  - ~/.config/gh:/root/.config/gh:ro
  - ~/.oh-my-zsh:/root/.oh-my-zsh:ro
  - ~/.zshrc:/root/.zshrc:ro
  - ~/Workspace:/workspace
```

The `ro` flag prevents modification through a mount. It does not prevent reading. Choose access according to the capability the container needs, such as an agent connection or an explicit login, instead of assuming read-only means isolated.

## Repetition should be an ordinary case

The original script appends configuration as part of a sequence of installations. Rerunning after a later failure can repeat an earlier append:

```bash
if [ -d ~/Workspace/scripts ]; then
  echo "source ~/Workspace/scripts/scripts.sh" >> ~/.zshrc
else
  echo "Scripts directory does not exist, skipping addition to .zshrc"
fi
```

Give each stage a completion condition. Check executable versions, manage one identifiable shell section, and distinguish an absent checkout from an existing checkout with local work.

An interrupted run should report which stages completed, where it stopped, and which stage can safely run again. Reaching the final line is insufficient evidence of readiness.

## Consistency requires a policy for change

Forger updates and upgrades packages. That aims at current tooling, which differs from reproducing a fixed environment. Two machines running the same script on different days can receive different versions.

Separate workstation capabilities from project dependencies. The workstation provides the shell, editor, package manager, and container runtime. Each project owns the versions and services its behaviour depends on.

Containers still depend on host paths, permissions, networking, and architecture. Record those relationships rather than treating the image as a complete description of the environment.

## Preferences need a different recovery path

Dock position, Finder settings, shell plugins, and editor choices change an existing user’s workflow. Keep preferences separate from installing development capabilities.

Restoring a preference requires its previous value. Preserve what a stage replaces, or describe the change as a reset without promising an undo operation.

Global Git configuration deserves particular care because it affects every repository. An editor choice and a push default have different consequences from a project-local setting.

## Verify readiness through useful work

Check readiness with a small task: open a fresh shell, resolve the expected tools, enter a sample project, and verify workspace access in the container. These checks should match the capability the setup promises.

“Could not start the container runtime” identifies a failed capability. “The repository contains local changes” identifies a condition to preserve. Both help the user recover without inspecting every command.

Record the setup definition’s revision and selected versions so differences between machines have a basis the user can inspect.

Forger’s next useful improvement would be safer repetition and clearer recovery. Adding more applications would not solve an interrupted run whose outcome the user cannot explain.
