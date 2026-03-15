> [!NOTE]
>
> This project is forked from [hf-hub](https://github.com/huggingface/hf-hub), with `ureq` and `native-tls` functionalities removed, and it enforces the use of `tokio` and `reqwest`.
>
> Differences from the original `hf-hub`:
> - Upgraded Rust version to 2024, with a minimum supported Rust version of 1.89.0.
> - Upgraded the `reqwest` dependency to version 0.13, using `reqwest`'s default `rustls` for TLS, no longer providing an option to choose TLS.
> - `Enable reqwest's SOCKS proxy functionality by default`
> - Implemented asynchronous file locking through the [standard library's file lock](https://doc.rust-lang.org/std/fs/struct.File.html#method.lock).
>
> In the future, some features from [huggingface_hub](https://github.com/huggingface/huggingface_hub/) will be ported over.
>
> If you need synchronous functionality or `native-tls` support, please use the officially maintained `hf-hub`.

This crates aims to emulate and be compatible with the
[huggingface_hub](https://github.com/huggingface/huggingface_hub/) python package.

compatible means the Api should reuse the same files skipping downloads if
they are already present and whenever this crate downloads or modifies this cache
it should be consistent with [huggingface_hub](https://github.com/huggingface/huggingface_hub/)

At this time only a limited subset of the functionality is present, the goal is to add new
features over time. We are currently treating this as an internal/external tool, meaning
we are currently modifying everything at will for our internal needs. This will eventually
stabilize as it matures to accomodate most of our needs.

If you're interested in using this, you're welcome to do it but be warned about potential changing grounds.

If you want to contribute, you are more than welcome.

However allowing new features or creating new features might be denied by lack of maintainability
time. We're focusing on what we currently internally need. Hopefully that subset is already interesting
to more users.

# How to use

Add the dependency

```bash
cargo add hfchch tokio
```

Use the crate:

```rust
use hf_hub::api::Api;

#[tokio::main]
async fn main() {
    let api = hfchch::api::ApiBuilder::new()
        .with_progress(true)
        .build()
        .unwrap();

    let _filename = api
        .model("meta-llama/Llama-2-7b-hf".to_string())
        .get("model-00001-of-00002.safetensors")
        .await
        .unwrap();
}

// filename  is now the local location within hf cache of the config.json file
```

# SSL/TLS

This library uses reqwest default TLS implementations which is `rustls` (openssl).

