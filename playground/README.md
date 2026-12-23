# The playground

The compiler as `WebAssembly`, and a page that shows a component beside its three outputs. The
same core the command line uses: nothing is sent anywhere, and nothing is reimplemented here.

```sh
sh tools/build-playground.sh      # builds weft.wasm into this directory
python3 -m http.server --directory playground 8080
```

`WebAssembly.instantiateStreaming` needs a server rather than a file URL, which is why the page is
served rather than opened.
