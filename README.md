# minippa upload action

Uploads a `.deb` package to a [`minippa`](https://github.com/iliabylich/minippa) server. It authenticates with GitHub OIDC, so no secrets are needed.

```yaml
jobs:
  upload:
    runs-on: ubuntu-latest
    permissions:
      contents: read
      id-token: write
    steps:
      # ... build or download the package

      - uses: iliabylich/minippa@push
        with:
          file: wget_1.2.3_amd64.deb
          url: https://external-name/upload
```

`file` is a path to a single file, globs are not expanded.

The server must have `MINIPPA_GITHUB_OWNER` set to the owner of the repository that runs the workflow.
