"""Make an isolated checkout of the working application's build inputs."""

import argparse
import shutil
import subprocess
from pathlib import Path


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("backend", choices=["pre", "fast"])
parser.add_argument("destination", type=Path)
parser.add_argument("--fixture", action="store_true", help="include the measurement driver")
parser.add_argument("--capture", action="store_true", help="instrumented Metal readback with Kit test-support")
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
dest = args.destination.resolve()
dest.mkdir(parents=True, exist_ok=False)
for name in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
    shutil.copy2(root / name, dest / name)
for name in ["apps", "scripts"]:
    shutil.copytree(root / name, dest / name)


def replace_once(path, before, after):
    text = path.read_text()
    if text.count(before) != 1:
        raise SystemExit(f"Expected one anchor {before!r} in {path.name}; review the fixture")
    path.write_text(text.replace(before, after, 1))


if args.backend == "fast":
    replace_once(
        dest / "apps/macos/Cargo.toml",
        'gpui-kit = "=0.13.0"',
        'gpui-kit = { version = "=0.13.0", default-features = false, '
        'features = ["gpui-fast", "component", "assets", "x11", "web-threads"] }',
    )
    # Only the feature edges in the disposable lock change. Preserve registry
    # versions and checksums from the product lock, including offline builds.
    subprocess.run(["cargo", "tree", "--offline"], cwd=dest, stdout=subprocess.DEVNULL, check=True)

if args.fixture or args.capture:
    src = dest / "apps/macos/src"
    probes = root / "benchmarks/scenarios"
    shutil.copytree(probes, src / "shell/bench")
    shutil.copy2(probes / "build.rs", dest / "apps/macos/build.rs")
    replace_once(
        src / "platform/webview/mod.rs",
        "config.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(mtm));",
        """let store = WKWebsiteDataStore::nonPersistentDataStore(mtm);
            if let Ok(port) = std::env::var("OSS_BENCH_OFFLINE_PORT") {
                unsafe extern "C" { fn benchmark_offline(store: *const WKWebsiteDataStore, port: u16); }
                benchmark_offline(Retained::as_ptr(&store), port.parse().expect("benchmark proxy port"));
            }
            config.setWebsiteDataStore(&store);""",
    )
    with (src / "shell/mod.rs").open("a") as file:
        file.write("\npub(crate) mod bench;\n")
    replace_once(
        src / "shell/mod.rs", "        match self.page {",
        "        if let Some(list) = bench::list_content() { return list; }\n        match self.page {",
    )
    replace_once(
        src / "views/hybrid_demo.rs", "let controls = h_flex()",
        "let controls = h_flex().on_children_prepainted(crate::shell::bench::controls)",
    )
    replace_once(
        src / "views/hybrid_demo.rs", "this.menu_open = *open;",
        'this.menu_open = *open;\n                crate::shell::bench::menu_changed(*open);',
    )
    replace_once(
        src / "app.rs",
        "cx.new(|cx| AppShell::new(window, cx))",
        "let shell = cx.new(|cx| AppShell::new(window, cx));\n"
        "                crate::shell::bench::start(shell.clone(), window, cx);\n"
        "                shell",
    )

if args.capture:
    manifest = dest / "apps/macos/Cargo.toml"
    if args.backend == "pre":
        replace_once(manifest, 'gpui-kit = "=0.13.0"',
                     'gpui-kit = { version = "=0.13.0", features = ["test-support"] }')
    else:
        replace_once(manifest, '"gpui-fast", "component"', '"gpui-fast", "test-support", "component"')
    replace_once(src / "shell/bench/mod.rs", "mod platform;", "mod platform;\nmod capture;")
    replace_once(src / "shell/bench/mod.rs", '"short" => short::measure',
                 '"gpu" => capture::gpu(cx).await,\n            "short" | "snapshot" => short::measure')
    replace_once(src / "shell/bench/short.rs", "let menu_hidden = geometry(cx).is_null();",
                 'let menu_hidden = geometry(cx).is_null();\n    if std::env::args().nth(1).as_deref() == Some("snapshot") { super::capture::snapshot(cx)?; }')
    subprocess.run(["cargo", "tree"], cwd=dest, stdout=subprocess.DEVNULL, check=True)
