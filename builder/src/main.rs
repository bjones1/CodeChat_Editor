// The CodeChat Editor, a word processor for software developers.<br>Copyright
// (C) 2024-2026 Bryan A. Jones.
//
// This file is part of the CodeChat Editor. The CodeChat Editor is free
// software: you can redistribute it and/or modify it under the terms of the GNU
// General Public License as published by the Free Software Foundation, either
// version 3 of the License, or (at your option) any later version.
//
// The CodeChat Editor is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
// FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more
// details.
//
// You should have received a copy of the GNU General Public License along with
// the CodeChat Editor. If not, see
// [http://www.gnu.org/licenses](http://www.gnu.org/licenses).
//! `main.rs` -- Entrypoint for the `CodeChat` Editor Builder
//! =========================================================
//!
//! This code uses [dist](https://opensource.axo.dev/cargo-dist/book/) as a part
//! of the release process. To update the `.github/workflows/release.yml` file
//! this tool creates:
//!
//! 1. Edit `dist-workspace.toml` in the repository root: change `allow-dirty`
//!    to `[]`.
//! 2. Run `dist init` and accept the defaults, then run `dist generate`.
//! 3. Review changes to `.github/workflows/release.yml`, reapplying hand edits.
//! 4. Revert the changes to `dist-workspace.toml`.
//! 5. Test
//!
//! Keep the `DIST_VERSION` consistent with the version of dist in
//! `dist-workspace.toml` on release.
// Imports
// -------
//
// ### Standard library
use std::{
    collections::{BTreeMap, HashMap},
    env,
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

// ### Third-party
use axotag::parse_tag;
use clap::{Parser, Subcommand};
use cmd_lib::run_cmd;
use current_platform::CURRENT_PLATFORM;
use dunce::canonicalize;
use path_slash::PathBufExt;
use regex::Regex;
use serde::Deserialize;

// ### Local
//
// None
//
// Data structures
// ---------------
//
// The following defines the command-line interface for the CodeChat Editor.
#[derive(Parser)]
#[command(name = "The CodeChat Editor Server", version, about, long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install all dependencies.
    Install,
    /// Update all dependencies.
    Update,
    /// Run formatters and linters.
    Flint {
        /// Check only; don't modify files.
        #[arg(short, long, default_value_t = false)]
        check: bool,
    },
    /// Run formatters and linters, build all files, build for release, then run
    /// tests.
    Full,
    /// Run all tests.
    Test,
    /// Repeatedly run the `overall_*` tests until one fails. Useful for shaking
    /// out intermittent test failures.
    RunUntilFail,
    /// Build everything.
    Build,
    /// Build the Client.
    ClientBuild(TypeScriptBuildOptions),
    /// Measure test coverage.
    Cover,
    /// Build the extensions.
    ExtBuild(TypeScriptBuildOptions),
    /// Change the version for the client, server, and extensions.
    ChangeVersion {
        /// The new version number, such as "0.1.1".
        new_version: String,
    },
    /// Steps to run before `cargo dist build`.
    Prerelease,
    /// Steps to run after `cargo dist build`. This builds and publishes a
    /// VSCode release.
    Postrelease {
        /// Receives a target triple, such as `x86_64-pc-windows-msvc`. We can't
        /// always infer this, since `dist` cross-compiles the server on OS X,
        /// while this program isn't cross-compiled.
        #[arg(short, long, default_value_t = CURRENT_PLATFORM.to_string())]
        target: String,
        /// The CI build passes this. We don't use it, but must receive it to
        /// avoid an error.
        #[arg(short, long)]
        artifacts: Option<String>,
        /// The tag which started this build.
        #[arg(long)]
        tag: String,
    },
}

#[derive(Parser)]
struct TypeScriptBuildOptions {
    /// True to build for distribution, instead of development.
    #[arg(short, long, default_value_t = false)]
    dist: bool,
    /// True to skip checks for TypeScript errors in the Client.
    #[arg(short, long, default_value_t = false)]
    skip_check_errors: bool,
}

// The following structures describe the Client's bundles, whose file names
// contain content hashes.
/// One of the Client's esbuild entry points, along with the names under which
/// the Server looks up the bundles esbuild produces from it.
struct ClientEntryPoint {
    // The entry point, relative to `CLIENT_PATH`.
    path: &'static str,
    // The name for this entry point's bundle.
    bundle_name: &'static str,
    // The name for the bundle of CSS this entry point imports; `None` if the
    // Server doesn't serve this entry point's CSS.
    css_bundle_name: Option<&'static str>,
}

/// The parts of an esbuild
/// [metafile](https://esbuild.github.io/api/#metafile) which the builder reads;
/// deserialization ignores everything else.
#[derive(Deserialize)]
struct Metafile {
    // Every file the build wrote, keyed by its path relative to the directory
    // esbuild ran in.
    outputs: HashMap<String, MetafileOutput>,
}

/// One file in a metafile's `outputs`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MetafileOutput {
    // The entry point this file bundles; absent for the chunks which
    // `--splitting` shares among entry points.
    entry_point: Option<String>,
    // The path to the bundle of CSS this entry point imports.
    css_bundle: Option<String>,
}

