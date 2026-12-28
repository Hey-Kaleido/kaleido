# Desktop integrations

The shared Rust application owns connection state and the actions a model may request. Adapters implement provider protocols. SwiftUI and Slint display the actual connection state and results. Connecting or showing a panel should take effect directly after the user confirms the relevant configuration.

## Current capabilities

- Twitch: public chat, read-only, independent of OBS. A configured channel is enough with the current anonymous IRC connection, verified against a public channel. The [documented Twitch API](https://dev.twitch.tv/docs/chat/irc) uses user authorization, and the [recommended EventSub API](https://dev.twitch.tv/docs/chat/) is the migration target if anonymous IRC is removed.
- Discord: local RPC, already used for calls. The existing authorization must remain scoped to the Discord application. A public one-button setup also needs an approved Kaleido application ID from Discord.
- OBS: local WebSocket, with recording and broadcasting actions. Starting a broadcast requires confirmation.
- Weather: a user-selected town is sufficient to display local weather, without reading system location.

## Discord setup

In the [Discord Developer Portal](https://discord.com/developers/applications), create an application, then add `http://127.0.0.1` under **OAuth2 → Redirects** and enable **Public Client**. Leave **General Information → Interactions Endpoint URL** empty. The latter is for public HTTPS webhooks, which Kaleido does not use. The local IPC authorization explicitly requests a code with PKCE. The redirect URI belongs only to the subsequent token exchange. Discord requires RPC approval or a tester role for the application.

## Messaging candidates

| Provider | Supported integration | Constraint |
| --- | --- | --- |
| [Telegram TDLib](https://core.telegram.org/tdlib/getting-started) | Authenticated desktop client, conversation list and messaging | Requires Telegram application credentials and user authorization. |
| [Matrix client-server API](https://spec.matrix.org/v1.15/client-server-api/) | Rooms, message synchronization and sending | Encrypted rooms require client-side cryptography and device verification. |
| [Discord OAuth2](https://docs.discord.com/developers/topics/oauth2) | Authorized channels and bot messaging, plus the existing local call adapter | Personal-account automation outside the official API is prohibited. Local RPC message scope is restricted. |
| [WhatsApp Business Platform](https://developers.facebook.com/documentation/business-messaging/whatsapp/overview) | Business-number messages through the official Cloud API | The public API is for business accounts and requires cloud infrastructure. A local personal-account client is not offered by this API. |

Telegram and Matrix are the strongest candidates for a shared, cross-platform messaging panel. Each integration needs its own provider adapter and authorization lifecycle. Store secrets with the platform credential port. Sending messages must present a visible proposal and wait for confirmation. Keep the app useful without any account or integration.
