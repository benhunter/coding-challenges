# Test the GitHub Pages site locally

This repository is a Jekyll site using the `jekyll-theme-minimal` theme. GitHub builds and hosts it with the workflow in `.github/workflows/jekyll-gh-pages.yml`.

## Prerequisites

- Docker with the Docker daemon running
- A checkout of this repository

The Docker image supplies Ruby and Jekyll. The theme is installed at container startup so no Ruby tooling needs to be installed on the host.

## Build once

From the repository root:

```bash
docker run --rm \
  -v "$PWD:/srv/jekyll" \
  jekyll/jekyll:latest \
  sh -lc 'gem install jekyll-theme-minimal --no-document && jekyll build --trace'
```

The generated site is written to `_site/`, which is ignored by Git.

## Serve with live reload

```bash
docker rm -f coding-challenges-pages 2>/dev/null || true
docker run --name coding-challenges-pages --rm \
  -p 4000:4000 \
  -v "$PWD:/srv/jekyll" \
  jekyll/jekyll:latest \
  sh -lc 'gem install jekyll-theme-minimal --no-document && jekyll serve --host 0.0.0.0 --port 4000 --watch --force_polling'
```

Open [http://localhost:4000/](http://localhost:4000/). The server rebuilds the site when source files change. Stop it with `Ctrl-C`; if needed, clean up the container with:

```bash
docker rm -f coding-challenges-pages
```

The explicit [`index.md`](../index.md) is the homepage. It includes [`README.md`](../README.md), so the local build does not fall back to a directory listing.

## Test dark mode

Use the browser's developer tools to emulate `prefers-color-scheme: dark`, or switch the operating system/browser to dark mode. The dark theme is defined in [`assets/css/style.scss`](../assets/css/style.scss). Print preview should remain light.

## GitHub Pages deployment

Pushing to `main` triggers `.github/workflows/jekyll-gh-pages.yml`:

1. GitHub checks out the repository.
2. `actions/configure-pages` configures the Pages environment.
3. `actions/jekyll-build-pages` builds the site into `_site/`.
4. `actions/upload-pages-artifact` uploads the build.
5. `actions/deploy-pages` publishes it to GitHub Pages.

A pull request can be tested locally before merging; the deployment workflow runs after the change reaches `main`.