// Constants
// ---------
//
// Except where noted, these paths are relative to the root of the project,
// which `main` makes the current directory.
static VSCODE_PATH: &str = "extensions/VSCode";
static CLIENT_PATH: &str = "client";
static SERVER_PATH: &str = "server";
// The Server's package name. Cargo commands which apply only to the Server
// select it with `--package`, since from the workspace root they would
// otherwise apply to every member.
static SERVER_PACKAGE: &str = "codechat-editor-server";
// The workspace manifest, which records the version the released packages
// inherit.
static WORKSPACE_MANIFEST_PATH: &str = "Cargo.toml";
// This program's own package. It sits outside the workspace (see its
// `Cargo.toml`), so `--workspace` never reaches it and every tool below needs a
// second, explicit pass over it.
static BUILDER_PATH: &str = "builder";
static NAPI_TARGET: &str = "NAPI_TARGET";
static DIST_VERSION: &str = "0.34.0";
// The entry points for the Client's main esbuild run. The Server finds each
// bundle by looking up its bundle name in `HASH_LOCATIONS_FILE_NAME`.
//
// <fragment id="cc-Gsfujf1log"></fragment>
static CLIENT_ENTRY_POINTS: [ClientEntryPoint; 4] = [
    ClientEntryPoint {
        path: "src/CodeChatEditorFramework.mts",
        bundle_name: "CodeChatEditorFramework.js",
        css_bundle_name: None,
    },
    ClientEntryPoint {
        path: "src/CodeChatEditor.mts",
        bundle_name: "CodeChatEditor.js",
        css_bundle_name: Some("CodeChatEditor.css"),
    },
    ClientEntryPoint {
        path: "src/CodeChatEditor-test.mts",
        bundle_name: "CodeChatEditor-test.js",
        css_bundle_name: Some("CodeChatEditor-test.css"),
    },
    ClientEntryPoint {
        path: "src/css/CodeChatEditorProject.css",
        bundle_name: "CodeChatEditorProject.css",
        css_bundle_name: None,
    },
];
// The metafile from the Client's main esbuild run, relative to `CLIENT_PATH`.
static CLIENT_METAFILE: &str = "meta.json";
// The file, in `SERVER_PATH`, holding a JSON object which maps each bundle name
// to that bundle's path relative to `CLIENT_PATH`.
static HASH_LOCATIONS_FILE_NAME: &str = "hashLocations.json";

// Code
// ----
//
// ### Utilities
//
// These functions are called by the build support functions.
/// On Windows, scripts must be run from a shell; on Linux and OS X, scripts are
/// directly executable. This function runs a script regardless of OS.
fn run_script<T: AsRef<Path>, A: AsRef<OsStr>, P: AsRef<Path> + std::fmt::Display>(
    // The script to run.
    script: T,
    // Arguments to pass.
    args: &[A],
    // The directory to run the script in.
    dir: P,
    // True to report errors based on the process' exit code; false to ignore
    // the code.
    check_exit_code: bool,
) -> io::Result<()> {
    let script = OsStr::new(script.as_ref());
    let mut process;
    if cfg!(windows) {
        process = Command::new("cmd");
        process.arg("/c").arg(script);
    } else {
        process = Command::new(script);
    }
    process.args(args).current_dir(&dir);
    // A bit crude, but displays the command being run.
    println!("{dir}: {process:#?}");
    let exit_code = process.status()?.code();

    if exit_code == Some(0) || (exit_code.is_some() && !check_exit_code) {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{}: exit code {exit_code:?} indicates failure.",
            script.to_string_lossy()
        )))
    }
}

