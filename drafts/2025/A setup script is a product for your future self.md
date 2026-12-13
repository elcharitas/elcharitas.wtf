---
title: "A setup script is a product for your future self"
period: "2025-01"
drafted_at: "2026-12-13"
status: draft
category: engineering
read_time_in_minutes: 10
---

# A setup script is a product for your future self

I started Forger in January 2025 to make my development environment more consistent across devices. Its [README at the time](https://github.com/elcharitas/forger/blob/fc9533b3e61174c87f5a49545514099c0a0fb70e/README.md) describes a collection of scripts and configuration for setting up the machines I use. The implementation brought together package installation, shell preferences, account setup, editor choices, and a container environment.

The attraction of a setup script is immediate. Tasks that would otherwise require repeated manual work become a sequence the computer can perform. But putting commands in one file also joins their assumptions and failure modes. A package installation can fail halfway through. A login can require interaction. A shell configuration can already contain the line the script wants to append.

Looking back at Forger, the most useful design question is what the script promises to the person running it. “Run these commands” describes implementation. “Leave this machine ready for Rust development” is an example of a product contract. The second needs a clearer account of starting conditions, completion, and recovery.

## Define the supported machine first

One of the first day's commits added an explicit macOS check. That is a small change with a useful effect: it states a boundary before the script begins changing the machine. The script contains Homebrew installation, Dock configuration, Finder preferences, and other macOS-specific actions. Rejecting an unsupported platform is more honest than letting unrelated commands fail later.

Platform is only one starting condition. The script also assumes particular tools, paths, account information, and interactive choices. Some assumptions are essential. Others come from the machine on which the author first wrote the script. A reliable setup process should distinguish the two rather than allowing both to become implicit requirements.

For example, a profile path that contains a fixed username makes sense on one device and becomes a hidden dependency elsewhere. The desired action is to configure the current user's shell. The implementation should derive the appropriate location from that supported context, or ask for it explicitly when the choice is ambiguous.

I would write a short machine contract before expanding a setup tool: supported operating system, expected architecture, required permissions, and the categories of changes it will make. That contract gives the user a way to decide whether the tool applies. It also gives the implementation a clear place to stop when a prerequisite is absent.

This is particularly useful for a personal tool. The future user may be the same person, but they may no longer remember the state of the original machine. A script should preserve its assumptions more reliably than its author can preserve them in memory.

## Installation and identity are different jobs

The Forger script mixes installing software with logging into services and making credentials available. These tasks contribute to the same working environment, but they have different completion conditions. Installing a package does not authenticate the user's account. An authenticated account does not establish that a container can access the resource it needs.

Separating those states makes the setup easier to explain. The machine can report that the required tools are present, then guide the user through account connection. A failed login should not make it unclear whether the software installation succeeded. Conversely, a successful login should not imply that every later development tool is ready.

The same distinction matters for containers. The original Compose configuration mounts several host configuration directories into the container as read-only volumes. Read-only prevents modification through those mounts; it does not prevent the container from reading their contents. A setup tool should describe access according to what it actually grants.

For a revised design, I would identify which capability the container needs and expose the smallest appropriate interface. That might be an agent connection, a narrowly scoped configuration, or an explicit interactive login. The choice depends on the development workflow. Copying the host's entire identity context into the container should be a deliberate decision with a clear purpose.

This is also a product concern. A user deciding whether to run a setup tool needs to understand which changes affect preferences and which affect account access. Presenting both as one undifferentiated installation step makes the decision harder than it needs to be.

## Repetition should be an ordinary case

A setup script rarely runs only once. Someone runs it again after a partial failure, adds a new tool, or uses it on a machine that already contains some of the expected configuration. That makes repetition part of the normal lifecycle rather than an unusual edge case.

The original script appends shell configuration and starts several installation processes in sequence. If an earlier stage succeeds and a later one fails, the next run begins from a different starting point. Repeating an append can duplicate configuration. Repeating an installation can produce another prompt or a different upgrade decision. The script needs to know what completion means for each stage.

I would make stages visible and individually repeatable. A package stage can check whether the required executable exists and whether its version meets the declared requirement. A shell stage can manage one identifiable section. A repository stage can distinguish an absent checkout from an existing checkout that contains local work.

The point is not to turn a small script into a general configuration-management platform. It is to stop treating a partially configured machine as a broken version of a clean machine. Partial configuration is a valid input state, and the tool should have a defined response to it.

An interrupted run also needs a useful summary. Which stages completed? Which stage failed? Which stages can the user safely retry? A final “setup complete” message should depend on those answers. Printing it because the shell reached the last line does not establish that the intended environment exists.

## Consistency requires a policy for change

Forger aims at consistency, but the original script also updates and upgrades packages. That is a reasonable personal preference, though it creates a different promise from reproducing a fixed environment. Two machines configured on different days may receive different versions even when they run the same script.

Neither goal is inherently wrong. A personal workstation may benefit from current tools. A project may require a particular runtime version. The setup process should say which layer owns each decision. Otherwise, “consistent environment” becomes a phrase that covers incompatible expectations.

I would separate workstation capabilities from project dependencies. The workstation needs a shell, an editor, a package manager, and the ability to run the project's environment. The project needs the versions and services on which its behaviour depends. Keeping those responsibilities distinct makes upgrades easier to reason about.

A container can help capture project dependencies, but it does not erase the host. File permissions, mounted paths, networking, and architecture still cross the boundary. If a container assumes a particular host directory or reads a host configuration file, that relationship belongs in the environment contract.

This also helps explain a failed reproduction. If the project environment stays at a fixed revision but the host tooling changes, the investigation has a narrower boundary. If everything updates together, it becomes harder to determine whether a difference came from the application, the container image, or the workstation setup.

## Preferences need a different recovery path

Some setup actions install capabilities. Others change how the machine feels. Dock placement, Finder settings, shell plugins, and editor choices belong to the second category. They may be useful defaults for me while still being disruptive on an already personalised machine.

I would make those changes a distinct stage with an explicit scope. The user should be able to prepare a development environment without also accepting every desktop preference. This keeps the tool useful when the starting machine contains work and choices worth preserving.

Reversibility matters here. A user can often remove a package directly, but restoring an earlier preference requires knowing its prior value. A tool that changes existing configuration should either preserve what it replaces or explain that it is applying a one-way preference reset. The implementation should not imply a safe undo operation when it has not retained the required information.

The same principle applies to Git configuration. Setting an editor may be harmless in one workflow and disruptive in another. Changing a global push default affects every repository on the machine. A setup tool should identify that scope rather than treating all Git settings as local details of its own installation.

These distinctions improve repeatability as well as consent. A user can rerun the package stage after an interruption without revisiting desktop choices. The user can review a preference stage independently. The tool becomes easier to maintain because each stage has a more coherent reason to exist.

## Verify readiness through useful work

The best completion check is a small task that uses the environment as intended. Listing installed packages is useful evidence, but it does not establish that a repository can build, that a shell can find the selected runtime, or that a container can access its workspace.

For a development setup, I would choose a few representative checks. Open a new shell and resolve the expected tools. Enter a sample project and run its non-destructive verification command. Confirm that the container sees the intended workspace. These checks should avoid depending on private credentials unless the stage explicitly includes account connection.

Failure messages should identify the failed capability. “Could not start the container runtime” is more useful than “setup failed.” “The repository exists and contains local changes” is a condition to preserve and explain, not an invitation to overwrite the directory. The tool should help the user recover without requiring them to inspect every command.

I would also record the setup definition's revision and the relevant selected versions. That creates a basis for comparing two machines without claiming they are identical. A report of the selected configuration is more useful than an unqualified declaration that everything is reproducible.

The verification process can remain small. Its purpose is to check the promises the tool makes, not to test every installed application. If the promise is a ready Rust development environment, the checks should establish that capability. If the promise is only installing a chosen set of packages, the tool should say so.

## Make the next run easier to understand

Forger captured a real need: I wanted less repeated work when preparing my devices. Its first implementation also captured assumptions from the machine and workflow in which I wrote it. That is normal for a personal tool, and it gives a concrete basis for improvement.

The next useful step would be to organise those assumptions into supported inputs, separate stages, and observable outcomes. I would prioritise safe repetition and clear failure over adding more installed applications. A longer list of tools does not help when the user cannot tell where an interrupted run stopped.

A setup script serves its future user well when it explains what it changed, what remains incomplete, and how to continue. That is a product worth designing even when the only intended customer is the person who wrote the first version.
