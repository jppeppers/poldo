# Poldo

> [WARNING]
> This project is still VERY unfinished/barebones. Explore at your own risk.

A WIP side project rust to-do app using [iced.rs](https://iced.rs/). Using this to familiarize myself with both Rust as a language, and the iced framework.

Because the internet needed another todo list.

---

## Roadmap

- ~~Add user settings/preferences for gui~~
  - ~~remember window sizing~~
  - ~~remember pane split ratio between sidebar and main content~~
  - ~~implement settings window allowing users to change:~~
    - ~~theme~~
    - ~~font~~
    - ~~font size~~
    - ~~font weight~~
- Let users create/edit/delete lists
- Let users create/edit/delete items in lists
  - let items nest under other items (subitems)
    - Nested lists can be collapsed/un-collapsed for easier viewing/reading
  - add due dates to items
- Allow showing/hiding completed tasks
- Add keyboard shortcuts/toggles
  - allow toggling sidebar
  - allow switching sidebar from left to right of app
- User managed cloud backups (Google Drive, Dropbox, AWS, etc...)
- Possibly workspaces? (similar to [Obsidian](https://obsidian.md/)'s vaults)
- Possibly a mobile app
  - Cloud syncing between both mobile and non-mobile devices
- Notifications for upcoming/overdue tasks

---

## Known Issues

- We store a user's preferred font as a string on their "Preferences". When converting this to an &str to pass to iced::Font we have to leak that string. I'd love to find a way to then later manually free that memory later
  - possibly create a pointer to that data, store the pointer on Todo, then when the font is changed clear the data at the pointer? Sounds ok in theory, but I don't know enough Rust yet to know how to do it in practice. 