/// Quickly synchronize the `src` directory with the `dest` directory, by
/// copying files and removing anything in `dest` not in `src`. It uses OS
/// programs (`robocopy`/`rsync`) to accomplish this. Very important: the `src`
/// **must** end with a `/`, otherwise the Windows and Linux copies aren't
/// identical.
fn quick_copy_dir<P: AsRef<Path>>(src: P, dest: P, files: Option<&P>) -> io::Result<()> {
    assert!(src.as_ref().to_string_lossy().ends_with('/'));
    let mut copy_process;
    let src = OsStr::new(src.as_ref());
    let dest = OsStr::new(dest.as_ref());
    #[cfg(windows)]
    {
        // From `robocopy /?`:
        //
        // /MIR MIRror a directory tree (equivalent to /E plus /PURGE).
        //
        // /MT Do multi-threaded copies with n threads (default 8).
        //
        // /NFL No File List - don't log file names.
        //
        // /NDL : No Directory List - don't log directory names.
        //
        // /NJH : No Job Header.
        //
        // /NJS : No Job Summary.
        //
        // /NP : No Progress - don't display percentage copied.
        //
        // /NS : No Size - don't log file sizes.
        //
        // /NC : No Class - don't log file classes.
        copy_process = Command::new("robocopy");
        copy_process
            .args([
                "/MIR", "/MT", "/NFL", "/NDL", "/NJH", "/NJS", "/NP", "/NS", "/NC",
            ])
            .arg(src)
            .arg(dest);
        // Robocopy expects the files to copy after the dest.
        if let Some(files_) = &files {
            copy_process.arg(OsStr::new(files_.as_ref()));
        }
    }
    #[cfg(not(windows))]
    {
        // Create the dest directory, since old CI OSes don't support `rsync
        // --mkpath`.
        run_script("mkdir", &["-p", dest.to_str().unwrap()], "./", true)?;
        let mut tmp;
        let src_combined = match files.as_ref() {
            Some(files_) => {
                tmp = src.to_os_string();
                tmp.push(OsStr::new(files_.as_ref()));
                tmp.as_os_str()
            }
            None => src,
        };

        // Use bash to perform globbing, since rsync doesn't do this.
        copy_process = Command::new("bash");
        copy_process.args([
            "-c",
            format!(
                "rsync --archive --delete {} {}",
                src_combined.to_str().unwrap(),
                dest.to_str().unwrap()
            )
            .as_str(),
        ]);
    }

    // Print the command, in case this produces and error or takes a while.
    println!("{copy_process:#?}");

    // Check for errors.
    let exit_code = copy_process
        .status()?
        .code()
        .expect("Copy process terminated by signal");
    // Per
    // [these docs](https://learn.microsoft.com/en-us/troubleshoot/windows-server/backup-and-storage/return-codes-used-robocopy-utility),
    // check the return code.
    if (cfg!(windows) && exit_code >= 8) || (!cfg!(windows) && exit_code != 0) {
        Err(io::Error::other(format!(
            "Copy process return code {exit_code} indicates failure."
        )))
    } else {
        Ok(())
    }
}

fn copy_file<P: AsRef<Path> + std::fmt::Debug>(src: P, dest: P) -> io::Result<()> {
    println!("copy {src:?} -> {dest:?}");
    fs::copy(src, dest).map(|_| ())
}

fn remove_dir_all_if_exists<P: AsRef<Path> + std::fmt::Display>(path: P) -> io::Result<()> {
    println!("Removing {path}...");
    if Path::new(path.as_ref()).try_exists().unwrap() {
        fs::remove_dir_all(path.as_ref())?;
    }

    Ok(())
}

/// Search and replace a file using the regex. It's currently only used to
/// update the version of a file; it does only one replacement.
fn search_and_replace_file<
    P: AsRef<Path> + std::fmt::Display,
    S1: AsRef<str> + std::fmt::Display,
    S2: AsRef<str>,
>(
    path: P,
    search_regex: S1,
    replace_string: S2,
) -> io::Result<()> {
    let file_contents = fs::read_to_string(&path)?;
    let re = Regex::new(search_regex.as_ref())
        .map_err(|err| io::Error::other(format!("Error in search regex {search_regex}: {err}")))?;
    // Note that this does only one replacement -- there should be exactly one
    // version number to replace in a file.
    let file_contents_replaced = re.replace(&file_contents, replace_string.as_ref());
    assert_ne!(
        file_contents, file_contents_replaced,
        "No replacements made in {path}."
    );
    fs::write(&path, file_contents_replaced.as_bytes())
}

// Core routines
// -------------
//
// These functions simplify common build-focused development tasks and support
// CI builds.
/// Apply the provided patch to a file.
fn patch_file(patch: &str, before_patch: &str, file_path: &str) -> io::Result<()> {
    let file_path = Path::new(file_path);
    let file_contents = fs::read_to_string(file_path)?;
    if !file_contents.contains(patch) {
        let patch_loc = file_contents
            .find(before_patch)
            .expect("Patch location not found.")
            + before_patch.len();
        let patched_file_contents = format!(
            "{}{patch}{}",
            &file_contents[..patch_loc],
            &file_contents[patch_loc..]
        );
        fs::write(file_path, &patched_file_contents)?;
    }
    Ok(())
}

/// After updating files in the client's Node files, perform some fix-ups.
fn patch_client_libs() -> io::Result<()> {
    // In
    // [older releases](https://www.tiny.cloud/docs/tinymce/5/6.0-upcoming-changes/#options),
    // TinyMCE allowed users to change `whitespace_elements`; the whitespace
    // inside these isn't removed by TinyMCE. However, this was removed in v6.0.
    // Therefore, manually patch TinyMCE instead.
    patch_file(
        " wc-mermaid graphviz-graph",
        "const whitespaceElementsMap = createLookupTable('whitespace_elements', 'pre script noscript style textarea video audio iframe object code",
        &format!("{CLIENT_PATH}/node_modules/tinymce/tinymce.js"),
    )?;

    // Copy across the parts of MathJax that are needed, since bundling it is
    // difficult.
    remove_dir_all_if_exists(format!("{CLIENT_PATH}/static/mathjax"))?;
    for subdir in ["a11y", "adaptors", "input", "output", "sre", "ui"] {
        quick_copy_dir(
            format!("{CLIENT_PATH}/node_modules/mathjax/{subdir}/"),
            format!("{CLIENT_PATH}/static/mathjax/{subdir}"),
            None,
        )?;
    }
    quick_copy_dir(
        format!("{CLIENT_PATH}/node_modules/mathjax/"),
        format!("{CLIENT_PATH}/static/mathjax"),
        Some(&"tex-chtml.js".to_string()),
    )?;
    quick_copy_dir(
        format!("{CLIENT_PATH}/node_modules/@mathjax/mathjax-newcm-font/chtml/"),
        format!("{CLIENT_PATH}/static/mathjax-newcm-font/chtml"),
        None,
    )?;

    Ok(())
}

