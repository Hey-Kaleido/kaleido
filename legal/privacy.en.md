# Privacy

Last updated: December 27, 2026.

Kaleido has no accounts, no servers and no analytics. We cannot see what you do with it, because nothing is sent to us.

## Your API keys

- A key you add is stored in the Keychain of your Mac, encrypted by macOS. It does not sync to iCloud.
- It is sent to one place only: the provider you chose, to answer you. Settings, Assistant shows the exact address before you save it.
- Each key belongs to one address. If you change the address, Kaleido does not send the old key there.
- Kaleido refuses addresses without encryption, unless the server runs on your own Mac, and it does not follow redirects of other servers you add.
- We never receive, store or see your keys. You can erase one at any time in Settings, Assistant.

## What is sent when a model answers

By default the model of Apple Intelligence on your Mac answers, and nothing is sent. This section applies only after you choose another provider in Settings. Then, if your Mac has Apple Intelligence, it still works out what you want on your Mac, and Kaleido sends to your provider only what needs an answer or what it could not work out. If your Mac does not have it, your provider reads everything you ask for, orders included. Kaleido sends:

- your words, up to six recent questions and answers of the same conversation, and the current date and time;
- the text you copied, only when you ask about it, for example "summarize what I copied".

If you choose Claude Code, the same text goes to the Claude Code installed on your Mac, which sends it to Anthropic with its own session. Kaleido turns off its tools, so it cannot open your files, and never sees its token.

Your calendar, reminders, files, name, microphone audio and screen are never sent. The provider handles what it receives under its own policy and may keep it for some time. For Claude, see the [Anthropic privacy center](https://privacy.claude.com). For other servers, read their policy before you add them.

## What stays on your Mac

- Your settings, including the name you want to be called.
- A weekly journal that stores what kind of thing you finished and when, never its content.
- Your calendar and reminders, which Kaleido reads through macOS and does not copy anywhere else.
- Your voice, which macOS transcribes on this Mac. No audio is saved.
- Spoken answers, which the voices of your Mac read, or the natural voice if you download it. Nothing is recorded.
- What your widgets show, in one file that only your Mac account can read: your day, the song that plays, your focus, your week and the weather. macOS draws the widgets from it. It is rewritten as things change, deleted when you remove the last widget, and not sent anywhere.
- Your wallpaper. A picture or video you choose stays where it is; Kaleido saves only its path.
- Your clipboard history, only if you turn it on: up to 30 texts, in memory, erased when you quit. Texts marked as secret by a password manager are not read.
- The files on the shelf: Kaleido remembers where they are until you quit and does not copy or read them.
- Screen recordings, which are saved in the folder "Kaleido" inside Movies. You pick what to record each time. They have the sound of your Mac, not your microphone.
- The sound of an app, only while you give it another volume or while Kaleido checks that it can. It is played again at once and nothing is recorded.
- Text, codes and colors you ask for from the screen. macOS reads them on this Mac, Kaleido copies the result and does not keep the image.
- The name and progress of what your browser saves in Downloads, which macOS shares while it lasts. Kaleido does not open or list your files, and keeps nothing. You can turn it off.
- The camera mirror, which is never recorded.
- The activity of your coding agents and the names of their sessions, which reaches Kaleido through a private connection inside your Mac.
- What you ask for, which the model of Apple Intelligence reads on this Mac to work out what you mean and to answer you, if you have it on. Kaleido keeps no copy.
- The conversation with a model, which lives in memory and is forgotten after ten minutes without questions or when you quit.

## Other connections

- The cover of a Spotify song is downloaded from the address Spotify gives.
- A Spotify link, only when you paste it: Kaleido asks open.spotify.com for its title and its picture, and shows the picture from there. Spotify sees that address and your internet address, as any site does. The link, its title and the address of the picture are kept in your settings until you remove them.
- Your Apple Music playlists and songs, only if you allow it: Kaleido asks the Music app inside your Mac, and keeps nothing.
- The titles and addresses of your open tabs, only when you ask for a tab or a link, and only if you allow it: Kaleido compares them inside your Mac and keeps nothing. A link you ask for goes to your clipboard.
- The picture of a YouTube video is downloaded from YouTube. To find it, Kaleido asks the browser for the address of the tab with that video, only if you allowed it, and keeps nothing.
- Lyrics, only if you turn them on: when you open them, Kaleido sends the title, artist and length of that song to lrclib.net, a community collection. That site also sees your internet address, as any site does. Lyrics are kept in memory and forgotten when you quit.
- The weather, only if you write a town in Settings: Kaleido sends that name once to find it: to Apple Maps on macOS, or to nominatim.openstreetmap.org, the search service of OpenStreetMap, on Windows and Linux. While the weather widget is on the desktop, or when you ask, it sends the coordinates, rounded to about one kilometer, to api.met.no, the service of the Norwegian Meteorological Institute. Each one sees your internet address, as any site does. The town is kept in your settings until you remove it, the forecast stays in memory, and in the file of the widgets while that widget is on the desktop, and Kaleido never reads your location.
- If you connect OBS, Kaleido starts and stops its recording or stream and reads their state, inside your Mac. The password is stored in your Keychain. Going live waits for your yes.
- The natural voice, only if you press Download: Kaleido takes its files from huggingface.co, which sees your internet address, as any site does. After that it works without the internet, and what it says never leaves your Mac.
- New versions, only when you press Check for Updates or turn on the daily check, which is off at first: Kaleido asks github.com which version is the newest and, if you press Update, downloads it from there. GitHub sees your internet address, as any site does. Kaleido does not say which version you have, and installs only a file with its own signature.
- The chat of the Twitch channel you write in Settings, only while it is on screen. Kaleido joins without an account, so Twitch receives the name of the channel and your internet address. It cannot write. Messages are kept in memory and forgotten when you close it.
- AirDrop sends the files on the shelf only when you press it and choose who receives them.
- macOS may download Apple's speech models for the languages in your Mac's settings.
- A web search opens Google in your browser, a video search opens YouTube, a place opens Apple Maps, and a music search opens Spotify or Apple Music. Those services receive your search.
- If you connect Discord, Kaleido reads who is in your current call and who is talking, and can mute you, deafen you or leave the call, through the Discord app on your Mac. To get that permission it exchanges a code with discord.com, using the application ID you entered. The permission is stored in your Keychain. Names of people in the call are shown and not saved.
- Asking a coding agent opens it in your terminal with your question. From there its own terms apply.

## Permissions

Kaleido asks for each permission when you use its feature: calendar, reminders, microphone, camera, the sound of other apps, automation of other apps, and Accessibility. Accessibility is used to move the pointer one pixel so chat apps see you as active and, if you turn it on, to notice when you hold the right Option key. Keys you type are never stored or sent. You can withdraw any permission in System Settings.

## Erasing everything

- Remove your keys in Settings, Assistant, and disconnect your agents, Discord and OBS in Settings, Connections.
- Delete the recordings you do not want from the folder "Kaleido" inside Movies.
- Quit Kaleido and delete the folder "Kaleido" inside Library, Application Support.
- Run "defaults delete com.heykaleido.mac" in Terminal to erase settings and journal.

Since we hold no personal data about you, there is nothing for us to access, correct, delete or sell. If that ever changes, this page will change first and Kaleido will ask you.

## Contact

Eduardo Gonzalez Gonzalez, hi@heykaleido.com.
