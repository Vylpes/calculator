# Contributing to Vyxcalc

First off, thanks for taking the time to contribute!

The following is a set of guidelines for contributing to Vyxcalc. These are mostly guidelines, not rules. Use your best judgement, and feel free to propose changes to this document in a pull request.

## Code of Conduct

This project and everyone participating in it is governed by the [Vyxcalc Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Questions about Vyxcalc

> **Note:** Please don't file an issue to ask a question. You'll get faster results by using the resources below.

You can ask a question about the project in the `#development` channel in the [Discord Server](https://go.vylpes.xyz/A6HcA).

You can also email with queries and support if you'd prefer at [helpdesk@vylpes.com](mailto:helpdesk@vylpes.com).

## What you should know

### Rust

Vyxcalc is written in [Rust](https://www.rust-lang.org/) and built with Cargo. You should know how to use these.

### GTK4

The graphical interface is built with [GTK4](https://www.gtk.org/) via the [gtk4-rs](https://gtk-rs.org/) bindings. You only need to know this if you are working on the GUI (`src/gui.rs`).

### Project layout

* `src/calculator.rs` - expression parsing and evaluation
* `src/cli.rs` - the command line interface, including interactive mode
* `src/session_history.rs` - session history for interactive mode
* `src/gui.rs` - the GTK4 graphical interface
* `src/main.rs` - entry point and argument parsing
* `tests/` - integration tests
* `docs/test-plans/` - manual test plans for issues

## Conventions

There are a few conventions for this project. When you push a branch or open a pull request, a check will build the project and run the test suite.

We won't accept pull requests unless these checks pass. If yours fail, fix the reported problems until they pass and then get a repo member to review your code.

* Code should be formatted with **`cargo fmt`**
* Code should build with **no new warnings**, and ideally **no new `cargo clippy` warnings**
* Follow Rust's standard naming: **snake_case** for functions and variables, **PascalCase** for types, **SCREAMING_SNAKE_CASE** for constants
* Return errors with **`Result`** rather than panicking on user input
* New behaviour should come with **tests**

## How You Can Contribute

### Reporting Bugs

This section guides you through submitting a bug report for Vyxcalc. Following these guidelines helps maintainers and the community understand your report, reproduce the behaviour, and find related reports.

When you are creating a bug report, please include as many details as possible and use the **Bug** issue template.

> **Note:** If you find a **Closed** issue that seems like it is the same thing that you're experiencing, open a new issue and include a link to the original issue in the body of your new one.

#### Before Submitting A Bug Report

* **Perform a search** to see if the problem has already been reported. If it has **and the issue is still open**, add a comment to the existing issue instead of opening a new one.

#### How You Can Submit A (Good) Bug Report

Bugs are tracked as Forgejo issues. After you've determined the bug you're reporting hasn't got a pre-existing **open** issue already, create an issue and provide the information below.

* **Use a clear and descriptive title** for the issue to identify the problem.
* **Describe the exact steps which reproduce the problem** in as much detail as possible. For example, say whether you were using the CLI (direct or interactive mode) or the GUI, the exact expression you entered, and the output you got.
* **Provide specific examples to demonstrate the steps**. If you're providing snippets in the issue, use Markdown code blocks.
* **Describe the behaviour you observed after following the steps** and point out what exactly is the problem with that behaviour.
* **Explain which behaviour you expected to see instead and why.**
* **Include screenshots** of the GUI or terminal which clearly demonstrate the problem.
* **If the problem wasn't triggered by a specific action**, describe what you were doing before the problem happened.

Provide more context by answering these questions:

* **Did the problem start happening recently** (e.g. after updating to a new version of Vyxcalc) or was this always a problem?
* If the problem started happening recently, **can you reproduce the problem in an older version of Vyxcalc?** What's the most recent version in which the problem doesn't happen? You can download older versions of Vyxcalc from the releases page.
* **Can you reliably reproduce the issue?** If not, provide details about how often the problem happens and under which conditions it normally happens.

Include details about your configuration and environment:

* **Which version of Vyxcalc are you using?**
* **How did you install it?** (e.g. the Arch package, or built from source)
* **What's the name and version of the OS you're using?** For GUI issues, also include your desktop environment.
* **If you built from source, what version of Rust do you have installed?** You can get this by running `rustc --version`.

### Suggesting Enhancements

This section guides you through submitting an enhancement suggestion for Vyxcalc, including completely new features and minor improvements to existing functionality. Following these guidelines helps maintainers and the community understand your suggestion and find related suggestions.

When you are creating an enhancement suggestion, please include as many details as possible. Fill out the suggestion with the steps that you imagine you would take if the feature you're requesting existed.

#### Before Submitting an Enhancement Suggestion

* **Check if the feature already exists.** Make sure to check on the latest version.
* **Perform a search** to see if the enhancement has already been suggested. If it has, add a comment to the existing issue instead of opening a new one.

#### How Do I Submit A (Good) Enhancement Suggestion?

Enhancement suggestions are tracked as Forgejo issues. After you've determined the feature doesn't already exist or been suggested before, create an issue and provide the following information:

* **Use a clear and descriptive title** for the issue to identify the suggestion.
* **Provide a step-by-step description of the suggested enhancement** in as much detail as possible.
* **Provide specific examples to demonstrate the steps**, such as the expressions you would enter and the results you would expect.
* **Describe the current behaviour** and **explain which behaviour you expected to see instead** and why.
* **Include screenshots or mockups** which help you demonstrate the steps or point out the part of Vyxcalc which the suggestion is related to.
* **Explain why this enhancement would be useful** to most Vyxcalc users.
* **List some other calculators where this enhancement exists**, if any.
* **Specify which version of Vyxcalc you're using.**
* **Specify the name and version of the OS you're using.**

### Contributing Code

#### Prerequisites

In order to download the necessary tools, clone the repository, and fetch dependencies via `cargo` you need network access.

You'll need the following tools:

* Git
* Rust (stable) and Cargo, ideally installed with [rustup](https://rustup.rs/)
* The GTK4 development libraries

On Ubuntu/Debian:

```bash
sudo apt install build-essential pkg-config libgtk-4-dev libglib2.0-dev
```

On Arch Linux:

```bash
sudo pacman -S base-devel gtk4
```

#### Build and Run

If you want to understand how Vyxcalc works or want to debug an issue, you'll want to get the source, build it, and run it locally.

First, fork the Vyxcalc repository so that you can make a pull request. Then, clone your fork locally:

```bash
git clone https://git.vylpes.xyz/<your-forgejo-account>/calculator.git
```

Occasionally, you will want to merge changes in the upstream repository (the official code repo) with your fork.

```bash
cd calculator
git checkout main
git pull https://git.vylpes.xyz/RabbitLabs/calculator.git main
```

Manage any merge conflicts, commit them, and then push them to your fork.

Build and run the project with Cargo:

```bash
cargo build
cargo run -- cli "2 + 3"   # CLI, direct evaluation
cargo run -- cli           # CLI, interactive mode
cargo run                  # GUI
```

#### Testing

Run the test suite before submitting your changes:

```bash
cargo test
```

Unit tests live alongside the code in `src/`, and integration tests live in `tests/`. Please add tests that prove your fix is effective or that your feature works.

#### Branches

* `main` holds the latest released code.
* `release/x.y.z` branches collect the work for an upcoming release.
* Create your work on a branch named after the issue, e.g. `feature/<issue-number>-short-description`, based on the release branch the issue is planned for.

Keep each branch to a single issue.

#### Pull Requests

The process described here has several goals:

* Maintain Vyxcalc's quality
* Fix problems that are important to users
* Engage the community in working toward the best possible Vyxcalc
* Enable a sustainable system for Vyxcalc's maintainers to review contributions

Please follow these steps to have your contribution considered by maintainers:

* Target the `release/*` branch for the milestone the issue is planned for (ask in the issue if you're unsure)
* Fill in the pull request template
* Mention the issue number which this pull request relates to
* Update `README.md` if your change affects how Vyxcalc is built or used
* After you submit your pull request, verify that all status checks are passing

> **Note**: If a check fails it is important that you go and fix these issues, or let us know that you no longer want to work on this issue by commenting on the pull request. Doing this will give you a better chance of having your pull request merged.

* When the checks have passed a maintainer will review your code and ask for any improvements or questions, and will merge it if they are satisfied.

While the prerequisites above must be satisfied prior to having your pull request accepted, the reviewer(s) may ask you to complete additional design work, tests, or other changes before your pull request can be ultimately accepted.

#### Submitting Changes via Email

If you're not within our Forgejo instance and would still like to contribute, you can send us your contributions at [git@vylpes.com](mailto:git@vylpes.com).

For more information on how to do this, see the [git documentation](https://git-scm.com/docs/git-send-email).

#### Rust Styleguide

All Rust code should be formatted with `rustfmt` and checked with `clippy`:

```bash
cargo fmt
cargo clippy
```

* Prefer `snake_case` for functions, variables and modules
* Prefer `PascalCase` for types and enum variants
* Prefer returning `Result` with a `CalculatorError` variant over `unwrap()` or `panic!` on user input
* Prefer small, focused functions with doc comments (`///`) on public items
* Keep GUI code in `src/gui.rs` and calculation logic in `src/calculator.rs`, so the logic can be tested without GTK

Example

```rust
/// Divides `left` by `right`, returning an error on division by zero.
fn divide(left: f64, right: f64) -> Result<f64, CalculatorError> {
    if right == 0.0 {
        return Err(CalculatorError::DivisionByZero);
    }

    Ok(left / right)
}
```
