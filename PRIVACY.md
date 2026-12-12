# Privacy Policy — BetterXEmbed

**Last updated:** December 12, 2026  
**Operator:** Strachamia Studios

This Privacy Policy explains how **Strachamia Studios** ("we", "us", or "our") handles information when you use the **BetterXEmbed** Discord bot ("the Bot").

## 1. Information We Process

BetterXEmbed is designed to process the minimum data necessary to function. When enabled in a Discord server channel, the Bot transiently accesses the following data **strictly in memory**:

- **Message content:** Inspected in real time solely to check whether a message contains an `x.com` or `twitter.com` post (`/status/`) URL. Messages that do not match are immediately ignored and discarded.
- **Author display information:** When a message matches, the Bot reads the author's server nickname (or global display name) and avatar URL to repost the message via a channel webhook.
- **Message attachments:** If a matching message includes attachments, they are temporarily downloaded into memory to be re-attached to the webhook repost, then immediately discarded.
- **Channel webhook metadata:** The Bot caches its own Discord channel webhook objects in memory while running to avoid repeated Discord API calls.

The Bot ignores Direct Messages (DMs), other bots, webhooks, and system messages.

## 2. Data Storage and Retention

- **No persistent storage:** BetterXEmbed does **not** use a database and does **not** store message content, user IDs, usernames, avatars, or attachments on disk or outside of Discord.
- **No content logging:** Message content and attachments are never written to log files.
- **No AI/ML training:** Message data is never used to train machine learning or artificial intelligence models.

All processed message data exists only transiently in memory for the duration of the repost operation and is discarded immediately afterward.

## 3. Third-Party Services

- **Discord:** The Bot operates on the Discord platform and interacts with the Discord API. Your use of Discord is governed by [Discord's Privacy Policy](https://discord.com/privacy).
- **FixupX (`fixupx.com`):** BetterXEmbed only rewrites matching URL text from `x.com`/`twitter.com` to `fixupx.com`. The Bot itself does not send user data or HTTP requests to `fixupx.com`; Discord's own embed proxy fetches the link preview. BetterXEmbed is an independent project and is not affiliated with X Corp., Twitter, or the FxEmbed/FixupX maintainers.

We do not sell, rent, or share any user data with third parties.

## 4. User Rights and Control

Because BetterXEmbed does not persistently store any personal data, there is no stored user data to access, export, or delete.

Server administrators can restrict where the Bot operates at any time by adjusting channel permissions (**View Channel**, **Manage Messages**, **Manage Webhooks**) or by removing the Bot from their server.

## 5. Children's Privacy

BetterXEmbed is intended for use on Discord in accordance with Discord's minimum age requirements. We do not knowingly collect or store personal information from anyone, including children.

## 6. Changes to This Policy

We may update this Privacy Policy from time to time. Any changes will be reflected by updating the "Last updated" date at the top of this document.

## 7. Contact

If you have any questions about this Privacy Policy, you can contact **Strachamia Studios** at:  
- **Email:** bonjour@nevylish.fr
