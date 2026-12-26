# Example plugin “Hello”

A counter kept between launches (`storage`), your host list (`hosts.read`) and a note.
Plugin API 0.1 is **unstable**.

Build and install (Linux; on macOS and Windows the data folder differs, see the Plugins page):

```sh
rustup target add wasm32-unknown-unknown
cargo build -p roselet-plugin-hello --release --target wasm32-unknown-unknown
mkdir -p ~/.local/share/roselet/plugins/hello
cp examples/plugin-hello/plugin.toml ~/.local/share/roselet/plugins/hello/
cp target/wasm32-unknown-unknown/release/roselet_plugin_hello.wasm \
   ~/.local/share/roselet/plugins/hello/plugin.wasm
```

Then open the Plugins page, review the permissions and allow the plugin: a “Hello” section
appears under “Plugins” in the sidebar.