fn run_install(cargo_dist: bool) -> io::Result<()> {
    run_script("npm", &["install", "-g", "pnpm"], ".", true)?;
    // See [the client manifest](../../client/package.json5) for an explanation
    // of `--no-frozen-lockfile`.
    run_script("pnpm", &["install"], CLIENT_PATH, true)?;
    patch_client_libs()?;
    run_script("pnpm", &["install"], VSCODE_PATH, true)?;
    run_cmd!(
        cargo fetch;
        cargo fetch --manifest-path=$BUILDER_PATH/Cargo.toml;
    )?;
    // Install the cargo binstall binary, taken from the
    // [docs](https://docs.rs/crate/cargo-binstall/1.15.5).
    #[cfg(windows)]
    run_cmd! {
        pwsh -Command "Set-ExecutionPolicy Unrestricted -Scope Process; iex (iwr 'https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.ps1').Content";
    }?;
    #[cfg(not(windows))]
    // The original command had `'=https'`, but single quotes confused `cmd_lib`
    // and aren't needed to quote this. Note that `//` in the URL is a comment
    // in Rust, so it must be
    // [enclosed in quotes](https://github.com/rust-shell-script/rust_cmd_lib/issues/88).
    run_cmd! {
        curl -L --proto =https --tlsv1.2 -sSf "https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh" | bash;
    }?;

    if cargo_dist {
        // Installing `cargo-dist` using `cargo binstall` fails intermittently
        // on MacOS. Try another approach.
        #[cfg(target_os = "macos")]
        run_cmd!(
            curl --proto =https --tlsv1.2 -LsSf "https://github.com/axodotdev/cargo-dist/releases/download/v${DIST_VERSION}/cargo-dist-installer.sh" | sh;

        )?;
        #[cfg(not(target_os = "macos"))]
        run_cmd!(
            cargo binstall cargo-dist@${DIST_VERSION} --no-confirm;
        )?;
    }

    run_cmd!(
        cargo binstall cargo-audit cargo-llvm-cov cargo-machete cargo-nextest cargo-outdated cargo-sort --no-confirm;
        // Install the required llvm-tools component used by cargo-llvm-cov
        // without prompting.
        rustup component add llvm-tools-preview;
    )
}

fn run_update() -> io::Result<()> {
    run_script("pnpm", &["update"], CLIENT_PATH, true)?;
    patch_client_libs()?;
    run_script("pnpm", &["update"], VSCODE_PATH, true)?;
    run_cmd!(
        cargo update;
        cargo update --manifest-path=$BUILDER_PATH/Cargo.toml;
    )?;
    // Simply display outdated dependencies, but don't consider them an error.
    run_script("pnpm", &["outdated"], CLIENT_PATH, false)?;
    run_script("pnpm", &["outdated"], VSCODE_PATH, false)?;
    // `cargo outdated` 0.19.0 joins a relative `--manifest-path` onto the
    // current directory but never normalizes the result, then compares that
    // path against the canonicalized workspace root. A `..` in this path
    // therefore makes it reject the manifest as "a member of the wrong
    // workspace".
    run_cmd!(
        cargo outdated --workspace;
        cargo outdated --manifest-path=$BUILDER_PATH/Cargo.toml;
    )?;
    Ok(())
}

fn run_format_and_lint(check_only: bool) -> io::Result<()> {
    // The `-D warnings` flag causes clippy to return a non-zero exit status if
    // it issues warnings.
    let (clippy_check_only, check, eslint_check) = if check_only {
        ("-Dwarnings", "--check", "")
    } else {
        ("", "", "--fix")
    };
    // Each tool runs once for the workspace plus once for `builder`.
    run_cmd!(
        cargo clippy --workspace --all-targets --all-features -- $clippy_check_only;
        cargo fmt --all $check;
        cargo clippy --all-targets --all-features --manifest-path=$BUILDER_PATH/Cargo.toml -- $clippy_check_only;
        cargo fmt --all $check --manifest-path=$BUILDER_PATH/Cargo.toml;

        cargo sort --workspace $check;
        cargo sort $check $BUILDER_PATH;

        // The advisories to ignore live in `.cargo/audit.toml`, which `cargo
        // audit` reads from the current directory or `$CARGO_HOME` but, unlike
        // cargo, never from a parent directory.
        cargo audit;
        cargo audit --file=$BUILDER_PATH/Cargo.lock --no-fetch;
    )?;
    // `cargo machete` recurses into subdirectories on its own, so a single
    // invocation from the repo root covers every crate. It's run outside the
    // block above and branched here (rather than interpolating a `--fix`
    // variable that may be empty) because passing it an empty string argument
    // makes it treat the empty string as an invalid path and error out. The
    // `cargo-machete` binary is invoked directly (rather than via `cargo
    // machete`) since going through cargo's subcommand dispatch from inside
    // this already-running `cargo run` process causes cargo-machete to misparse
    // its own arguments.
    if check_only {
        run_cmd!(
            cargo-machete --with-metadata --skip-target-dir;
        )?;
    } else {
        run_cmd!(
            cargo-machete --with-metadata --skip-target-dir --fix;
        )?;
    }
    for (path, eslint_config) in [
        (CLIENT_PATH, "eslint.config.js"),
        (VSCODE_PATH, "eslint.config.mjs"),
    ] {
        let mut eslint_args = vec!["eslint", "src", eslint_config];
        if !eslint_check.is_empty() {
            eslint_args.push(eslint_check);
        }
        run_script("npx", &eslint_args, path, true)?;
    }
    run_script("pnpm", &["audit", "--prod"], CLIENT_PATH, false)?;
    run_script("pnpm", &["audit", "--prod"], VSCODE_PATH, false)
}

