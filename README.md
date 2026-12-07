# Godot + Rust (godot-rust / gdext) template

Starting point for a Godot 4 project with game logic in Rust, following the
[godot-rust book's Hello World setup](https://godot-rust.github.io/book/intro/hello-world.html).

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

## Usage

```sh
cd rust
cargo build          # produces rust/target/debug/libhello_world.{dylib,so} / hello_world.dll
```

Then open `godot/project.godot` in Godot 4.1+. Rebuild with `cargo build`
after every Rust change.

Add your Rust classes in `rust/src/` (for example the `Player` class from the book).

## Using a different project name

The name `hello_world` is the Rust crate name. It sets the compiled library's
filename, and Godot loads the library by that filename. If you rename it,
the following must match:

1. **`rust/Cargo.toml`**: change `name = "hello_world"` under `[package]`.
2. **`godot/HelloWorld.gdextension`**: in `[libraries]`, replace `hello_world`
   in every path (8 lines) with the new name. Write it as it appears in the
   filename: `lib<name>.so`, `lib<name>.dylib`, `<name>.dll`. A hyphen in the
   crate name becomes an underscore in the filename (`my-game` gives `libmy_game.dylib`).
3. Run `cargo build` again, then reopen the project in Godot.

Optional renames:

- **Game title**: `config/name` in `godot/project.godot`. Display only.
- **The `rust/` folder**: if you rename it, change the `res://../rust/` prefix
  in every `.gdextension` path.
- **The `.gdextension` file**: any name works. Delete
  `godot/.godot/extension_list.cfg` afterwards so the editor rebuilds it with
  the new filename.
- **`MyExtension` in `lib.rs`**: any name works. Leave `entry_symbol = "gdext_rust_init"` as it is.

## Troubleshooting

If Godot can't load the extension, check that:

- `cargo build` succeeded.
- `crate-type = ["cdylib"]` is in `Cargo.toml`.
- The paths in the `.gdextension` file match the actual file in
  `rust/target/debug/`.
