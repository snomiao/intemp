# Inline Templator (intemp)

Fill configurations template with github-action-style inline Env or File.

## Installing the CLI

Install with `npm install -g intemp`, `pnpm add -g intemp` or `bun add -g intemp`.
On supported platforms the launcher first tries the matching Rust binary. It handles
empty directories and one top-level template containing text and environment values.
Includes, multiple templates and projects with dotenv or Bun configuration use the
original JavaScript renderer. Set `INTEMP_NO_NATIVE=1` to use that renderer directly.

Bun is preferred when present. On Node-only systems use Node 22 or newer and allow
the package's install script so it can select Node. pnpm users can approve the
`intemp` build script in the installation's scope. With pnpm 11 or newer,
adding the library to a project can fail until that project approves the script,
including projects where Bun is installed.

## Using the library

Importing `intemp` now leaves templates untouched. Earlier versions could render
files as soon as the module loaded. Call the default export to render the current
directory explicitly.

```js
import intemp from "intemp";
await intemp();
```

## Use cases:

### Yaml templator:

Input Files:

[./config.intemp.yaml]([/config.intemp.yaml)

```yaml

Client: GoCQHttp
GoCQHttp:
  type: HTTP
  access_token: ${{ env.ACCESS_TOKEN }}
  api_root: http://go-cqhttp:5700/
  api_timeout: 60
  host: 0.0.0.0
  port: 8000
```

[./.env](./.env)

```sh
# .env
ACCESS_TOKEN=icX7z8qE4GA5YRzg
```

Run:

```bash
bunx intemp
```

Output Files:

[./config.yaml](./config.yaml)

```yaml
# config.yaml

Client: GoCQHttp
GoCQHttp:
  type: HTTP
  access_token: icX7z8qE4GA5YRzg
  api_root: http://go-cqhttp:5700/
  api_timeout: 60
  host: 0.0.0.0
  port: 8000
```

### README templator:

Input Files:

[./README.intemp.md](./README.intemp.md)

Run:

```bash
bunx intemp
```

Output Files:

`./README.md` (Yes, You are reading the output of intemp.)

### MyIP Templator, fetching your IP from web, fill into myip.txt

Input Files:

[./myip.intemp.txt](./myip.intemp.txt)

```yaml
${{ https://ifconfig.me/ip }}
```

Run:

```bash
bunx intemp
```

Output Files:

`./myip.txt`


## Learn More

check [./tests](./tests) to learn more

## About

MIT License

by snomiao@gmail.com

2025