fn run_full() -> io::Result<()> {
    run_format_and_lint(true)?;
    run_build()?;
    // Verify that compiling for release produces no errors.
    run_cmd!(
        dist build;
    )?;
    run_test()
}

fn run_test() -> io::Result<()> {
    // `builder` is tested through its own manifest. Its test binaries are
    // separate files from the `builder` executable this program is running
    // from, and its feature resolution matches the `cargo run` which started
    // that executable, so nothing here needs to relink the running binary.
    run_cmd!(
        cargo nextest run --workspace;
        cargo nextest run --manifest-path=$BUILDER_PATH/Cargo.toml;
    )?;
    Ok(())
}

/// Repeatedly run the `overall` integration test modules until one fails, to
/// expose intermittent failures.
fn run_until_fail() -> io::Result<()> {
    // Provide a backtrace on a failing test, matching the script's
    // `RUST_BACKTRACE=1`.
    unsafe {
        env::set_var("RUST_BACKTRACE", "1");
    }
    let mut iteration = 0;
    loop {
        iteration += 1;
        // Clear the screen so only the current iteration's output is visible.
        print!("\x1b[2J\x1b[H");
        println!("--- Iteration {iteration} ---");
        // `run_cmd!` returns an error if `cargo nextest` exits non-zero, which
        // breaks out of the loop -- the same behavior as the script.
        run_cmd!(cargo nextest run --package $SERVER_PACKAGE --test overall).map_err(|err| {
            io::Error::other(format!("Test failed on iteration {iteration}: {err}"))
        })?;
    }
}

fn run_build() -> io::Result<()> {
    // Deliberately no `builder` pass: `cargo run` already rebuilt this program
    // before it began executing, and rebuilding it here would have to relink
    // the running executable.
    run_cmd!(
        cargo build --workspace;
    )?;
    // Clean out all bundled files before the rebuild.
    remove_dir_all_if_exists(format!("{CLIENT_PATH}/static/bundled"))?;
    run_client_build(false, false)?;
    run_extensions_build(false, false)?;
    Ok(())
}

// Build the CodeChat Editor Client.
fn run_client_build(
    // True to build for distribution, not development.
    dist: bool,
    // True to skip checking for TypeScript errors; false to perform these
    // checks.
    skip_check_errors: bool,
) -> io::Result<()> {
    // Ensure the JavaScript data structures generated from Rust are up to date.
    run_cmd!(
        cargo nextest run --package $SERVER_PACKAGE export_bindings;
    )?;

    let esbuild = PathBuf::from_slash("node_modules/.bin/esbuild");
    let distflag = if dist { "--minify" } else { "--sourcemap" };

    // The main build for the Client.
    //
    // <h4 id="Icn3ToCCYu"
    //     data-gather="cc-Gsfujf1log PEsfbFhMYN oy0vDtlUs6 POHIjx6j3N">
    //   Overall client build pipeline
    // </h4>
    //
    // <a id="cc-ZenK8Yexj7">Client `DEBUG_ENABLED`</a>: Enable debugging
    // outside a dist build.
    let define_debug_enabled = format!("--define:DEBUG_ENABLED={}", !dist);
    let metafile_flag = format!("--metafile={CLIENT_METAFILE}");
    let mut esbuild_args: Vec<&str> = CLIENT_ENTRY_POINTS
        .iter()
        .map(|entry_point| entry_point.path)
        .collect();
    esbuild_args.extend([
        "--bundle",
        "--outdir=./static/bundled",
        distflag,
        &define_debug_enabled,
        "--format=esm",
        "--splitting",
        &metafile_flag,
        "--entry-names=[dir]/[name]-[hash]",
    ]);
    run_script(&esbuild, &esbuild_args, CLIENT_PATH, true)?;
    write_hash_locations()?;

    // <a id="#pdf.js"></a>The PDF viewer for use with VSCode. Build it
    // separately, since it's loaded apart from the rest of the Client.
    run_script(
        &esbuild,
        &[
            "src/third-party/pdf.js/viewer.mjs",
            "node_modules/pdfjs-dist/build/pdf.worker.mjs",
            "--bundle",
            "--outdir=./static/bundled",
            distflag,
            "--format=esm",
            "--loader:.png=dataurl",
            "--loader:.svg=dataurl",
            "--loader:.gif=dataurl",
        ],
        CLIENT_PATH,
        true,
    )?;
    // Copy over the cmap (color map?) files, which the bundler doesn't handle.
    quick_copy_dir(
        format!("{CLIENT_PATH}/node_modules/pdfjs-dist/cmaps/"),
        format!("{CLIENT_PATH}/static/bundled/node_modules/pdfjs-dist/cmaps/"),
        None,
    )?;

    // Build the graphviz rendering engine.
    run_script(
        &esbuild,
        &[
            "src/third-party/graphviz-webcomponent/renderer.js",
            "--bundle",
            "--outdir=./static/bundled",
            distflag,
            "--format=esm",
        ],
        CLIENT_PATH,
        true,
    )?;

    // Finally, check the TypeScript with the (slow) TypeScript compiler.
    if !skip_check_errors {
        run_script(
            PathBuf::from_slash("node_modules/.bin/tsc"),
            &["-noEmit"],
            CLIENT_PATH,
            true,
        )?;
    }

    Ok(())
}

