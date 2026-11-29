use std::{collections::HashMap, env, error::Error, sync::LazyLock};

use regex::Regex;
use serenity::{
    all::{
        Attachment, ChannelId, ChannelType, Context, CreateAllowedMentions, CreateAttachment,
        CreateWebhook, ExecuteWebhook, GatewayIntents, Message, MessageType, Permissions, Ready,
        Webhook, WebhookType,
    },
    async_trait,
    prelude::{Client, EventHandler},
};
use tokio::sync::Mutex;

const WEBHOOK_NAME: &str = "FixupX";
static POST_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"https?://(?:x|twitter)\.com/((?:[A-Za-z0-9_]+|i/web)/status/[0-9]+(?:/[A-Za-z0-9_-]+)*)(?:\?[^\s<>()\[\]{}"'`|]*)?"#,
    )
    .expect("valid X post URL pattern")
});

fn rewrite_posts(content: &str) -> std::borrow::Cow<'_, str> {
    POST_URL.replace_all(content, |captures: &regex::Captures<'_>| {
        let suffix = captures[0].split_once('?').map_or("", |(_, query)| {
            let end = query.trim_end_matches(['.', ',', '!', ';', ':']).len();
            &query[end..]
        });
        format!("https://fixupx.com/{}{suffix}", &captures[1])
    })
}

#[derive(Default)]
struct Bot {
    webhooks: Mutex<HashMap<ChannelId, Webhook>>,
    attachment_client: reqwest::Client,
}

impl Bot {
    async fn download_attachment(
        &self,
        attachment: &Attachment,
    ) -> reqwest::Result<CreateAttachment> {
        let bytes = self
            .attachment_client
            .get(&attachment.url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?;
        Ok(CreateAttachment::bytes(
            bytes.to_vec(),
            &attachment.filename,
        ))
    }

    async fn webhook(&self, ctx: &Context, channel: ChannelId) -> serenity::Result<Webhook> {
        let mut webhooks = self.webhooks.lock().await;
        if let Some(webhook) = webhooks.get(&channel) {
            return Ok(webhook.clone());
        }

        let bot_id = ctx.cache.current_user().id;
        let existing = channel.webhooks(&ctx.http).await?.into_iter().find(|hook| {
            hook.kind == WebhookType::Incoming
                && hook.name.as_deref() == Some(WEBHOOK_NAME)
                && hook.user.as_ref().is_some_and(|owner| owner.id == bot_id)
                && hook.token.is_some()
        });
        let webhook = match existing {
            Some(webhook) => webhook,
            None => {
                channel
                    .create_webhook(&ctx.http, CreateWebhook::new(WEBHOOK_NAME))
                    .await?
            }
        };
        webhooks.insert(channel, webhook.clone());
        Ok(webhook)
    }
}

#[async_trait]
impl EventHandler for Bot {
    async fn ready(&self, _ctx: Context, ready: Ready) {
        println!("Connected to Discord as {}", ready.user.name);
    }

    async fn message(&self, ctx: Context, message: Message) {
        let Some(guild_id) = message.guild_id else {
            return;
        };
        if message.author.bot
            || message.webhook_id.is_some()
            || !matches!(
                message.kind,
                MessageType::Regular | MessageType::InlineReply
            )
        {
            return;
        }

        let content = rewrite_posts(&message.content);
        if content == message.content {
            return;
        }

        let bot_id = ctx.cache.current_user().id;
        let can_replace = ctx.cache.guild(guild_id).is_some_and(|guild| {
            let Some(channel) = guild.channels.get(&message.channel_id) else {
                return false;
            };
            if !matches!(channel.kind, ChannelType::Text | ChannelType::News) {
                return false;
            }
            guild.members.get(&bot_id).is_some_and(|member| {
                guild
                    .user_permissions_in(channel, member)
                    .contains(Permissions::MANAGE_MESSAGES | Permissions::MANAGE_WEBHOOKS)
            })
        });
        if !can_replace {
            return;
        }

        let member = message.member.as_deref();
        let username = member
            .and_then(|member| member.nick.as_deref())
            .unwrap_or_else(|| message.author.display_name());
        let avatar = member
            .and_then(|member| member.avatar)
            .map(|hash| {
                let extension = if hash.is_animated() { "gif" } else { "webp" };
                format!(
                    "https://cdn.discordapp.com/guilds/{guild_id}/users/{}/avatars/{hash}.{extension}",
                    message.author.id
                )
            })
            .unwrap_or_else(|| message.author.face());

        let mut files = Vec::with_capacity(message.attachments.len());
        for attachment in &message.attachments {
            match self.download_attachment(attachment).await {
                Ok(file) => files.push(file),
                Err(error) => {
                    eprintln!(
                        "Could not download attachment {}: {}",
                        attachment.id,
                        error.without_url()
                    );
                    return;
                }
            }
        }

        let channel = message.channel_id;
        let webhook = match self.webhook(&ctx, channel).await {
            Ok(webhook) => webhook,
            Err(error) => {
                eprintln!("Could not prepare webhook in channel {channel}: {error}");
                return;
            }
        };
        let replacement = ExecuteWebhook::new()
            .content(content.into_owned())
            .username(username)
            .avatar_url(avatar)
            .allowed_mentions(CreateAllowedMentions::new())
            .files(files);

        if let Err(error) = webhook.execute(&ctx.http, true, replacement).await {
            let mut webhooks = self.webhooks.lock().await;
            if webhooks
                .get(&channel)
                .is_some_and(|cached| cached.id == webhook.id)
            {
                webhooks.remove(&channel);
            }
            eprintln!("Could not repost message {}: {error}", message.id);
            return;
        }

        if let Err(error) = message.delete(&ctx.http).await {
            eprintln!("Could not delete original message {}: {error}", message.id);
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();
    let token = env::var("TOKEN").map_err(|_| "Set TOKEN to the Discord bot token")?;
    if token.trim().is_empty() {
        return Err("Set TOKEN to the Discord bot token".into());
    }

    let intents =
        GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = Client::builder(token.trim(), intents)
        .event_handler(Bot::default())
        .await?;
    client.start().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::rewrite_posts;

    #[test]
    fn replaces_multiple_posts_and_preserves_surrounding_markdown() {
        assert_eq!(
            rewrite_posts(
                "See [this](https://x.com/user/status/123?s=20), \
                 <http://twitter.com/other/status/456/photo/1?t=abc>, \
                 and https://x.com/i/web/status/789!"
            ),
            "See [this](https://fixupx.com/user/status/123), \
             <https://fixupx.com/other/status/456/photo/1>, \
             and https://fixupx.com/i/web/status/789!"
        );
    }

    #[test]
    fn ignores_profiles_unrelated_domains_and_already_fixed_links() {
        let content = "https://x.com/user https://x.com.example/user/status/123 https://fixupx.com/user/status/123";
        assert_eq!(rewrite_posts(content), content);
    }
}
