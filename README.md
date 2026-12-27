# `minippa`

This project provides a Debian package server and it consists of two executables:

1. `minippa-bootstrap` generates the signing key (run once)
2. `minippa-web`, the server itself

### Installation

Pick the one you like:

1. Install the `.deb` from the latest release: `sudo apt install ./minippa_*_amd64.deb`. It comes with a systemd service (`minippa.service`).
2. `cargo install minippa`

### Configuration

Both binaries are configured with environment variables:

```sh
MINIPPA_PORT=4242
MINIPPA_TOKEN=sekr3t
MINIPPA_DIR=/data-dir
MINIPPA_SECRET_PATH=/etc/minippa/secret-key.asc
MINIPPA_GITHUB_OWNER=your-github-name # optional
```

`MINIPPA_SECRET_PATH` is the armored OpenPGP secret key used to sign the repository. The server only serves the indexed `.deb` files from `MINIPPA_DIR`, so the key is never exposed wherever it lives.

The systemd service reads them from `/etc/minippa/env`, so put them there. For local development, copy `.env.example` to `.env`, `mise` loads it automatically.

Then generate the signing key with `minippa-bootstrap`. It writes the secret key to `MINIPPA_SECRET_PATH`; the server derives the public key from it and serves it at `/public.gpg`. No `gpg` is needed on the server.

Then run `minippa-web`. It will start listening for incoming requests on "localhost:4242" (so you need a reverse proxy, something like Caddy or NGINX) and by sending packages to the `/upload` endpoint you'll import them:

```sh
$ curl --data-binary "@wget_1.2.3_amd64.deb" -H "Token: sekr3t" "https://external-name/upload"
Package has been successfully processed
```

Where:

1. `https://external-name` is the URL of your machine
2. `--data-binary "@file.deb"` sends the file as the request body, one package per request; the server stores it as `<name>_<version>_<arch>.deb` using its control file. Uploading a package replaces the existing one with the same name and architecture, so for example `amd64` and `arm64` builds are served side by side
3. `-H "Token: ..."` is where you attach a header with the token from your config file. If the token doesn't match, the server will reject your request.

### Uploading from GitHub Actions

If `MINIPPA_GITHUB_OWNER` is set, GitHub Actions workflows of that user or organization can upload packages without any token in secrets. Use the action from the [`push`](https://github.com/iliabylich/minippa/tree/push) branch of this repository:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: iliabylich/minippa@push
    with:
      file: wget_1.2.3_amd64.deb
      url: https://external-name/upload
```

The action sends the workflow's GitHub OIDC token in the `OIDC` header, the server checks its signature against GitHub's public keys and accepts it if the repository belongs to `MINIPPA_GITHUB_OWNER` (any repository of that owner is accepted).

If you request the token yourself, keep GitHub's default audience (`https://github.com/<owner>`), so don't pass `audience=`.

### Client

On any client machine that has access to the server via HTTP(S), run **as sudo**

```sh
$ curl -fsS https://external-name/install.sh | bash
```

1. Yes, this server is not only capable of file upload and static file serving but it is also able to generate a dynamic install script. In fact, the only dynamic part there is the hostname that is taken from a request header.
2. The script installs the public GPG key that you previously generated
3. Then it creates an entry in "/etc/apt/sources.list.d/" that points to your server.

Then run `apt update` and you should see how `apt` hits your server. Now you can `apt install wget` (or any of the packages that you uploaded).