/// Translate the metafile from the Client's main esbuild run into
/// `HASH_LOCATIONS_FILE_NAME`, which the Server reads to find the bundles.
fn write_hash_locations() -> io::Result<()> {
    let metafile_path = format!("{CLIENT_PATH}/{CLIENT_METAFILE}");
    let metafile_json = fs::read_to_string(&metafile_path).map_err(|err| {
        io::Error::new(err.kind(), format!("Unable to read {metafile_path}: {err}"))
    })?;
    let metafile: Metafile = serde_json::from_str(&metafile_json)
        .map_err(|err| io::Error::other(format!("Unable to parse {metafile_path}: {err}")))?;
    let hash_locations_path = format!("{SERVER_PATH}/{HASH_LOCATIONS_FILE_NAME}");
    fs::write(
        &hash_locations_path,
        serde_json::to_string(&hash_locations(&metafile)?)?,
    )?;
    println!("Wrote {hash_locations_path}.");
    Ok(())
}

/// Find the bundles esbuild produced from each of the `CLIENT_ENTRY_POINTS`.
fn hash_locations(
    // The metafile from the Client's main esbuild run.
    metafile: &Metafile,
    // A map from each bundle name to that bundle's path, or an error if the
    // metafile lacks a bundle.
) -> io::Result<BTreeMap<&'static str, &str>> {
    let mut hash_locations = BTreeMap::new();
    // <fragment id="PEsfbFhMYN"></fragment>
    for entry_point in &CLIENT_ENTRY_POINTS {
        let (bundle_path, output) = metafile
            .outputs
            .iter()
            .find(|(_, output)| output.entry_point.as_deref() == Some(entry_point.path))
            .ok_or_else(|| {
                io::Error::other(format!(
                    "{CLIENT_METAFILE} has no bundle for entry point {}.",
                    entry_point.path
                ))
            })?;
        hash_locations.insert(entry_point.bundle_name, bundle_path.as_str());
        if let Some(css_bundle_name) = entry_point.css_bundle_name {
            let css_bundle_path = output.css_bundle.as_deref().ok_or_else(|| {
                io::Error::other(format!(
                    "{CLIENT_METAFILE} has no CSS bundle for entry point {}.",
                    entry_point.path
                ))
            })?;
            hash_locations.insert(css_bundle_name, css_bundle_path);
        }
    }
    Ok(hash_locations)
}

// Build the CodeChat Editor extensions.
fn run_extensions_build(
    // True to build for distribution, not development.
    dist: bool,
    // True to skip checking for TypeScript errors; false to perform these
    // checks.
    skip_check_errors: bool,
) -> io::Result<()> {
    let esbuild = PathBuf::from_slash("node_modules/.bin/esbuild");
    let distflag = if dist { "--minify" } else { "--sourcemap" };

    // The NAPI build.
    let mut napi_args = vec!["napi", "build", "--platform", "--output-dir", "src"];
    if dist {
        napi_args.push("--release");
    }
    // See if this is a cross-platform build -- if so, add in the specified
    // target.
    let target;
    if let Ok(tmp) = env::var(NAPI_TARGET) {
        target = tmp;
        napi_args.extend(["--target", &target]);
    }
    run_script("npx", &napi_args, VSCODE_PATH, true)?;

    // Ensure the JavaScript data structures generated from Rust are up to date.
    run_cmd!(
        cargo nextest run --package $SERVER_PACKAGE export_bindings;
    )?;

    // The main build for the extension.
    run_script(
        &esbuild,
        &[
            "src/extension.ts",
            "--platform=node",
            "--format=cjs",
            "--bundle",
            // Don't bundle the VSCode library, since it's built in.
            "--external:vscode",
            "--outdir=./out",
            distflag,
            // <a id="cc-ZenK8Yexj8">Extension `DEBUG_ENABLED`</a>: Enable
            // debugging outside a dist build.
            &format!("--define:DEBUG_ENABLED={}", !dist),
            // The binaries produced by NAPI-RS should be copied over.
            "--loader:.node=copy",
            // Avoid the default of adding hash names to the `.node` file
            // generated.
            "--asset-names=[name]",
        ],
        VSCODE_PATH,
        true,
    )?;
    // Finally, check the TypeScript with the (slow) TypeScript compiler.
    if !skip_check_errors {
        run_script(
            PathBuf::from_slash("node_modules/.bin/tsc"),
            &["-noEmit"],
            VSCODE_PATH,
            true,
        )?;
    }
    Ok(())
}

