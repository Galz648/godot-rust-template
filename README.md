# Godot + Rust (godot-rust / gdext) template

Starting point for a Godot 4 project with game logic in Rust, following the
[godot-rust book's Hello World setup](https://godot-rust.github.io/book/intro/hello-world.html).

<br>

## How development works

This section is the day-to-day loop: who does what, how a change reaches the
editor, and how to work on it with other people.

<br>

### The split: Rust for logic, the editor for everything else

Game logic lives in Rust classes, in `rust/src/`. Each class extends a Godot
node (`Sprite2D`, `CharacterBody2D`, `HBoxContainer`, and so on) and shows up
in the editor's **Create Node** list like a built-in node.

Everything visual is done in the Godot editor: scenes, sprites, tilemaps,
levels, UI layout, animations. No code is needed for that.

The two sides meet in three places:

- **Exported properties** (`#[export]`). A field marked this way appears in
  the editor's Inspector, so anyone can tune it (a speed, a texture, a starting
  value) without touching Rust.
- **Signals** (`#[signal]`). Rust announces that something happened
  (`hunger_changed`, `died`), and other nodes are connected to it in the
  editor's Node tab.
- **Nodes placed in scenes**. Rust code finds the nodes a designer placed,
  for example `Marker2D` spawn points in a level.

<br>

### The loop

1. Edit a Rust file in `rust/src/`.
2. Build:

   ```sh
   cd rust
   cargo build
   ```

3. Switch back to the Godot editor window.

   The editor reloads the library when its window regains focus, with no
   restart. This works because `reloadable = true` is set in the
   `.gdextension` file.

4. Run the game from the editor (F5), or check the change in the Inspector.

Hot reload was tested with changed default values and newly added methods.
If you remove or retype an exported property or change a signal, restart the
editor to be safe.

<br>

### Working with others

**Programmers** need Rust installed, and run `cargo build` once after every
clone or pull that touches `rust/`. Godot cannot open the project's Rust nodes
until the library exists in `rust/target/`.

**Artists and designers** who don't have Rust need the built library some
other way: a teammate sends it, or it is built by CI. Agree on this before you
start. Without it, the editor shows an import error for the extension.

**Git habits** that avoid conflicts:

- **One scene, one owner at a time.** `.tscn` files merge badly. Two people
  editing different properties usually merges cleanly; two people adding nodes
  to the same scene conflicts.
- **Commit a scene once from the editor** before others start editing it.
  Godot rewrites a hand-written scene on its first save (it adds an id to
  every node), and two people's first saves produce different ids.
- **Commit `Cargo.lock`**, so everyone builds the same dependency versions.
- **Keep `cargo build` green before every commit.**

<br>

### Platforms

| Platform | Notes |
|---|---|
| macOS (Intel and Apple Silicon) | Works as is. |
| Windows x86_64 | Works as is. |
| Linux x86_64, glibc | Works as is, with the official Godot build. |
| Linux, musl (e.g. Void musl) | Use the distro's Godot package (the official build needs glibc), and build with `RUSTFLAGS="-C target-feature=-crt-static" cargo build`. |
| Linux ARM | Not set up. Add `linux.debug.arm64` / `linux.release.arm64` lines to the `.gdextension` file. |
| Web | Not set up. It needs extra gdext features, a nightly toolchain and Emscripten; see the [godot-rust book's export chapter](https://godot-rust.github.io/book/toolchain/export-web.html). |

<br>

---

<br>

## Project layout

```
.
├── godot/                     Godot project (open this folder in the editor)
│   ├── project.godot
│   ├── main.tscn              Main scene: a Node2D with a Sprite2D
│   └── HelloWorld.gdextension Tells Godot where the Rust library is
└── rust/                      Rust crate, compiled to a dynamic library
    ├── Cargo.toml
    └── src/lib.rs             GDExtension entry point
```

<br>

## First run

```sh
cd rust
cargo build          # produces rust/target/debug/libhello_world.{dylib,so} / hello_world.dll
```

Then open `godot/project.godot` in Godot 4.1 or newer. The project was last
saved with Godot 4.7, so an older version shows a warning on open.

Add your Rust classes in `rust/src/` (for example the `Player` class from the
book), and register each new file as a module in `lib.rs`.

<br>

## Using a different project name

The name `hello_world` is the Rust crate name. It sets the compiled library's
filename, and Godot loads the library by that filename.

If you rename it, the following must match:

1. **`rust/Cargo.toml`**: change `name = "hello_world"` under `[package]`.

2. **`godot/HelloWorld.gdextension`**: in `[libraries]`, replace `hello_world`
   in every path (8 lines) with the new name.

   Write it as it appears in the filename: `lib<name>.so`, `lib<name>.dylib`,
   `<name>.dll`. A hyphen in the crate name becomes an underscore in the
   filename (`my-game` gives `libmy_game.dylib`).

3. Run `cargo build` again, then reopen the project in Godot.

<br>

Optional renames:

- **Game title**: `config/name` in `godot/project.godot`. Display only.

- **The `rust/` folder**: if you rename it, change the `res://../rust/` prefix
  in every `.gdextension` path.

- **The `.gdextension` file**: any name works. Delete
  `godot/.godot/extension_list.cfg` afterwards so the editor rebuilds it with
  the new filename.

- **`MyExtension` in `lib.rs`**: any name works. Leave
  `entry_symbol = "gdext_rust_init"` as it is.

<br>

## Troubleshooting

If Godot can't load the extension, check that:

- `cargo build` succeeded.

- `crate-type = ["cdylib"]` is in `Cargo.toml`.

- The paths in the `.gdextension` file match the actual file in
  `rust/target/debug/`.

- On musl Linux, the library was built with `-crt-static` turned off (see
  Platforms).
