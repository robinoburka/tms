# `tms` - Tiny Mock Server

A trivial implementation of a mock server for more comfortable local development.

It's not complex; it just serves static files based on the request path and method.

There is no intention to be useful for tests or similar use cases. It simply helps to emulate trivial APIs.

## Installation

The project is not published anywhere, so you need to build it from source.

Use the standard compilation command to build the project:

```shell
cargo build --release
```

Then, copy the resulting binary to a preferred location included in your `$PATH`.

Alternatively, you can use the `cargo install` command:

```shell
cargo install --path .
```

## Usage

You can follow the `--help` output.

There is only one mandatory parameter: `-c`/`--config`, which specifies the path to the configuration TOML file.

```shell
tms --config my_project.toml
```

Additionally, you can specify `--host` and/or `--port` parameters to override the default values: `127.0.0.1` and `3000`, respectively.

## Configuration File

The configuration file allows you to specify multiple mapping rules. A full example is available in [`example.toml`](example.toml).

```toml
[[routes]]
method = "POST"
route = "/foo/bar"
path = "file.json"

[[routes]]
route = "/foo/baz"
path = "another_file.json"
```

Where:
- `method` is the HTTP method to match. Only GET and POST are supported for now. Defaults to GET if not specified.
- `route` is the path to match. The complete path starting from `/` is expected.
- `path` is the path to the file to serve. The response handler tries to guess the MIME type, so for JSON responses, use the `.json` extension.
- `status` is the HTTP status code to respond with. Defaults to `200` when `path` is set; otherwise it is required.

A route must set `path`, `status`, or both. A `status`-only route responds with an empty body:

```toml
[[routes]]
route = "/health"
status = 204
```

### Matching on the request body

A route can define `body_match` rules to return different responses depending on the JSON request body. Each rule has a `match` table of field/value pairs and its own `path`/`status`. Rules are tried in order, and the first one where every field in `match` equals the corresponding field in the request body wins:

```toml
[[routes]]
method = "POST"
route = "/login"

[[routes.body_match]]
match = { username = "admin", password = "hunter2" }
path = "file.json"

[[routes.body_match]]
match = { username = "admin" }
status = 403

# Fallback response when no body_match rule matches, the body isn't a JSON
# object, or body_match is empty.
status = 401
```

The route's own `path`/`status` (set outside of any `[[routes.body_match]]` block) acts as the fallback response when no rule matches.