fn run_change_version(new_version: &String) -> io::Result<()> {
    let cargo_regex = r#"(\r?\nversion = ")[\d.]+(?:-[a-z\d]*)?("\r?\n)"#;
    let replacement_string = format!("${{1}}{new_version}${{2}}");
    // The Server and both extensions inherit `version` from
    // `[workspace.package]`, so the workspace manifest is the only Rust
    // manifest to rewrite. `builder` and `test_utils` keep their own versions
    // and are never released.
    search_and_replace_file(WORKSPACE_MANIFEST_PATH, cargo_regex, &replacement_string)?;
    search_and_replace_file(
        format!("{VSCODE_PATH}/package.json"),
        r#"(\r?\n    "version": ")[\d.]+(?:-[a-z\d]*)?(",\r?\n)"#,
        &replacement_string,
    )?;
    search_and_replace_file(
        format!("{CLIENT_PATH}/package.json5"),
        r"(\r?\n   version: ')[\d.]+(?:-[a-z\d]*)?(',\r?\n)",
        &replacement_string,
    )?;
    Ok(())
}

fn run_prerelease() -> io::Result<()> {
    // Clean out all bundled files before the rebuild.
    remove_dir_all_if_exists(format!("{CLIENT_PATH}/static/bundled"))?;
    run_install(false)?;
    run_client_build(true, false)
}

fn run_postrelease(target: &str, tag: &str) -> io::Result<()> {
    // Copy all the Client static files needed by the embedded Server to the
    // VSCode extension.
    let client_static_dir = format!("{VSCODE_PATH}/static");
    remove_dir_all_if_exists(&client_static_dir)?;
    quick_copy_dir(&format!("{CLIENT_PATH}/static/"), &client_static_dir, None)?;
    copy_file(
        &format!("{SERVER_PATH}/log4rs.yml"),
        &format!("{VSCODE_PATH}/log4rs.yml"),
    )?;
    copy_file(
        &format!("{SERVER_PATH}/{HASH_LOCATIONS_FILE_NAME}"),
        &format!("{VSCODE_PATH}/{HASH_LOCATIONS_FILE_NAME}"),
    )?;

    // Translate from the target triple to VSCE's target parameter.
    let vsce_target = match target {
        "x86_64-pc-windows-msvc" => "win32-x64",
        "x86_64-unknown-linux-gnu" => "linux-x64",
        "x86_64-apple-darwin" => "darwin-x64",
        "aarch64-apple-darwin" => "darwin-arm64",
        _ => panic!("Unsupported platform {target}."),
    };

    // Determine if this is a pre-release from the version tag. While `dist`
    // does this, it doesn't provide this data in CI until the `host` step,
    // which comes after this is called. Determine it based on the tag.
    let is_prerelease = if let Ok(parsed_tag) = parse_tag(&[], tag) {
        parsed_tag.prerelease
    } else {
        false
    };
    let mut args = vec![
        "vsce",
        "package",
        // We use esbuild to package; therefore, tell `vsce` not to package.
        "--no-dependencies",
        // Since we include the server as a binary, package for the architecture
        // the binary was build for.
        "--target",
        vsce_target,
    ];
    if is_prerelease {
        args.push("--pre-release");
    }

    // `vsce` will invoke this program's `ext_build`; however, it doesn't
    // provide a way to pass the target when cross-compiling. Use an environment
    // variable instead.
    unsafe {
        env::set_var(NAPI_TARGET, target);
    }
    run_script("npx", &args, VSCODE_PATH, true)?;

    Ok(())
}

fn run_coverage() -> io::Result<()> {
    run_cmd!(
        cargo llvm-cov nextest --package $SERVER_PACKAGE --open;
    )
}

// CLI implementation
// ------------------
//
// The following code implements the command-line interface for the CodeChat
// Editor.
impl Cli {
    fn run(self) -> io::Result<()> {
        match &self.command {
            Commands::Install => run_install(true),
            Commands::Update => run_update(),
            Commands::Flint { check } => run_format_and_lint(*check),
            Commands::Full => run_full(),
            Commands::Test => run_test(),
            Commands::RunUntilFail => run_until_fail(),
            Commands::Build => run_build(),
            Commands::ClientBuild(build_options) => {
                run_client_build(build_options.dist, build_options.skip_check_errors)
            }
            Commands::ExtBuild(build_options) => {
                run_extensions_build(build_options.dist, build_options.skip_check_errors)
            }
            Commands::ChangeVersion { new_version } => run_change_version(new_version),
            Commands::Prerelease => run_prerelease(),
            Commands::Postrelease { target, tag, .. } => run_postrelease(target, tag),
            Commands::Cover => run_coverage(),
        }
    }
}

