# `minippa`

This project provides a Debian package server and it consists of two executables:

1. `minippa-bootstrap` generates the GPG key (run once)
2. `minippa-web`, the server itself

### Installation

Pick the one you like:

1. `cargo install minippa`
2. Download the latest binaries directly from the latest release

The release also contains a systemd service (`minippa.service`), which should slightly simplify your setup.

### Configuration

Both binaries are configured with environment variables:

```sh
MINIPPA_PORT=4242
MINIPPA_TOKEN=sekr3t
MINIPPA_DIR=/data-dir
```

The systemd service reads them from `/etc/minippa/env`, so put them there. For local development, copy `.env.example` to `.env`, `mise` loads it automatically.

Then generate a GPG key with `minippa-bootstrap`. The key that it generates is, of course, random every time but the metadata is static (`email = "owner@this-repo.org"` and `name = "Owner Name"`).

Then run `minippa-web`. It will start listening for incoming requests on "localhost:4242" (so you need a reverse proxy, something like Caddy or NGINX) and by sending packages to the `/upload` endpoint you'll import them:

```sh
$ curl -F "package=@wget_1.2.3_amd64.deb" -H "Token: sekr3t" "https://external-name/upload"
Package has been successfully processed
```

Where:

1. `https://external-name` is the URL of your machine
2. `-F "package=@file.deb"` attaches the file; the name of the part (`package`) is ignored, the server stores the package as `<name>_<version>_<arch>.deb` using its control file
3. `-H "Token: ..."` is where you attach a header with the token from your config file. If the token doesn't match, the server will reject your request.

### Client

On any client machine that has access to the server via HTTP(S), run **as sudo**

```sh
$ curl https://external-name/install.sh | bash
```

1. Yes, this server is not only capable of file upload and static file serving but it is also able to generate a dynamic install script. In fact, the only dynamic part there is the hostname that is taken from a request header.
2. The script installs the public GPG key that you previously generated
3. Then it creates an entry in "/etc/apt/sources.list.d/" that points to your server.

Then run `apt update` and you should see how `apt` hits your server. Now you can `apt install wget` (or any of the packages that you uploaded).
