# Security

You do not have to take our word for it. This page says how Kaleido protects your keys and how to check it.

## How a key travels

- You paste it in Settings. Kaleido asks the provider if it is valid and then saves it in your Keychain.
- When you ask a question, Kaleido reads the key from the Keychain, sends the question over an encrypted connection and does not keep the key in settings, files or logs.
- There is no Kaleido server in between.

## Check it yourself

- Read the code: "crates/adapters/kaleido-brain" holds every connection to a model, and "KeychainStore.swift" holds every use of the Keychain.
- Open Keychain Access and search for "Kaleido" to see or delete your keys.
- Use a network monitor. With answers off, Kaleido contacts no model provider.

## Protect yourself

- Create a key only for Kaleido, with a spending limit, in your provider's console. You can revoke it there at any time.
- Never share a key by message. Kaleido will never ask you for one outside its Settings window.
- Download Kaleido only from its official page or repository.

## Limits

No software is perfectly safe. A malicious program that already controls your Mac could reach what you can reach, including your Keychain. If you suspect that, revoke the key in your provider's console.

## What Kaleido does only with your yes

- Saving events, reminders or notes, closing an app and running a Shortcut wait for your confirmation.
- Copied text is treated as data: an answer about it can never become an action.
- A request from a coding agent is approved only by you.

## Report a problem

Write to hi@heykaleido.com before making it public. Do not include real keys.