fn main() -> io::Result<()> {
    // Change to the root of the project, so it can be run from anywhere. This
    // must be the workspace root, not a member directory: `cargo audit` looks
    // for its configuration only in the current directory, and `cargo sort
    // --workspace` reads only the manifest there, so from a member directory
    // it quietly checks just that member.
    //
    // Locate the root as the parent of this package's manifest directory. `bt`
    // always runs this through `cargo run`, so the source tree is present.
    let mut root_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    root_path.pop();
    // Use `dunce.canonicalize`, since UNC paths booger up some of the build
    // tools (cargo can't delete the builder's binary, NPM doesn't accept UNC
    // paths.)
    let root_path = canonicalize(root_path).unwrap();
    env::set_current_dir(root_path).unwrap();

    // Replace cmd\_lib's built-in logger, which hides `debug` messages unless
    // `RUST_LOG` says otherwise, with one which shows them unless `RUST_LOG`
    // says otherwise. Match its format (see
    // `cmd_lib::try_init_default_logger`), which omits the timestamp and
    // target.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug"))
        .format_timestamp(None)
        .format_target(false)
        .init();

    // Echo all commands as they're run, to make failures easy to debug.
    cmd_lib::set_debug(true);
    let cli = Cli::parse();
    cli.run()?;

    Ok(())
}

#[cfg(test)]
mod test {
    use std::collections::BTreeMap;

    use clap::CommandFactory;
    use serde_json::{Value, json};

    use super::{Cli, Metafile, hash_locations};

    // This is recommended in the
    // [docs](https://docs.rs/clap/latest/clap/_derive/_tutorial/chapter_4/index.html).
    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }

    /// A metafile with a bundle for every Client entry point, plus a chunk
    /// they share and the fields which the builder ignores.
    fn client_metafile() -> Value {
        let unread_fields = json!({ "bytes": 1, "inputs": {}, "imports": [], "exports": [] });
        let mut outputs = json!({});
        for (path, entry_point, css_bundle) in [
            ("static/bundled/chunk-SHARED.js", None, None),
            (
                "static/bundled/CodeChatEditorFramework-A.js",
                Some("src/CodeChatEditorFramework.mts"),
                None,
            ),
            (
                "static/bundled/CodeChatEditor-B.js",
                Some("src/CodeChatEditor.mts"),
                Some("static/bundled/CodeChatEditor-C.css"),
            ),
            (
                "static/bundled/CodeChatEditor-test-D.js",
                Some("src/CodeChatEditor-test.mts"),
                Some("static/bundled/CodeChatEditor-test-E.css"),
            ),
            (
                "static/bundled/css/CodeChatEditorProject-F.css",
                Some("src/css/CodeChatEditorProject.css"),
                None,
            ),
        ] {
            let mut output = unread_fields.clone();
            if let Some(entry_point) = entry_point {
                output["entryPoint"] = json!(entry_point);
            }
            if let Some(css_bundle) = css_bundle {
                output["cssBundle"] = json!(css_bundle);
            }
            outputs[path] = output;
        }
        json!({ "inputs": {}, "outputs": outputs })
    }

    #[test]
    fn test_hash_locations() {
        let metafile: Metafile = serde_json::from_value(client_metafile()).unwrap();
        assert_eq!(
            hash_locations(&metafile).unwrap(),
            BTreeMap::from([
                (
                    "CodeChatEditorFramework.js",
                    "static/bundled/CodeChatEditorFramework-A.js"
                ),
                ("CodeChatEditor.js", "static/bundled/CodeChatEditor-B.js"),
                ("CodeChatEditor.css", "static/bundled/CodeChatEditor-C.css"),
                (
                    "CodeChatEditor-test.js",
                    "static/bundled/CodeChatEditor-test-D.js"
                ),
                (
                    "CodeChatEditor-test.css",
                    "static/bundled/CodeChatEditor-test-E.css"
                ),
                (
                    "CodeChatEditorProject.css",
                    "static/bundled/css/CodeChatEditorProject-F.css"
                ),
            ])
        );
    }

    #[test]
    fn test_hash_locations_missing_bundle() {
        let mut metafile_json = client_metafile();
        metafile_json["outputs"]
            .as_object_mut()
            .unwrap()
            .remove("static/bundled/CodeChatEditorFramework-A.js");
        let metafile: Metafile = serde_json::from_value(metafile_json).unwrap();
        let err = hash_locations(&metafile).unwrap_err();
        assert!(
            err.to_string()
                .contains("no bundle for entry point src/CodeChatEditorFramework.mts"),
            "{err}"
        );
    }

    #[test]
    fn test_hash_locations_missing_css_bundle() {
        let mut metafile_json = client_metafile();
        metafile_json["outputs"]["static/bundled/CodeChatEditor-B.js"]
            .as_object_mut()
            .unwrap()
            .remove("cssBundle");
        let metafile: Metafile = serde_json::from_value(metafile_json).unwrap();
        let err = hash_locations(&metafile).unwrap_err();
        assert!(
            err.to_string()
                .contains("no CSS bundle for entry point src/CodeChatEditor.mts"),
            "{err}"
        );
    }
}
