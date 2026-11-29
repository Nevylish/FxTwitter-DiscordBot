# FixupX

A Discord bot that replaces X and Twitter post links with FixupX links for better embeds. It reposts each matching message through a webhook with the author's display name, avatar, and attachments, then deletes the original once Discord confirms the replacement.

## Discord setup

1. [Invite the hosted bot](https://discord.com/oauth2/authorize?client_id=1424834006494478591&permissions=537193472&integration_type=0&scope=bot), or create your own bot in the [Discord Developer Portal](https://discord.com/developers/applications).
2. For a self-hosted bot, enable **Message Content Intent** under **Bot** and invite it with the `bot` scope.
3. Grant **View Channel**, **Manage Messages**, and **Manage Webhooks** in each server text or announcement channel where it should run.

## Run locally with Docker Desktop

Copy `.env.example` to `.env` and set `TOKEN` to your Discord bot token. Build and run the local image.

```sh
docker build -t fxtwitter-discordbot:local .
docker run --rm --env-file .env fxtwitter-discordbot:local
```

In a test channel, send a post link from a regular user account. Discord should show the same message with a `fixupx.com` link and remove the original after the repost. The Docker build runs the Rust tests before compiling the release binary. With Rust installed, you can also use `cargo test --locked` and `cargo run --locked`.

## Deploy with Docker Compose

With the same `.env` configuration, pull and start the GHCR image.

```sh
docker compose pull
docker compose up -d
```

GitHub Actions builds and tests pull requests. On `main`, it publishes the Linux AMD64 image to GHCR under the commit SHA and updates `latest`. Set `FXTWITTER_IMAGE_TAG` in `.env` to pin a particular published commit. For a private GHCR package, sign in to `ghcr.io` with an account that has package read access.

This project is independent of the [FxEmbed maintainers](https://fxembed.com/).
