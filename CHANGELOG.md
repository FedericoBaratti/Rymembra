# Changelog

Format [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versions
[SemVer](https://semver.org/).

## How versioning works here

One number for the whole monorepo. It is written in five files — the root
`Cargo.toml`, which the eighteen workspace members inherit,
`apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json`, and the
two lockfiles that repeat it, `Cargo.lock` and `apps/desktop/package-lock.json`
— and `npm run check:version` fails `verify` if they don't agree. It changes with `npm run
version:set -- <version>`, never by hand.

Why one number instead of five: the version ends up in places the user sees —
the installer's name, the version in the startup log and in *Settings →
Updates*, the release the update check compares with — and those places read it
from different files. Independent numbers are chances to diverge; in the old
tree's `release/` folder there are still `Rymembra Setup 0.9.13.7.26.2.exe` and
`0.9.14.7.26.2.exe` sitting next to `0.9.14.7.26.3.exe`, which is this problem
in the form of artifacts. (That tree also had a phone app, which read the
version to decide whether the protocol was compatible. The phone app of this
repository is the same application and carries the same number: what two
devices need in order to understand each other is decided by the numbers of
the protocols themselves — the “major” item below — not by this one.)

What increments what:

- **patch** — everything the application does to itself, however much of it
  there is: fixes, and features too — see the second amendment below;
- **minor** — a release after which something *outside* Rymembra has to keep up:
  a skin that must declare a token it did not declare before, a phone that must
  send a field it did not send before. Nothing breaks in the meantime — that is
  what separates this from a major;
- **major** — an incompatible change to the skin format
  (`SKIN_FORMAT_VERSION`), to the transport protocol
  (`SKIN_TRANSFER_PROTOCOL`, the old phone app's, which this repository does
  not have) or, since 3.1.0, to the «Listen together» protocol
  (`rymembra_insieme::messaggi::VERSIONE`) — and, since 3.3.0, to those of
  the device link, the `/1` of `rymembra/lontano/1`, `rymembra/associa/1` and
  `rymembra/insieme/1` — that is, the points at which an updated device would
  stop understanding one that stayed put.

### Migrations and the number — amended in 2.3.1

That list used to end the minor clause with «and every database migration
(migrations only go forward: a minor is the signal that going back requires a
restore)». 2.3.1 migrates the schema and is a patch, so rather than leave the
document arguing with the release, here is what that clause was protecting and
where it went.

A migration cannot be undone. There is no `down` — a migration that claimed to
know how to go back would be claiming to rebuild information it had just thrown
away — and a database written by a newer version **refuses to open** in an
older one, with `db.versionAhead`, instead of being «fixed». That is true of
*every* migration, the purely additive ones included: a column nobody older
reads is still a `user_version` nobody older accepts.

Which is precisely why the number was the wrong place to say it. It made «this
release adds a column» and «this release adds a feature» the same
announcement, and it left no honest way to ship a fix that happens to need a
column. So the warning moves out of the number and into the text: **every
release that migrates names its migrations in its own entry and says what
going back would cost.** The number goes on meaning what it means everywhere
else. 2.3.1 is the first release under this rule, and its section is below.

### Features and the number — also amended in 2.3.1

The other clause in that list used to read «**minor** — new features», and
2.3.1 argued with it just as loudly. This release adds a Folders panel, a
window zoom, a guided tour, a word-level lyric editor, animations in the skin
format and a profile that carries the whole library — and it is a patch. Same
treatment: here is what that clause was protecting and where it went.

It was protecting somebody deciding whether to update now, and the way it did
that was by making the number a measure of **size**. Size is the one thing
about a release that two honest readers score differently. Is a folder tree
drawn from a column `tracks` has always had a new feature, or a second view of
one that was already on screen? Is a window zoom a feature, or the fix that a
laptop running at 1.75 had been owed since the first frame? Every release
under that rule spent a paragraph arguing which half it was in — the 2.3.0
entry below does it twice, in its first two sentences — and a rule that has to
be re-argued every time is not doing the work of a rule.

So the announcement moves out of the number and into the text, exactly as the
warning about migrations did one paragraph ago. **What a release adds is what
its entry says it adds**, and an entry is not shorter for the number in front
of it being smaller — the 2.3.1 entry below is the proof. The number goes back
to the single question it can answer the same way twice — whether a copy that
updated and a copy that did not still understand each other — and that
question is what `major` and `minor` were already about. `patch` gets
everything else, which is most of what happens here.

Entries older than 2.3.1 argue their number under the rule that was in force
when they were written. They are a record of what shipped and are left as they
were, not restated.

## [3.3.1] — 2026-12-12

**Music from the network without the stutter, and commands that answer at
once.** A track that plays from another of your devices, from a «Listen
together» session over the internet, from a cloud folder or from a catalog
stuttered on a slow line, and volume, pause and seek waited for the network.
The two had the same causes. The thread that decodes was also the one that
executes commands, and it waited for the network inside a read; and the reader
could use a block only once it had arrived whole, asked for one block ahead and
for one at a time. This release moves the waiting off that thread and rebuilds
the reader; a track that the line cannot carry now pauses cleanly instead of
stuttering, and a lossless track that comes through a relay or over mobile
data arrives as a light copy the owner makes for it — or stays where it is,
when the device that plays has a copy of its own. Files on the disk and
«Listen together» at home play exactly as before.

**And a phone that stays cool.** A test build of this release, on a phone
playing from a PC through a public relay, ran hot for an afternoon and
drained its battery. The diary said why, and none of it was the music: the
sound analysis ran on the phone — on battery, on two threads, six hours of
loudness measurements that all timed out and were all rescheduled for the
next day —, Android kept answering «speaker» and «earpiece» in turns and
every answer rebuilt the player and downloaded the playing track again, and
the next track was opened in a race with the playing one, given up after 15
seconds and opened again at once, while the given-up download went on. This
release fixes the three, sends the page nothing while it cannot be seen, and
brings the volume of your PC's tracks to the phone with the catalog, so that
the phone never has to measure them.

**And a phone that works like the streaming apps.** On Android, Rymembra now
behaves like the big music apps while keeping its own look and every one of
its extras: three tabs and «Create», a Library that is one list with pinned
items and playlist folders, a search with your recent searches and the genres
of your library, «+» and «Saved in» in place of the heart, swipe right to
queue, the sleep timer and «Share» in the ⋮ menu, a search inside a playlist
or an album, and suggestions under your playlists. Playlist folders, pins and
a playlist's own cover travel with playlist sync, so the computer shows them
too.

### The number

**3.3.1 is a patch**, by the rules at the top of this file: after it nothing
outside this copy of Rymembra has to keep up. That holds for the volume in the
catalog too: a row carries it in a field a 3.3.0 device does not know and
ignores, absent when there is nothing to say, so a row without it is the same
bytes as before and a 3.3.0 device and a 3.3.1 one go on reading each other's
catalog in both directions. The device link still speaks
`rymembra/lontano/1`, `rymembra/associa/1` and `rymembra/insieme/1`, and the
«Listen together» protocol is still 1: a device on 3.3.0 and one on 3.3.1 play
each other’s tracks in both directions. The additions on the wire are two
capabilities declared in the presence, and one field. The capability
`insieme-flussi`: a 3.3.0 device does not declare it and is treated as before.
The capability `connect`, behind which a device answers three new requests —
what plays there, a button of its player, and the music moved to it —, the
buttons and the moves with a limit of their own, 120 a minute for each device:
a device that does not declare it, a 3.3.0 one too, is never sent them, and
«Devices» leaves it out.
And a field `leggera` in the read of a track and in the header of its answer,
absent when false, with the bitrate asked for (`kbps`, absent for the 160
kbit/s of before): a 3.3.0 device that is asked for the light copy ignores the
fields and sends the file, and its header says so. The two new preferences — the buffer and «Streaming
quality» — are rows of `settings` that 3.3.0 does not read; «Streaming
quality» also writes the switch of the earlier 3.3.1 builds, «Original quality
on slow links too», on when the level is «Original» on both networks.
The sync document carries playlist folders, pins and covers in optional fields
that 3.3.0 skips, as it skips every field it does not know, and a device that
understands them says so with the capability `raccolta-1`; a playlist that a
3.3.0 device writes keeps the folder and the cover it had. The schema moves to
45, which a 3.3.0 refuses to open: see the next section.

### Database — migrations 044 and 045, and going back

- **044 `raccolta`** adds `playlist_cartelle` (playlist folders: flat, with a
  random key, and a tombstone for a deleted one so the deletion travels),
  `playlists.cartella` (the folder a playlist is in), `raccolta_fissati` (the
  pinned items; «Favorites» is born pinned with date zero, so any real
  choice — here or on another device — wins over it) and `contesti_ascoltati`
  (where music was started from, for the Home's recent tiles and the
  Library's «Recents»; it stays on this device, and a trigger removes the
  context of a deleted playlist). Nothing that exists is rewritten. The
  playlist's own cover uses `playlists.cover_art_hash`, which was already there.
- **045 `scaricati`** adds `raccolte_scaricate` (the playlists, albums and
  «Favorites» with «Download» on) and `file_scaricati` (the files Rymembra
  wrote for them, with the track they came from and their size and date when
  written). Two new tables: nothing that exists is rewritten. Both stay on this
  device — not in sync, a profile or a backup.
- **A 3.3.0 refuses a database at 44 or 45** with `db.versionAhead`. On a
  computer each open that migrates makes a copy first —
  `rymembra.db.schema-043.bak` before the 44, `rymembra.db.schema-044.bak`
  before the 45 — and *Settings › Library and data* offers «Go back to the copy
  from before the update». By hand: close Rymembra, from the tray too; delete
  `rymembra.db-wal` and `rymembra.db-shm`; **copy**, don't rename, the `.bak`
  over `rymembra.db`. Without the copy, the recipe at the top of
  `045_scaricati.sql` takes the database back to 44 — which collections were
  downloaded is lost, the files stay in the downloads folder and in the
  library as if they came with «Download here» — and then the one at the top
  of `044_raccolta.sql`, run with Rymembra closed, takes it back to 43: the
  playlist folders are lost (every playlist goes back to the root), and so are
  the pins and the Home's recents; playlists, their tracks and their covers
  stay.
- **On a phone there is no going back** without uninstalling: Android does not
  install an older version over a newer one.

### Security — what the new paths keep

- **A block used while it arrives is checked like a whole one.** A read from
  another device is still refused if it is longer than what was asked for, the
  file’s version is checked on the header of every read, and a read that stays
  silent for 20 seconds ends.
- **Several «Listen together» streams on one connection, counted.** Over the
  internet a host accepts at most 6 streams per connection, only from linked
  keys as before, and each stream runs its own Noise handshake against the
  paired key: sharing the connection shares the QUIC transport and nothing
  else.
- **Catalog tracks are kept no longer than before.** One request in flight and
  at most two windows of 2 MiB in memory, whatever the buffer setting below
  says; a test fails if either is ever exceeded, seeks included. The new buffer
  is memory only and for your own tracks: nothing of any network track is
  written to disk by it.
- **The new diary lines carry numbers only** — codes, times, bytes, «direct» or
  «relay». No address, no device key, nothing about what is playing.
- **The volume that travels with the catalog is numbers only**, and only to
  linked devices, inside the encrypted connection, like the rest of the
  catalog: the ReplayGain tags of a shared track and the loudness and peak the
  owner measured. A malformed value is read as «no volume», never as a
  rejected page, and is clamped to sensible ranges before it is written.
  PRIVACY.md says so.
- **Sharing a file shares a copy, and only of a track that is wholly here.**
  «Share › The file» copies the track into the app's cache folder
  `condivisi`, the only new folder the `FileProvider` shows to other apps, one
  copy at a time. A cloud track, another device's, a catalog track or a piece
  of a CD image is refused by the core (`file_da_condividere`), not only by
  the menu. The diary records the size in bytes and nothing else; a shared
  text is cut at 2,000 characters.
- **Folders, pins and covers from other devices are untrusted.** Every map has
  a cap — 1,000 folders, 1,000 pins with their tombstones, keys up to 1 KiB,
  300 covers per document, 96 KiB each and 8 MiB in all per device — and an
  entry over a cap, or a cover that is not a cover hash with hexadecimal
  bytes, is dropped on its own, like every unreadable record. A cover chosen
  on this device is read up to 20 MiB and decoded from its bytes, whatever
  its name says.
- **A device offers its tracks to a «Listen together» host only through the
  usual door.** Only to a host that is a linked device, not revoked, and only
  the tracks it already shares with it — the same check the host makes when a
  member names one of its tracks. Anyone else gets an empty answer, one
  request is read at a time, and the host takes the answer only from the
  member it asked, for the rows it asked, within 8 seconds.
- **Libraries updated for advisories published after the release was
  prepared.** `snow` 0.10.0 → 0.10.3, the Noise library of «Listen together»:
  a tampered, unauthenticated handshake message could leave a handshake that
  no longer completed (RUSTSEC-2026-0626). With it `curve25519-dalek` goes to
  5.1.0 (RUSTSEC-2026-0620, which only touches the AVX-512 backend that
  Rymembra does not build), and `serde_json` to 1.0.157 (RUSTSEC-2026-0649,
  0650, 0659). `serde` and `pin-project-lite` leave versions their authors
  withdrew. Only `Cargo.lock` changes; THIRD-PARTY-NOTICES.md follows.

### New — the phone works like the streaming apps

- **Tabs.** Home, Search and Library, plus «Create»: new playlist, smart
  playlist, playlist folder, import a playlist file, «Listen together».
  Everything else — «Listen together», the history («Recents»), devices,
  imports, disk folders, Settings — is in a side panel opened from the
  Rymembra mark at the top left. Back closes a sheet, the panel, a filter or
  the reorder mode before it goes back a page.
- **The Library is one list**: playlists, playlist folders, albums, artists and
  «Favorites», with up to 20 pinned items on top. Chips filter it — «Downloaded»
  keeps what has «Download» on —, it sorts by Recents, Recently added,
  Alphabetical or Creator, and shows as a list or a grid — and it remembers.
  Swipe right on an item to pin or unpin it; press and hold, or tap its ⋮ (on
  grid tiles too), for its menu: pin, move to a folder, rename, delete.
- **Home** starts with a grid of the eight places you last played from; a tile
  for «Favorites» or a disk folder opens it without leaving the Home tab.
- **Search** shows your recent searches — each removable, or all at once —
  and the genres of your library as tiles, each opening its own page. While
  you type: the top result, then tracks, artists, albums and playlists, with
  chips; Explore on Enter, as before.
- **Playlists and albums** have a search field above the header: pull down to
  find it. A playlist you made has «Add» (suggestions and a search),
  «Edit» (name, description, a cover chosen on the phone, and «Reorder and
  remove tracks», with a grip to drag by) and «Sort», and ten suggestions at
  its bottom, chosen from your library without the network — «Refresh» asks
  for others. A playlist's own cover replaces the mosaic.
- **«+» and «Saved in».** Where the heart was, in Now Playing and on the rows,
  a «+» saves the track to «Favorites», and the notice that says so offers
  «Change». When it is saved, the check opens «Saved in»: «Favorites» and
  your playlists, each with a checkbox, and «Done» applies only what you
  changed. The notification and Android Auto show the «+» and the check too;
  there they switch the like.
- **Swipe right on a track to queue it**, with a vibration. It never starts
  from the leftmost edge of the screen, which belongs to Android's back
  gesture.
- **The ⋮ menu** of Now Playing has the sleep timer — 5, 10, 15, 30, 45 or 60
  minutes, or the end of the track. A track's menu has «Share», which asks
  each time: the text «Title – Artist · Album», or the file. An album's has
  «Add to playlist», «Go to artist» and «Share»; a playlist's has «Play
  next», «Add to queue», «Pin» and «Move to folder».

### New — downloads, as in the streaming apps

- **«Download» on a playlist, an album or «Favorites», on the phone.** The
  round button next to «Play» and «Shuffle» (above the list for «Liked
  songs») keeps the collection on the phone: the tracks that are only on
  another device come down into the downloads folder as real files — the
  «Download here» queue, with its notification — and the scan puts them in
  the library, where the copy of the phone plays first. It stays in step: after
  every read of the other device's catalog a track added to the playlist comes
  down, and one removed goes away. A smart playlist has no button: its
  membership is not saved, every device works it out.
- **Turning it off asks first, and removes only what Rymembra wrote for the
  collection.** A file goes away only if no downloaded collection still holds
  the track, if the other device still has it (otherwise this copy may be the
  last one: it stays), if its size and date are still the ones it was written
  with (a file you retagged or moved stays). Having played it here does not
  keep it, as in the streaming apps: its plays go among the stats kept for 90
  days. What came down with «Download here» is never removed. The row goes
  with the file, the way «Remove from library» does it: its places in
  playlists move to the other device's copy.
- **A playlist renamed on another device stays downloaded.** A rename travels
  as the old name's tombstone plus a playlist with the new name; the phone
  recognises it by its creation date, which a rename keeps, and «Download»
  moves to it instead of the files going away. A playlist deleted elsewhere
  takes «Download» with it, as a deletion here does.
- **What it does not do yet.** The download quality is the original file's —
  the quality levels are for streaming; and there is no offline mode.
  Downloads start, and continue file after file, only while at least 1 GB stays
  free on the phone, and only from a device that answers; on mobile data they
  follow «Download over mobile data». A track that does not come down three
  times in a row for a reason of its own waits for the next start; the network
  going away, mobile data without permission or a full disk do not count.

### New — Connect: the music of one device, from another

- **A «Devices» button** lists your linked devices that answer now: on the
  computer in the player bar, or at the top of the column on the right when
  that is open; on the phone at the bottom left of «Now playing», and in the
  side panel. Pick one to see what plays there, and pause it, skip or go back.
- **«Listen here»** brings the music of the other device here, from the point
  where it was, and pauses it there; **«Play there»** does the opposite.
  Tracks the receiving device does not have are left out.
- Both devices need this version. Connect is not available during «Listen
  together» — on either device, and «Devices» says so —, there is no volume
  control, and a phone asleep with the screen off does not answer.

### New — «Listen together» with the other device’s tracks

- **The host can play a track that lives only on a device in the session.**
  The computer that hosts can double-click, queue or «play next» a track of
  the phone that follows it, and the phone that hosts a track of the
  computer: instead of the error, the host asks that device, which offers the
  track to the session as if it had added it itself, and the music starts when
  it arrives. Lists that mix the two keep their order.
- **Hosting with such tracks in the queue no longer fails.** They stay out of
  the session, a notice says how many, and your queue has them again when the
  session ends.
- **When it cannot be done, the message says why**: the device is not in the
  session or not linked to the host; it has a version that cannot offer
  tracks (both devices need this one); or it did not answer in time. A track
  of a third device stays out, as before.
- A gesture brings at most 200 of the other device’s tracks, starting from
  the one you chose; the rest stay out, as past any other limit.
- The device that has the track sends the original file, never the lighter
  copy: over mobile data, that is the whole file.

### New — on the computer

- **The sidebar shows playlist folders and pins**, pinned first; a folder
  opens with a click, and the right-click menu of a playlist can pin it and
  move it to a folder.
- **A full heart opens «Saved in»**, as a dialog: add the track to your
  playlists, or take it out, in one place. An empty heart still likes the
  track with one click.
- **A playlist with its own cover** shows it in its header.

### Fixed — on the phone

- **«Next» in the notification on the last track, with autoplay.** It was
  off, because nothing followed in the queue, although autoplay was about to
  add a track. It is on now whenever autoplay is in effect — not during
  «Listen together», not with the «end of track» timer — and pressing it
  queues the autoplay track first if it is not there yet.
- **The technical line in Now Playing.** With «Show the file’s technical
  details» on, the phone's Now Playing now shows format, sample rate,
  channels and bit rate under the title, as the computer does.

### New — playback works like the streaming apps

- **The queue has two parts.** What you add with «Add to queue» or «Play
  next» — «Queue» — plays first; then «Next from: …», the album, playlist,
  artist or radio you started. The queue panel, now called «Queue», shows
  the headings — Now playing, Queue, Next from, Autoplay — and keeps the
  tracks already played, dimmed. Shuffle mixes only what came from the
  context, and your queue keeps its order; starting something else keeps it
  too. Both parts and the name of the context come back after a restart.
  «Listen together» keeps the single list it had.
- **Smart Shuffle.** The shuffle button has a third step: off, shuffle, Smart
  Shuffle, off. Smart Shuffle adds one suggestion every three tracks, chosen
  from your library like the radio of the playing track, without the
  network, and marks each one «Suggested». Not during «Listen together».
- **Mono audio**, in Settings › Playback: both channels on both sides, from
  the next decoded block. It belongs to this machine.
- **Picking up after a network gap.** When a track of another device stops
  because the network dropped, Rymembra tries again by itself — after 2, 4, 8
  and 16 seconds, then every 30 — for ten minutes, and at once when the
  network changes. A pause, a play or another track stops it. Meanwhile the
  phone's notification says «loading», and Android keeps the app.
- **Picking up after the headphones or the car disconnect**, on the phone. If
  the music paused because they disconnected and an audio output comes back
  within ten minutes, the music resumes by itself; within an hour, a
  notification «Resume on <name>» resumes it with a tap. No new permission:
  Rymembra watches the audio outputs, not Bluetooth, so it works while the
  app is alive. The Play build shows only the notification — Google's `MA-1`
  rule for car apps forbids starting by itself.

### Changed — mobile data, like the streaming apps

- **Listening never asks.** «Ask / Yes / Wi-Fi only» is gone. Tracks of your
  other devices and «Listen together» over the internet play on mobile data
  too — at the level of «Streaming quality on mobile data», which by default
  brings a lossless track in the light version — and a copy on this phone still wins over
  a better one on the network. The question «Use mobile data?» could stop
  the music where nobody could answer it, and the new resume after a network
  gap would never have restarted on mobile data.
- **One switch is left, «Download over mobile data»**, off by default: with it
  off, downloads wait for Wi-Fi. No migration: the old «Yes» reads as on,
  «Ask» and «Wi-Fi only» as off, and only `si` or `no` is written, which
  3.3.0 still reads.

### Changed — notices, on the phone and on the computer

- **One notice at a time.** Notices used to pile up — a stack at the bottom,
  «Undo» bars stuck to the top of the page, a copy for full screen — and on
  the phone they could cover half a list. Now there is one row, above the
  mini player on the phone and at the bottom right on the computer, and the
  newest notice takes the place of the one before. A confirmation lasts 3
  seconds, 5 when it has a button («Undo», «Change»); an error with nothing to
  do about it lasts 6; an error with «Retry» or «Reconnect» stays until it is
  done or dismissed. The pointer or the focus on a notice pauses it. On the
  phone a notice has no ×: swipe it sideways. An open dialog or sheet covers
  the row, which comes back when it closes: before, a notice stayed on top of
  the dialog — visible, but its «Undo» did nothing — and on the phone it hid
  the last rows of the sheet.
- **States stay until they are over**: a damaged database, audio that was
  lost, a cloud account to reconnect, a device whose library stopped
  reading, a «Listen together» invitation. A newer notice covers one for its
  few seconds, then it comes back. Swiped away, it leaves the row — even if
  it goes and comes back — and stays in Activity.
- **Activity.** Long jobs — the scan, the first read of a device, downloads,
  the import queue — and the update no longer sit in the row: they are in
  Activity, with the states you swiped away and the last ten errors, with
  their time. On the phone it is at the top of the side panel, and the
  Rymembra mark that opens it shows a turning ring while a job runs, a red
  dot for something you have not seen, an accent dot for an update. On the
  computer it is a new «Activity» entry at the bottom of the sidebar, above
  «Donate», with the same signs, and it opens a dialog. When a job ends a
  short line says so — «Library of <PC> read» after a long first read,
  «Imports finished» —, and a new version says «Rymembra <version> is available»
  with «View».
- **«Listen together».** A session is a sign in the player: on the phone, a
  button in the mini player that opens «Listen together». The row shows the
  session only when no track is loaded, while joining or leaving, during
  calibration and while it syncs. Who joins and who leaves are short
  confirmations.
- **The question about starting with Windows** (on the phone: staying in the
  background) is a dialog, once, instead of a card at the bottom; Escape
  means «Later».
- **«Put it back»** after a skin was replaced now lasts 5 seconds, like the
  other notices with a button; it used to stay until closed.
- **In full screen on the phone** the row moves under the header, over the
  cover: at the bottom it would cover «Pause».

### Fixed — notices

- **«Retry now» on a device whose library stopped reading did nothing** on
  the computer: the card sat inside a wrapper that let clicks through to the
  page. It is a notice of the row now, and the button works.

### New — a buffer for the tracks that are yours

- **Settings › Playback › Buffer for network tracks.** A track from another of
  your devices or from a cloud folder now keeps music in memory ahead of the
  playhead, in seconds rather than in blocks: ten to begin with, three times
  the longest stall seen on the line, and the whole maximum when the line
  carries less than twice what the track needs. «Automatic» is on by default;
  off, the maximum is always kept. The maximum is 30 seconds, 1, 2 or 5
  minutes — 1 minute by default. The choice is of this device (it describes a
  line, so it does not travel in the profile) and applies from the next track.
- **A cap that is not a setting.** At most 48 MiB per track on a computer and
  16 MiB on a phone, whatever the maximum says. The buffer is emptied when the
  track ends, is skipped or is stopped.
- **A seek inside the buffer asks the network nothing**, and the start of the
  file is kept, so going back to the beginning is immediate too.
- **The next track waits its turn.** The track prepared for a gapless start
  reads only its head until it plays, and is opened once the playing one has
  its buffer, or 30 seconds from its end — the way players that stream music
  preload the next track. The first version of this release also gave up
  waiting after 20 seconds, and on a phone listening through a relay at
  450 kbit/s that was the rule rather than the exception: the playing track
  never filled its buffer in 20 seconds, so the next one was opened in a race
  with it on the same connection, and did not open within its 15 seconds.
  The 20 seconds now apply only to a track whose duration is unknown. A queue
  change or a skip during the wait ends it, and the choice is made again.
- **A next track that does not open is not retried at once.** It was: the
  pushes that arrived during an opening of 15 seconds started another as soon
  as it timed out, and the diary showed «the next track does not open» in
  pairs, 15 seconds apart. The same track now waits 30 seconds, then 60, then
  120; a different next track is opened at once; and the one that did not
  open is still tried once more when the playing one ends, as before.
- **An opening that times out stops downloading.** The timeout stopped
  waiting, not the thread that opened, and that thread went on fetching the
  track to the last byte for nobody — on a thin line, taking the bandwidth from
  the track that was playing. It now closes its stream and leaves the requests
  in flight, as a stopped track does.

### Changed — commands answer while the network is silent

- **Volume, pause, the equalizer and skip no longer wait for a read.** For a
  track that comes from the network the reading of the file moved to a thread
  of its own; the engine’s thread takes what has arrived and, when nothing has,
  goes on executing commands. On the bench below the longest delay of a
  command went from as much as 15 seconds to under 100 milliseconds on every
  network path.
- **A track with no data yet is waiting, not finished.** The scrubber says
  «Waiting for data…» and the music resumes on the exact sample where it
  stopped: none lost, none repeated.
- **When the network falls behind, the music pauses; it does not stutter.**
  With nothing to play the output wrote silence and started again with the
  first block that arrived, and on a line that carries less than the track —
  a FLAC through a relay — that is thousands of gaps of a few milliseconds.
  In the phone's diary of 1 December, for four tracks in the car, the output
  counted a minute and 44 seconds of silence in five and a half minutes,
  while the diary's own «waiting for data» lines added up to 16 seconds:
  they only notice a playhead stopped for half a second. Now, when a track
  that has been playing for two seconds waits for the network and what is
  left will not last the next block, the output fades out as for a pause,
  waits until two seconds of music are ready — or until nothing more is
  being decoded —, and fades back in. The start of a track, a seek and the
  passage to the next track still start with the first packet, as before:
  waiting there cost the bench a quarter of a second per seek on a fast line
  and saved nothing. Files on the disk never wait for the network, and play
  exactly as before.
- **A seek can be replaced by another.** Dragging the cursor twice no longer
  queues two searches: the second takes the place of the first, whose read is
  abandoned. This holds for the tracks of another device and of a session too,
  where the read in flight used to be waited for — up to 20 seconds.
- **A crossfade waits for the entering track** when it comes from the network,
  instead of fading into silence and starting it late.
- **A network track starts at its first sample.** It used to count as started
  when the command was executed, some tens of milliseconds before its first
  packet arrived, and the output played that silence as an underrun.

### Changed — reading ahead, in parallel, while the bytes arrive

- **The first kilobyte is used without waiting for the last.** Every network
  path now hands the bytes over as they arrive: another device (the same
  question as before, read progressively — a 3.3.0 device serves it
  unchanged), OneDrive, Google Drive, Dropbox, WebDAV and the catalogs. The
  first sound on the bench comes in a fifth to two thirds of the time.
- **Two requests at a time towards a device or a cloud service**, of up to
  1 MiB each (less towards a device on a slow line: see «the link to your
  other devices» below), so the line is not empty for a round trip between one
  block and the next; one at a time for a catalog, for «Listen together», and for a
  WebDAV server that ignores `Range`. A device that serves reopens the file a
  quarter as often.
- **Searching does not download.** While the decoder looks for a point it reads
  small probes, and reading ahead restarts when it reads in sequence again: a
  seek in a FLAC no longer fetches a window per step.
- **A read-ahead that fails is retried behind the music**, after 1 second and
  then doubling to 16; the failure reaches the player only when the missing
  byte is the one needed now.
- **One line in the diary per network track**, when it ends: the kind of path,
  direct or relay and the round trip, how long it played — pauses, waits and
  gaps excluded — and how long it was open, requests made, left and failed, time to
  the first byte, how often and how long the music waited, the smallest buffer
  seen, the longest delay of a command. Up to eight more per track say when the
  music waited for data, when it resumed, and when the route changed. The
  device that serves writes when a read took 250 ms or more, at most once every
  30 seconds.

### Fixed — a phone that stays cool

- **The sound analysis runs on a phone only while it charges**, on one
  thread, and stops within five seconds when the cable comes out. The first
  version of this fix looked at the charger once per batch, and a batch lasts
  minutes: in its diary the analysis went on at a full core for one, two and
  once four minutes after the cable came out. «Charging» is now what the
  battery says — plugged in, and charging or full —, not Android's summary of
  it, which came a quarter of an hour late: the battery went from 54 to 67%
  while Android still said it was not charging. The comments
  said the phone had no analysis; it had, on battery, on two threads at normal
  priority. In the test build every loudness measurement timed out — the
  decoding was not optimized —, was marked slow and was rescheduled for the
  next day: six hours of processor every day, and not one measurement written.
  The same applies to the copies of cloud tracks, which are measured while
  they play: on a phone on battery they wait, and the next start offers them
  again. On a computer nothing changes.
- **A phone gives a measurement the time a phone needs.** The deadline was
  25 seconds plus a twentieth of the track, tuned to tell a network share that
  stopped answering from a slow one; a phone has no shares, and its processor
  is slower than the one that number was measured on. There it is now 25
  seconds plus half the track. The diary line of a measurement that is too slow says how fast it
  went, and the line at the end of a pass how fast they all went — numbers
  only.
- **The speaker and the earpiece are one output.** Android answered one and
  then the other, seconds apart, with nothing touched; Rymembra saw two outputs
  and reopened the player at every answer, throwing away the playing track and
  the prepared one — which, from another device, meant downloading both again.
  The stream is not tied to either, and Android moves it by itself. Headphones,
  Bluetooth and the car still reopen it, and their leaving still pauses.
- **The page is sent nothing while it cannot be seen.** The player's clock
  sends the position to the page four times a second, and on a phone each one
  is a script run on Android's main thread: with the screen off, for a whole
  listening session, for a bar nobody looks at. The page now tells the core
  when it is visible; the clock skips it while it is not, and sends it the
  position at once when it comes back. The page's own 20-a-second
  interpolation stops while it is hidden. On a computer nothing changes.
- **The decoding thread wakes 20 times a second, not 250.** While a track
  plays with its buffer full, the thread woke every 4 milliseconds to add the
  few frames the audio callback had taken. It now waits for a command, at most
  50 milliseconds, and adds them in one go; a command wakes it at once, and a
  fade, an equalizer curve, a seek or a crossfade keep the short step. On a
  laptop too.

### Fixed — the link to your other devices

- **At home the link stays on the home network.** iroh, the library that
  links your devices, keeps one direct path per connection and chooses it by
  round trip alone. At home a phone answers on two: its address on the home
  network, and the router's public address, which the router turns back
  inside. On Wi-Fi their round trips overtake each other all the time, and at
  every hole-punching round, once a minute, the link jumped from one to the
  other: eight times in ten minutes in the PC's diary of the test. Once the
  router's path failed the moment it was chosen, and with the phone at home
  the link went through the public relay for five and a half minutes.
  Rymembra now gives iroh its own rule: home addresses first, then public
  ones, then the relay; between two paths of the same kind, iroh's rule as it
  was. iroh offers a path only after the device at the other end has answered
  on it, through the encryption, so a café address that happens to look like
  one at home never becomes a path. The price: two devices inside the same
  company VPN use the VPN even where a public path would be faster. The
  interface that takes the rule is one iroh declares unstable, so iroh is now
  pinned at exactly 1.4.1.
- **On a slow line a request asks for one second of it.** Towards another
  device a request now asks for at most what the line carries in a second,
  and never less than 64 KiB; from about 8 Mbit/s up, where a second of line
  is more than a block of 1 MiB, nothing changes. The connection
  to a device is one, and it also carries the next track, seeks and the
  catalog. In the test build, on a public relay that let the PC send about
  one megabit a second, two requests of 1 MiB were some fifteen seconds of
  queue in front of all of them, and the round trip grew from 80 ms to between 3 and
  10 seconds. The speed is that of the whole line: the bytes of every
  request, over the time the line was carrying them. Not over the pauses
  between refills, which on home Wi-Fi would make a fast line look slow; and
  not request by request, which with two in flight sees half the line.

### New — a cache of your other devices' tracks, on the phone

- **A track heard once plays again without the network.** The phone keeps
  the tracks of your other devices that it plays in a cache of up to 2 GB,
  always leaving 1 GB of storage free, the least recently played going first —
  as the streaming apps do. Up to 3.3.0 every listen asked for every byte
  again, a minute after the last one, and nothing played without the other
  device. A complete copy plays at the quality it was saved in, also when the
  quality chosen for the network of the moment is another, and also when its
  device does not answer: the queue goes on in a tunnel.
- **A file changed on the other device is never stitched to its old copy.**
  For each copy the phone remembers what the other device actually served —
  the version of the file and the quality that arrived — before the bytes
  reach the disk; an answer of another file throws the copy away, and the
  track opens again from the network.
- **Settings › Devices › Clear**, on the phone, shows how much the cache uses
  and empties it. The computer keeps no such cache.

### New — tablets and foldables

- **A tablet or an unfolded foldable turns**; a phone stays upright. Wide
  enough (a tablet on its side), «Now playing» stays open on the right, with
  the queue, in place of the mini player — as on the computer.
- **Sheets, notices and the column keep clear of the camera cutout** on the
  side, and sheets are no wider than 640 pixels, centered.
- **The grids fill the screen**: recents, the Library grid, artists and genres
  get more columns instead of bigger tiles.

### Fixed — the player vanished on a tablet on its side

On Android 16 a large screen ignores the lock to portrait. On its side a tablet
is more than 1100 pixels wide, and the page opened the third column, which the
phone did not have: the mini player stepped aside for a column that was not
there, and the player was gone. The column is there now.

### New — a widget, a Quick Settings tile and shortcuts, on the phone

- **A player widget** for the home screen, as in the streaming apps: the
  cover, the title and the artist, and previous, play/pause and next. A tap
  elsewhere opens Rymembra. It follows what plays, without a timer.
- **A Quick Settings tile**: play and pause, with the title of the track.
- **Shortcuts on the icon**: long-press Rymembra's icon for «Search», the last
  playlist and the last artist you played. A shortcut pinned to the home screen
  whose playlist is gone opens Library.
- **When a tap opens the app instead.** Starting the music from outside the
  app follows the rule of the headphone and car buttons: it needs Rymembra
  running and «Stay active in the background» on; pause and skip need only
  Rymembra running. Otherwise the widget and the tile open Rymembra. If
  Android has closed Rymembra since the widget was last drawn, the first tap
  only redraws it, and the next one opens the app.

### New — a light copy for a slow link

- **A lossless track that comes through a relay, or over mobile data, now
  arrives as Opus at 160 kbit/s.** A public relay carries about one megabit a
  second in all, and a CD FLAC asks for as much: in the car, through a relay,
  the music stopped every few seconds. Behind the NAT of some home
  connections the relay is the only path there is: in the diary of 1 December
  the phone, at home, reached the PC at work through the relay for the whole
  evening, because that provider shares one public address among many
  customers and no direct path can be opened. The device that plays now asks
  the owner for a light copy when the track is lossless or above 400 kbit/s
  and the path to the owner is the relay, or the network is metered. The owner
  makes it — the whole track, decoded and encoded again, about a hundred and
  forty times faster than real time on a laptop —, keeps it in a cache of
  512 MiB on its own disk, and serves it in pieces like the file. A sixth of
  the bytes, the same length to the sample, gapless, and the same volume:
  normalization is applied by the player as for the file.
- **A choice made once per track.** The first answer says whether the copy is
  light, and every read of that track asks for the same thing: a path that
  turns direct halfway does not switch file mid-song. The next track decides
  again. The format line under the controls says «Opus».
- **When the copy is not ready in eight seconds, the file arrives**, as from a
  device that cannot make copies; the copy is finished meanwhile, and the next
  listen finds it. Tracks over 30 minutes, the tracks of a CD image and the
  downloads of «Download here» always use the file.
- **Settings › Devices › Streaming quality, like the streaming apps.** One
  level for Wi-Fi and one for mobile data on the phone, one on the PC:
  «Automatic» (the default, the rule above), «Low» 64 kbit/s, «Normal» 96,
  «High» 160, «Very high» 256 and «Original». A fixed level asks for a copy at
  that bitrate whenever the file is heavier by more than a quarter — an MP3 at
  192 kbit/s is not made into a 160 kbit/s Opus —, on any path; «Original»
  always asks for the file, which may stop where the line cannot carry it. The
  level is chosen when the track opens and holds for the whole track: a new
  level applies from the next one. The earlier 3.3.1 builds had a switch,
  «Original quality on slow links too»; on, it reads as «Original» on both
  networks, off as «Automatic». The owner keeps the copies of every level in
  the same 512 MiB.
- **Between versions.** A device on 3.3.0 asked for a light copy sends the
  file, and a 3.3.1 owner of the first builds sends its 160 kbit/s copy at any
  level: the header says which, and the track plays it. A device on 3.3.0
  never asks. Both work as before.
- **On a slow link, the copy you already have plays.** When a track is both on
  the phone and on the PC, the phone played the better copy — the PC's FLAC —
  even through a relay of about one megabit a second, with an MP3 of the same
  track in its own memory: on 2 December, in the car, the queue held tracks
  the phone also had, and a test build chose the PC's 24-bit FLAC, at 1.8
  Mbit/s, over mobile data through the relay. Now, when the path to the other
  device is the relay or the network is metered, the copy on this device
  plays: it costs no data, does not stop and does not keep the radio awake. On
  a direct path over Wi-Fi the best copy still plays. With the level
  «Original» for that network, the better copy keeps winning there too.

### Fixed — what the diary of a car trip could not say

- **Whether the light copy was asked for, and why not.** The listening device
  now writes, when a track opens, whether it asks for the light copy and its
  reasons — the level, heavy, relay, metered — and then
  whether the copy or the file arrived, whichever of the two read paths got the
  first answer: the line was written by one path only, and on 2 December it
  never appeared. The device that serves writes, once per opening, whether it
  sends the copy or the file and why: not a file, a duration it cannot copy,
  no cache folder, a copy that failed, could not start or was not ready in
  eight seconds, a copy that could not be read. These used to be silent.
- **Which copy played.** When a track has a copy here and a better one on
  another device, one line says which one plays and, for the copy here,
  whether because of the relay or of a metered network.
- **The relay, and how far the others are.** At start, at the first two
  reports after a network change — the first may have begun on the old
  network — and whenever the home relay changes, the diary notes
  the home relay and the round trip to every relay, nearest first — n0's short
  names (`euc1-1`), «proprio» for a custom relay, never an address. On
  2 December the phone settled on a relay in the United States at every
  network change, and nothing said why. This reads iroh's network report
  through its `unstable-net-report` feature: no new dependency, but an
  interface iroh may change in any release, to be checked at the next update.
- **Time played after an output change.** Changing output replaces the
  engine, which counts from zero: a track that had played 74 seconds was
  summed up as `suonato_s=0` and no silence. The count now carries over.
- **A copy here no longer inherits the network copy's numbers.** When a
  track's network copy opened and the track then reopened from the copy on
  this device, the summary line gave the local file the requests and the
  bytes of a stream that was not playing.

### Fixed — metadata enrichment

- **The diary says what MusicBrainz answered, and one album it refuses no
  longer holds up the rest.** When no source answered, a pass wrote «no
  network, or services down» whatever the reason, and threw the real one
  away; it now writes the error code and, for an HTTP error, the status —
  `net.http 403`, `net.hostUnknown`, `net.timeout` —, and when the service
  said how long to wait, the seconds — `net.unavailable riprova_fra_s=120` —
  and still no title, artist or address. And albums are tried newest first: one whose query the
  service rejected (a 400, a 414) stopped the pass and left no trace, so it
  came first again every half hour and nothing behind it was enriched. A
  rejected query now sets its tracks aside for a week, like an uncertain
  match, and the pass moves on, with one diary line saying how many; no
  network, a 403, a 429 or a 5xx still stop the pass and record nothing.
- **A «wait a second» from MusicBrainz is waited for.** On the test PC every
  pass had failed since 28 November, and the new line said how: `net.unavailable
  riprova_fra_s=1`, MusicBrainz answering 503 and asking for one second. Its
  limit is per address — this app asks at most once every 1.1 seconds — and
  an address shared with others, an office or a carrier's NAT, may have spent
  it already. The pass stopped at that answer and came back half an hour
  later, every time. Now a 429 or a 503 that says how long to wait is waited
  for and asked again, up to three times, at the service's own pace; it
  counts as one failure only if the last answer is the same. A failure that says nothing —
  no network, a bare 503 — still stops the pass at once, and a wait longer
  than 30 seconds is not waited for here.

### Fixed — a jump in an MP3 file

- **A jump in some MP3 files said the file was damaged.** Some MP3 files hold,
  between their frames, bytes that look like the start of a frame and are not
  one. Playing straight through, the decoder steps over them; a jump that
  landed on one gave up and called the file damaged. The phone that follows a
  «Listen together» session jumps to keep up with the host, so it met it most:
  the track stopped, and was tried again every few seconds. Now a jump that
  lands on a false start looks further on, as playing does. Other formats are
  not touched.

### New — the volume of your PC's tracks, on the phone

- **A track of another device plays at the right volume.** With «Normalize
  volume» on, a track from another of your devices played with no
  normalization at all: the catalog carried neither its ReplayGain tags nor a
  measurement, and the phone does not measure tracks it would have to download.
  The owner — usually a computer on mains power, which has measured its tracks
  already — now sends both with the catalog, and the device that plays writes
  them where the player reads them: tags first, as for a file of its own, the
  measurement otherwise, and album mode from the tracks of the same album. The
  way streaming services do it: the volume is worked out by whoever serves the
  music, and arrives with it.
- **A new measurement on the owner reaches the others** at their next round,
  five minutes at most: the summary of the catalog is recalculated when a
  measurement changes, and only the groups of 500 tracks that contain it are
  read again.
- **A phone updated after its PC gets the volume too.** A phone still on 3.3.0
  read the PC's new catalog without understanding the field and kept its
  fingerprints; updated, it would have seen no change. The fingerprints are now
  kept with a format mark, and one kept without it makes its group be read
  once more — the rows without a volume are not rewritten.
- **The first round after updating reads every catalog once.** Between the
  new fingerprints of a measured library and the format mark, a device on
  3.3.1 reads the whole catalog of each linked device again, once: a few
  megabytes for a large library, and on mobile data too, where catalogs always
  pass. After that, only the groups that change, as before.

### Changed — debug builds measure what ships

- **Dependencies are optimized in debug builds**, and so is the audio engine,
  with its assertions and overflow checks still on; the rest of Rymembra's
  own code is not. Only the encryption of «Listen together» was, and the test
  build of this release on a phone showed why it was not enough: the decoder,
  the loudness meter, the tag reader, QUIC and SQLite ran unoptimized, and a
  phone that measures, scans and mirrors looked several times slower than the
  release it was testing. The engine followed a day later: the generic code
  of its dependencies — sample conversion, resampling, the ring — is compiled
  inside the engine, at the engine's level, and a debug phone spent a third
  of a core decoding one track. A FLAC decoded at 20 times real time on the
  PC in a debug build, and now at over 300. The first clean build of the
  dependencies takes longer.
- **A debug build writes a health line a minute** (`[salute]`): the processor
  used by the process and by its five hungriest threads in the last minute
  (threads by name on Android, the process alone on Windows), memory, and on a
  phone the battery, its temperature, Android's thermal status, the screen,
  Doze, battery saver and the kind of network; then whether music is playing,
  whether the analysis is waiting for the charger, and for each linked device
  that answers whether the link is direct or relayed and its round trip. It
  starts with the core, so a phone started by its service writes it with the
  screen off too.
- **A debug build writes what iroh says about the link** (`[iroh]`): the
  events iroh itself publishes — connections opened and closed, paths opened,
  selected, demoted and abandoned with their reason, hole-punching attempts
  with the candidates of both sides, the home relay, network changes, this
  node's direct addresses — and the warnings of iroh, its relay and QUIC.
  Home-network addresses are written as they are; public addresses and device
  keys become a label that holds for the session (`#3f2a`). The ones that
  repeat without saying anything new — the address the relays see changing
  from one to the next (mobile data), the incoming «connections» from port
  7842, where the relays tell a node its public address, refused with
  «authentication failed», a failed pkarr publication, a closed UDP socket —
  are written the first time after start or after a network change, then at
  most once an hour, with a count of the ones left out: in the first days of
  December they were half the lines of the phone's diary. Every other warning
  is still written each time.
- **Release builds have neither**: the module that writes them is not
  compiled.

### Changed — «Listen together» over the internet

- **One connection, many streams.** Between two devices on 3.3.1 the read
  streams of a session share one QUIC connection instead of opening one each:
  a new stream costs a round trip, not a connection, and closing one — a seek
  does it — leaves the others alone. The connection closes by itself 30 seconds
  after the last stream.
- **A seek reaches the transport.** The player’s cancel now stops the read in
  flight towards the host, and the read connection given up is replaced in the
  background instead of at the next read.
- **«In sync» arrives over the internet too.** It needed the clock estimate to
  be accurate within 5 ms, and the estimate can never be more accurate than half
  the shortest round trip: through a relay that is 30 ms or more, for the whole
  session. So the sign said «syncing…» even while the music followed the host.
  Over the internet a member is now «in sync» when its error stays within 20 ms
  (`SOGLIA_AGGANCIO_INTERNET_NS`, the regulator's step threshold: below it the
  only correction is drift, which cannot be heard) for 2 s, and the estimate's
  noise (`Stima::rumore_ns`, 2σ) is within the same 20 ms. At home nothing
  changes. The member's diary says, once per session and with numbers only,
  when the clock estimate arrived (with exchanges and discards), when the
  host's music was first heard, and when it was in sync.
- **Over the internet a member plays the light copy, and hooks up in seconds.**
  Through a relay (about 1 Mbit/s) every read is a whole 256 KiB block of
  seconds: an MP3 with its cover inside took 8.7 s to open, an exact seek in an
  MP3 reads everything before the target (17 s for a jump to mid-track), and a
  CD FLAC does not even keep up with playback. A member that reaches the host
  over the internet now asks for the same light copy the remote library uses
  (Ogg Opus, 160 kbit/s, the `versioni-leggere` cache, `Leggi::leggera`): on
  the relay bench it opens in 2 s and jumps to mid-track in 3. The copy has
  the original's samples at the same place, after a seek too — a new test
  checks it sample by sample — so the host plays its file and the member the
  copy, together. The host makes the copies of the voice that plays and of the
  next one as soon as someone is in the session over the internet, without
  waiting to be asked. The first answer fixes each opening to the copy or to
  the file, and the two are never stitched together: a copy that is not ready
  in 8 s, a track of a CD image or a cloud track, and a host of before, send
  the file as always. The flag is not written when false, so older PCs see the
  same messages as before. One line in each diary per opening: copy or file,
  and why.
- **A late opening no longer jumps ahead into another late opening.** When a
  voice took longer to open than the scheduled start, the member jumped ahead
  by the session's lead (400 ms over the internet) — but a jump through the
  internet costs about as much as the opening, so the member was late again,
  the regulator reopened the voice, and round it went. The jump is now planned
  as far ahead as the opening just measured plus the session's lead, doubled
  for each jump in a row (within 30 s), up to 8 s. And the regulator now waits
  for that new instant: it was still waiting for the old one plus 2 s, then saw
  the member paused and seconds ahead of the host, and asked for another
  reopen — on the phone through the relay, six in 25 s. The engine tells it the
  instant it moved the start to (`Regolatore::avvio_spostato`).
- **A reopen is scheduled as far ahead as opening the voice takes.** Over the
  relay a voice opens in one and a half to three seconds, and the reopen was
  scheduled 400 ms ahead: it arrived late every time, and the member had to
  jump ahead in the file it had just opened — another read over the network.
  The engine now tells the regulator how long each opening took, and the next
  reopen is scheduled that far ahead plus a quarter and 100 ms (2 s over the
  internet before the first measure, never beyond 6 s). A host's jump no
  longer inherits the doubled lead of jumps that had already landed.
- **The clock estimate arrives in two seconds and a half, not ten.** It needs
  five points, one per bucket of 2 s: ten seconds whatever the network, the
  largest part of a join through the relay. For the first 5 s the buckets are
  of 500 ms; each still keeps the best of its two exchanges.
- **A member can play the host's own tracks.** The phone following the PC sees
  the PC's music in its unified library (`lontano://…` rows). Picking one of
  those tracks — a folder of the PC, say — was refused with «this track is no
  longer in the library»: the member looked for the file on its own disk, found
  nothing, and dropped the row. The member now sends such a row to the host as
  a track of **the host's** library, by its id there (a new source in
  `Aggiungi`, `diChiOspita`), in its place among the member's own tracks, and
  the host opens it from its library and offers it like its own voices. The
  host accepts it only from a device linked with the QR code and not revoked
  (the key the Noise handshake proved), and only for a track the link already
  shares with it — a file of a watched folder; any other id does not enter. A
  row with a copy on the member enters with that copy, as for the host. A row
  of a third device still stays out, now with the right sentence
  (`insieme.braniAltrui`), and a host of before answers
  `insieme.gestoNonDisponibile`. The other way round — the host picking a track
  that is only on a member's device — is still refused with
  `insieme.braniAltrui`.

### Measured — a bench with no network

The numbers come from a bench that runs with the tests and needs no network:
the real reader, the real decoder and the real engine — whose audio callback is
called in real time by a thread, with no sound card — over a simulated line.
Three lines: **A**, 120 ms ± 40 and 8 Mbit/s; **B**, 300 ms ± 150 and
2.5 Mbit/s with a 4-second stall every minute; **C**, 40 ms and 10 Mbit/s.
Five minutes of an MP3 at 320 kbit/s and of a FLAC at 1.2 Mbit/s, with a
volume command every half second, a seek 5 seconds ahead and one 90 seconds
ahead. Before → after, in milliseconds:

| Path | Line | File | First sound | Silence in 5 min | Longest command delay | Seek +5 s | Seek +90 s |
|---|---|---|---|---|---|---|---|
| Another device | A | MP3 | 424 → 170 | 0 → 0 | 403 → 39 | 55 → 48 | 421 → 28 |
| Another device | A | FLAC | 412 → 174 | 0 → 0 | 4696 → 36 | 3949 → 190 | 4707 → 1007 |
| Another device | B | MP3 | 1022 → 201 | 0 → 0 | 1801 → 30 | 59 → 48 | 1803 → 352 |
| Another device | B | FLAC | 1025 → 212 | 13020 → 0 | 9112 → 38 | 8735 → 343 | 9122 → 3522 |
| «Listen together» | A | MP3 | 423 → 280 | 0 → 0 | 57 → 60 | 44 → 79 | 49 → 1853 |
| «Listen together» | A | FLAC | 423 → 278 | 0 → 0 | 4348 → 48 | 3971 → 297 | 4356 → 1152 |
| «Listen together» | B | MP3 | 1024 → 616 | 0 → 0 | 2766 → 77 | 53 → 123 | 2778 → 5765 |
| «Listen together» | B | FLAC | 1024 → 620 | 12996 → 156 | 9124 → 48 | 8758 → 426 | 9132 → 3778 |
| Catalog | A | MP3 | 424 → 175 | 0 → 0 | 399 → 43 | 65 → 60 | 411 → 46 |
| Catalog | A | FLAC | 412 → 173 | 0 → 0 | 4269 → 46 | 3797 → 1438 | 4281 → 1421 |
| Catalog | B | MP3 | 1022 → 207 | 0 → 0 | 1128 → 43 | 64 → 65 | 1148 → 58 |
| Catalog | B | FLAC | 1024 → 218 | 2726 → 0 | 15001 → 52 | 15013 → 3519 | 11297 → 3527 |
| File on disk | — | MP3 | 21 → 31 | 0 → 0 | 35 → 39 | 54 → 56 | 55 → 55 |
| File on disk | — | FLAC | 30 → 30 | 0 → 0 | 46 → 34 | 54 → 48 | 65 → 55 |

The FLAC of the table is the worst case for a seek: written by ffmpeg with its
defaults, it has tiny blocks and no seek table, so the decoder bisects the
whole file. A FLAC as a CD ripper writes it — 4096-sample blocks and a seek
table — was added to the bench afterwards and has no «before»: a seek 5 seconds
ahead takes 40 to 120 ms on every path, one 90 seconds ahead 0.7 s on line A
and 1.7 to 2.1 s on line B. A cloud folder was not on the bench before either:
first sound in 160 to 230 ms on lines A and B, no silence, commands within
50 ms. The catalogs of the table are read with one request at a time and never
hold more than two windows.

The rows of another device were measured again after its requests started
asking for a second of line (see «the link to your other devices»). On line C
nothing changed; on line A there were a few more requests in five minutes; on
line B about three and a half times as many, and smaller. Silence stayed at
zero and the commands got faster. One number got worse: a seek 90 seconds
ahead in the worst FLAC on line B, from 2.6 s to 3.5 s. In the CD FLAC on the
same line it went from 2.0 s to 1.8 s.

A fourth line came with the pause that replaces the stutter (see «commands
answer while the network is silent»): **R**, a public relay, 110 ms ± 30 and
0.9 Mbit/s — less than the CD FLAC needs, the line of the phone's diary. Five
minutes of that FLAC through it have about 51 seconds of silence whatever the
player does, because the line does not carry the rest. Before, they came as a
stutter: in 656 of the windows of 50 ms the bench looks at, there was music
and silence together. Now they come as about eighteen clean pauses, and those
windows are 37 — the edges of the pauses. The MP3 on the same line plays with
no silence. On lines A, B and C nothing moved beyond the noise of line B.

### Known limits

See README, «Known limits and planned work». The ones that belong to this
release:

- **A FLAC is positioned by bisection.** Even with a seek table the decoder
  takes a few steps to land, each a round trip: on the bench a seek 90 seconds
  ahead, outside the buffer, takes about 0.7 s on line A and 2 s on line B. An
  MP3 lands in one step.
- **A long seek in a «Listen together» voice over the internet can be slower
  than in 3.3.0.** A voice is positioned exactly, to stay in sync, and in an
  MP3 that means reading every byte up to the point. 3.3.0 happened to hold up
  to 4 MiB of it in memory; the buffer now holds at most the seconds you chose,
  one minute by default, so a seek 90 seconds ahead reads the rest from the
  line — about 2 s on line A, 6 s on line B. A larger maximum covers it.
- **A «Listen together» voice can still break up in its first second on a thin
  line.** A block from the host arrives whole, not while it travels: on line B
  the second block of a FLAC arrives 0.2 to 0.5 s after the first has been
  played. After the first two seconds the bench has no silence on any line.
- **A WebDAV server that ignores `Range`** is still read one request at a time
  and from the start of the file at every seek.
- **On a phone the analysis waits for the charger.** The fingerprints and the
  loudness of the phone's own files are measured only while it charges, so a
  library added to a phone fills in over a few nights rather than one
  afternoon; and Android may freeze an app that plays nothing and has no
  background mode, which slows it further. The volume of the tracks of your
  other devices does not wait: it arrives with their catalog.
- **What a public relay allows** is not something the bench can see, and the
  public relays of n0 throttle: in two tests the PC could send about one
  megabit a second through one, all requests together. That is enough for an
  MP3, and for the light copy of a FLAC. The FLAC itself — with the level
  «Original», from a device on 3.3.0, a track over 30
  minutes, a track of a CD image, or a first listen whose copy was not ready
  in eight seconds — needs about as much: it does not keep up and pauses now
  and then, and one with a large cover embedded may not open within its 15
  seconds, because the cover arrives before the first sound. On the same
  network, or on a direct path, this does not apply. Some home connections
  never get a direct path: where the provider shares one address among many
  customers (CGNAT), a phone at home reaches a PC elsewhere only through a
  relay. If two devices that can only reach each other through a relay still
  stutter, the diary line of the track says `strada=relay` and how many
  kilobits a second each request got (`kbit_s`; with two in flight the line
  carries up to twice as much): a relay of your own is in Settings › Devices ›
  Relay.

## [3.3.0] — 2026-11-26

**Rymembra on Android, your devices as one library, a background that stays
on, and updates that show where they are.** The same application now runs on a
phone, from the same code: the core crates build for `aarch64-linux-android`
and `x86_64-linux-android` unchanged, and the window becomes an Android
activity. Your PCs and your phone find each other over the internet — there is
no Rymembra server — and the music of each one is in the library of the others.
On the computer, Rymembra can start with Windows and stay in the tray with no
window at all, and an update shows every step it takes. Two reviews of the
code, in November 2026, fixed what they found; one flaw they found already
affected 3.2.0: a crafted lyrics text could take gigabytes of memory (see
Security).

**If you come from 3.2.0**, three things to know before you update, each
with its details below:

- The first start migrates the library from schema 38 to 43 in one opening,
  after making a full copy of it, `rymembra.db.schema-038.bak`. A library that
  has been migrated does not open in 3.2.0, which shows a black window with no
  message: use “Go back to the copy from before the update” first (see
  Database).
- A PC that stays on 3.2.0 cannot link to your other devices, and inside a sync
  group it keeps removing playlist entries of the tracks it does not have, which
  reaches the devices that updated (see Known limits). Update every PC.
- iTunes and Deezer are off after the update (see Changed): switch them back on
  if you want them.

### The number

**3.3.0 is a minor**, by the rules at the top of this file, and not because of
its size. After this release something *outside* this copy of Rymembra has to
keep up: the other PCs that sync with it have to be on 3.3.0 too — and until
they are, nothing breaks that was not already breaking in 3.2.0. The skin format is still
2 and the «Listen together» protocol still 1; the device link
(`rymembra/lontano/1`, `rymembra/associa/1` and `rymembra/insieme/1`) is new in
this release, so there is no earlier version of it that could stop understanding
a newer one. What stops an older copy opening the library — migrations 039 to
043 — is named under Database, with what going back costs, as the rule of 2.3.1
asks of every release that migrates.

### New — Rymembra on Android

- **An interface of its own.** On a phone the shell is a column — a top bar,
  the page, a mini player, four tabs — and the shapes, sizes and motion are
  the phone's; the colors and fonts are still the active skin's, and the
  accent still comes from the cover. Skins can be chosen, installed and
  removed; their layout tree is for windows of 880 pixels and up, and on a
  phone it is replaced by `scafaleTelefono.ts`.
  - **Four tabs: Home, Library, Search, More.** Library is one page with
    pills — Playlists, Albums, Artists, Tracks, Folders, Favorites — and
    remembers the last one. Search has two segments, «In library» and
    «Explore», and keeps what was typed. More is a page, not a drawer:
    Listen together, Imports, Paste a link, Folders, Settings, Donate.
    Tapping the current tab again goes back to its first page, or to the top.
  - **Back** closes what is open one level at a time — a sheet, a panel,
    the selection, a playlist, a Settings section — then climbs the tabs to
    Home, and from Home sends the app to the background.
  - **Sheets from the bottom.** Every menu is a sheet with what it acts on
    at the top (cover, title, artist) and a row per action, with an icon;
    a disabled action says why on a second line. It closes by dragging it
    down, tapping outside, Back, or choosing. The confirmation dialogs open
    from the bottom too, with full-width buttons and «Cancel» always last.
  - **The mini player** is a card above the tabs: cover, title, play/pause
    and next, and a thin progress line. Tap it or swipe it up for «Now
    playing»; swipe it sideways for the next or previous track.
  - **«Now playing»** is a full-screen sheet over everything, tabs included,
    tinted by the cover. The cover swipes sideways to change track; the
    sheet closes by dragging it down or with Back. Queue and lyrics open in
    place of the cover, one at a time, and the ⋮ at the top is the track's
    menu. Its own component (`InRiproduzioneTelefono.tsx`): the computer's
    screen is unchanged.
  - **Rows and selection.** A track row is cover, title and ⋮. A tap plays;
    a long press starts a multiple selection, with a vibration, and from then
    on taps choose. The selection's commands — play, next, queue, playlist,
    and ⋮ for the rest — sit at the bottom in place of the mini player, with
    the count, «Select all» and ×, so the page above does not move under
    the finger. Album, artist and Home cards have a ⋮ too, and a long press
    opens their menu. The like and «Remove from this playlist», which on the
    computer are columns of the row, are entries of the menu.
  - **Album, artist and playlist pages** open with a large cover (a mosaic
    for artists and playlists), the name and two wide buttons, Play and
    Shuffle — shuffle plays a shuffled copy, without turning on the player's
    shuffle. The name moves into the top bar as it scrolls away, driven by a
    scroll timeline, not a scroll listener.
  - **Settings** have two levels: the grouped list of sections, then one
    section, with its name in the top bar.
  - **The Home** shelves are carousels that scroll sideways.
  - **The keyboard**: with it open the tabs and the mini player step aside
    and the page reaches the keyboard (`data-tastiera`, from the window
    insets).
- **No spectrum and no Skin Studio on Android.** The 3D spectrum is a WebGL
  scene half a screen tall, and on a phone it would cover the cover and drain
  a battery for something glanced at: its button, its settings card and the
  core's spectrum thread are gone from the Android build (the commands stay
  registered, and return at once). The Skin Studio, with its 640 KB editor,
  is not in the APK: on a phone it was a window of a window, and a skin is
  drawn for the computer's layout anyway. «AI models», used only by the
  Studio's chat, go with it.
- **Music with the screen off.** A Media3 `MediaSessionService` keeps the app
  in the foreground while it plays, with the player's notification, the lock
  screen controls and the headset buttons. The music is still played by
  `rymembra-play` through AAudio; the service only reflects it, and turns its
  buttons into the same gestures as the keyboard keys and the tray menu
  (`media::premi`). A call or another app pauses and resumes it; unplugging
  the headphones pauses it. Swiping Rymembra away from the recent apps closes
  the screen, not the player: the music goes on, and opening the app again —
  from its icon or the notification — gives the new activity a new window on
  the same state (`telefono::riapri_la_finestra`).
- **Permissions at first start.** Before looking for music the first run asks
  for access: «Music and audio» with Android's dialog, then «All files
  access» in Android's settings, which reading the lyrics, the `.cue` files
  and the covers next to the tracks, writing an `.lrc` beside a track when
  you ask for it, and deleting a track need. Rymembra goes on
  with the first alone if that is all you grant, and does not ask for
  «Photos and videos». Then it proposes the phone's `Music` folder and the
  one on each SD card. Access not granted then can be granted later, from
  the empty library or *Settings › Folders and scanning*; the permission for
  notifications is asked only when a download or connecting a service first
  needs it.
- **Secrets in the Android Keystore.** `DiSistema` on Android uses an AES-GCM
  key that never leaves the Keystore. It never falls back to `keyring`, which
  on Android has no keychain and would have kept tokens in memory, silently.
- **Files and folders through Android's pickers**, which give `content://`
  addresses: a chosen folder becomes its real path, a document to open is
  copied into the app's cache, a document to save is written there by the
  core and copied where you chose (`dialoghi.ts`, `telefono.rs`).
- **«Listen together» on Wi-Fi** holds Android's multicast lock while the
  function is on: without it many phones drop the discovery packets.
- **Android Auto.** The player service is a Media3 `MediaLibraryService`, so
  the car browses the library itself: four tabs with icons — Recent,
  Playlists, Albums, Artists — then grids of albums and artists with their
  covers, split by initial letter past 150 entries, and a «Play all» first
  in every album, artist, playlist and in Favorites. A track chosen inside
  an album plays the album from that track. The car shows the queue and jumps
  in it, and has like, shuffle and repeat next to the transport buttons; a
  search typed or spoken in the car («play Ghiaccio by Aurora Boreale») finds
  artists, albums and tracks, and says so when it finds nothing. Kotlin builds
  the root and the tabs (`Biblioteca.kt`); everything below comes from the core
  (`src-tauri/src/auto.rs`) through a request queue on the bridge, so the car
  sees the same library, the same names and the same order as the app. The
  covers go to the car through a read-only content provider (`Copertine.kt`):
  Android Auto cannot read a file in the app's private storage.
- **Deleting goes to Android's trash**, `MediaStore.createTrashRequest`, after
  Android's own confirmation: the Files app restores the file for 30 days. A
  «no» to that confirmation is not an error, and the tracks stay. A file
  Android's media index does not know, or a phone with Android 10 or older,
  has no trash, and the deletion is permanent after the confirmation that
  says so — the same rule as a network share on Windows.
- **Updates on the phone.** *Settings → Updates* checks the project's latest
  GitHub release, every six hours while the app is alive, and announces it
  only if it carries an APK for the phone's architecture, with the same notes
  the computer shows (from the release’s `latest.json`). “Update” downloads the
  APK into the cache, with its progress, and verifies it first — with the
  updater’s minisign key, for the version announced, then it opens it and
  refuses it unless it is this same app signed with the same certificate — and
  Android's installer opens only when you tap “Install”, which asks for
  confirmation and, the first time, for permission to install apps. The
  signature is checked again right before the handoff, so a file that changed
  in the cache while it waited is deleted and never reaches the installer.
  If the download finishes while Rymembra is out of view, a low-importance
  “Update ready to install” notification brings you to the card — only if
  notifications are already allowed: Rymembra does not ask for the permission
  for it. Switching “Check for updates” off stops a download in progress, and a
  package that finishes after that is not kept waiting. The update is taken
  only from a GitHub release asset (see Security). A test build, signed with
  another key, does not download an update Android would refuse: its banner
  says how to move to the public version without losing the library. The pure
  part — which release, which APK — is in `rilasci.rs`, with its tests.
- **The APK is on every release**, `Rymembra_X.Y.Z_android-arm64.apk`, signed
  with the release key (its SHA-256 fingerprint is on the release page), built
  for 16 KB memory pages and with its minisign signature (`.apk.sig`) beside
  it; the website offers it with its size and checksum. It carries the
  license and the third-party notices. The release page starts with how to
  move over from a test build.
- **«Share the log»** replaces «Open the log folder», which a phone has no
  window for: it shares a copy of the log through Android's share sheet.
- **Texts for a phone.** 87 sentences that spoke of «this PC», Windows, the
  mouse or the keyboard have a phone version, in English and Italian:
  `t()` picks `<key>.telefono` when it exists and the app runs on a phone.
  What a phone cannot do is not offered: network folders, «Show in folder»,
  «drop it on the window», the reorder hint for the keyboard.
- **Touch targets**: switches, hearts, tabs, small buttons, the rating stars
  and the A–Z index of the artists grow to a finger's size; the artists grid
  has two columns; Explore no longer opens the keyboard by itself.
- **The cover of a track that plays from another device** shows in Android
  Auto, in the notification, on the lock screen and on the Windows media card
  even when the app window never showed it. Rymembra asks the other device for
  the cover once, in the background, and the card refreshes when it arrives; a
  cover that does not arrive is not asked for again for a minute. The car’s
  queue shows the covers already stored, plus the next track’s.
- **The same for a “Listen together” session’s voices**: their covers reach the
  notification, the lock screen and the media card too.
- **The resume card after a restart** keeps the cover of a track from another
  device.
- **The play key of a headset or a car, and the system’s resume card, can
  restart the music after you swiped Rymembra away** — with the background
  service on. The receiver is switched off otherwise.
- Android Auto lists only what can be played right now: tracks of devices that
  are off are hidden, and a track stays if another device that answers has a
  copy.
- **Two builds of the Android app.** The one on GitHub keeps the updater. The
  Google Play build has no updater and no permission to install apps: Google
  Play updates it, it never contacts GitHub, and “Start with the car” is not
  offered there. (A build is chosen with `-Pdistribuzione=play`; the release
  workflow builds only the GitHub one.)
- **What a phone does differently.**
  - The app stays in portrait, and the guided tour of the computer is not
    offered. Notices appear in the stack at the bottom of the screen, as on the
    computer.
  - The audio output follows Android: the list has one row, named after where
    Android plays right now (speaker, wired or Bluetooth headphones), and the
    sound moves when you connect or disconnect one; *Settings › Playback* says
    so instead of offering a choice that chooses nothing. When the output you
    were using disappears — headphones unplugged, a cable pulled, a car that
    disconnects — playback pauses instead of moving to the speaker.
  - A “resume” from Android Auto, the notification or a media key that arrives
    while the audio engine is still opening, right after Rymembra starts, waits
    for it — up to ten seconds — instead of failing, and a pause pressed in the
    meantime cancels it.
  - The page never freezes while a scan or another long job holds the library
    or the player: every command that can wait runs off the thread the page
    waits on, and volume, equalizer, stars and settings still apply in the
    order you made them.
  - “Listen together” needs, from Android 17, the “Nearby devices” permission,
    because without it Android keeps the home network away from the app.
    Rymembra asks for it when you turn the function on, host, pair or join, and
    says so when it is denied. The same permission is asked before connecting a
    WebDAV server or a language model on a private address.
  - A track deleted on the phone does not come back: Android's trash renames
    the file to `.trashed-…` beside the original, and the folder watcher no
    longer takes files named `.trashed-…` or `.pending-…` for music.
  - Links open in the phone's browser through an `Intent` (`https` and `http`
    only): the project's pages, donations, “Report a problem”, a track's page
    on its catalog, and the consent pages of Google Drive, OneDrive, Dropbox
    and Last.fm. While the consent page is open, a short foreground service
    (“Waiting for your consent”, at most three minutes) keeps Android from
    freezing Rymembra behind the browser, so the answer finds it.
  - The phone gives the other devices its own name — Android's “Device name”,
    or the model — and the icons of the status bar follow the theme the page
    shows, light or dark.

### New — your devices over the internet, and one library

The device link has protocol numbers of its own (`rymembra/lontano/1`,
`rymembra/associa/1`, `rymembra/insieme/1`), and every question beyond the first
ones sits behind a capability that the other device declares in its presence
(`catalogo`, `testi`): a device is never asked something it did not say it can
answer.

- **Your PC's music on the phone, away from home — and the other way round.**
  *Settings › Devices* has «Reachable from the internet» (off by default) and
  «Link a device»: the PC shows a QR code, the phone scans it from Rymembra
  (More › Link a device) or with its own camera, the PC asks «“Anna’s phone”
  wants to link» — Refuse first, with the focus — and from then on the two find
  each other on their own, at home or not. Two PCs link with «Copy link» and
  «Paste link». There is no Rymembra server: a new crate, `rymembra-lontano`,
  runs an **iroh** endpoint (QUIC between ed25519 keys, encrypted end to end)
  behind a blocking façade, with its own two-thread runtime — the one corner of
  Rymembra that is asynchronous, and the `Cargo.toml` says why.
  - **Linking, step by step.** The QR disappears from the PC as soon as it
    stops being valid — used, refused or past its ten minutes — and «New QR
    code» makes another. While the phone waits for
    the PC's answer, «Stop waiting» cancels it, and the question on the PC
    disappears with it. The PC says «“Anna’s phone” is linked» too, not
    only the phone.
  - **Finding each other** goes through n0's DNS (pkarr), the BitTorrent
    mainline DHT and, at home, mDNS; the addresses last seen are kept as a
    first hint. iroh tries the direct path first (hole punching, UPnP/NAT-PMP/
    PCP) and falls back to a relay — n0's public ones, or your own
    (`iroh-relay`), in *Settings › Devices › Relay*. A device reached through
    the relay says «via relay» under its name, and the diary notes when the
    path changes (direct or relay, with the round trip — never an address).
  - **A device that drops for a moment stays.** A connection that falls and
    comes back — Wi-Fi to 5G, two devices calling each other at once — keeps
    the device in view for eight seconds instead of emptying its rows. One that
    does not answer is tried again as soon as the Devices page is opened
    (“Try again now”): a PC switched on after a night off is found at once, not
    after the node's longest pause. Many requests at once to a device without a
    connection open one, not one each.
  - **Listens count on the owner.** A remote track played here is recorded in
    a queue and sent when the owner answers; the owner records it as its own
    play and scrobbles it. Nothing is counted on the device that played.
  - **Mobile data.** *Settings › Devices* has “Other devices’ music on mobile
    data”: Ask (the default), Yes or Wi-Fi only. On a metered network, with Yes
    the best copy plays on any network; with Wi-Fi only a copy on another device
    is not used (this device’s copy plays, or the track says so); with Ask the
    question comes once, only when the best copy is on another device, and it
    is asked from every Play, Next, Previous, queue and radio gesture that you
    make in the app and that opens such a track. Where nobody can answer — media
    keys, the notification, Android Auto, the end of a track, autoplay, and the
    radio and smart playlists the app builds — Ask counts as No: a track that
    exists only on another device is skipped (up to three in a row) instead of
    stopping the music, a copy on this device plays at once, and the tracks that
    exist only elsewhere stay out of what autoplay, the radio, smart playlists
    and Android Auto pick. Downloading, and “Listen together” sessions over the
    internet, ask the same way, and lists and presence always pass.
  - **The phone is reachable while Rymembra is on screen or playing, and for
    two minutes after** — or all the time with “Stay active in the background”
    on, which keeps the connection to your other devices awake and keeps the
    music service alive when you swipe Rymembra away, but does not by itself
    turn on “Reachable from the internet”. The QR scanner is an activity of
    its own (CameraX and ZXing core, no Play Services), and a
    `rymembra://collega/…` link opened from the system camera or a message
    opens Rymembra on the “Link this device?” question. A change of network —
    Wi-Fi to 5G — is passed on at once, so the connection finds a new path
    instead of waiting for the old one to time out.
  - **Forget** removes a device here and tells it; it then shows as unlinked
    there.

- **The music of the devices you linked is in your library.** Tracks on your
  other PCs and your phone show up in Albums, Artists, Tracks, Favorites,
  Search and playlists as ordinary rows, each with the icon of the device it
  lives on: there is no separate page for another device’s library. The first
  time Rymembra reads a device’s catalog, a strip says “Reading the library of
  “<PC>”… 12,000/50,000”, and after that only what changed; a reading that is
  interrupted says so, with “Try again now”. No audio file is copied to this
  device until you ask. Tracks of another device stay in the queue, saved and
  restored like any other row.
  - **A filter, not a page.** “All · This device · <name>” sits above Albums,
    Artists, Tracks and Favorites, in Search and on the artist page, on the
    phone and on the PC (it is not remembered, and it does not appear when
    nothing is linked). The sidebar’s “Devices” group, More › Your devices and
    Settings › Devices › “Show in library” open the library already filtered;
    a linked device that is off stays in the list.
  - **One row per track.** The same track on several devices is shown once, and
    the copy that plays is the best one — lossless first, then the higher
    sample rate, then the bitrate; between two lossy files only the bitrate
    counts; on a tie the copy on this device wins. Each track picks its own best
    copy, and an album whose tracks sit on several devices is still one album,
    with one card and its tracks counted once. Two copies on the same device stay two
    rows, as before. A copy that claims to be lossless is checked against the
    file’s size and duration it also declares.
  - **Playing.** A tap plays the track streamed from its device, in 256 KiB
    blocks that are never cached. What the file is — its size and date — comes
    from its first block, not from the owner’s database, which can be behind
    its disk; a file that really changes while it plays or downloads stops
    there, never stitched to the old one. If the device is off or the file
    cannot be opened, the copy on this device plays when there is one, and
    otherwise the row says “<PC> is not reachable” instead of showing an
    error; a track that cuts out halfway says the stream was interrupted, and
    seeking in an MP3 does not read the file again from the start through the
    relay or mobile data (the track boundaries of an MP3 CD image played this
    way are estimated: see Known limits). When the best copy is on another device, the mobile-data setting
    decides (see “Mobile data” above).
  - **A device that is off stays listed.** Its rows are greyed out — dimmed
    with colour, with the title in italics, and a screen reader hears “… is not
    reachable” — and keep their menu, heart and stars, except a row with a copy
    on this device, which stays playable and plays that copy. A tap on a
    greyed-out row shows a neutral notice with the device’s icon. Play on an
    album, an artist or a playlist skips them, and Android Auto, autoplay,
    radio and smart playlists leave out devices that do not answer.
  - **Playlists, hearts and stars work on them.** A playlist can hold a track
    that exists only on another device. Hearts and star ratings given to such a
    track are sent to its owner (they wait if it is off and arrive when it is
    back, the newest wins per field, and an entry the other device refuses with an
    error of its own does not hold back the others), and plays are counted on the owner, once,
    and scrobbled there — never here.
  - **When a device stops sharing tracks.** If at least 50 tracks and a fifth of
    its catalog disappear at once you are asked before they leave your library;
    “Keep them” removes nothing, and the answer is remembered after a restart,
    per device and for that number of tracks. A track that goes away for a
    moment — an unplugged disk, a rebuilt library — stays hidden for seven days
    and finds its place in your playlists again if it comes back, even with a
    new identifier. A playlist that holds one shows it faded, with “<PC> no
    longer shares this track”.
  - **“Forget” says what it will cost, and does not hold the library.** It
    tells you how many playlists would lose tracks and how many listens of
    tracks that exist only on that device would be lost. What you also have
    here moves to your copy — the playlist entries and the listening history —
    even when the owner corrected the tags and the two keys differ. The
    device’s rows are hidden at once and deleted in blocks of 2,000, each with
    a short hold of the library, so a catalog of hundreds of thousands of rows
    never makes a heart, a scan or a playlist edit wait for long; a “Forget”
    that the app was closed in the middle of is finished at the next start. The
    tracks that leave this way also leave the saved queue, “Resume where you
    were”, the queue that “Undo” would restore and the saved position, so a new
    track that takes the same number cannot play in their place.
  - **“Download here”** copies the tracks to this device, into its download
    folder as `<Artist>/<Album>/<NN - Title>.<ext>`, with one queue and one
    thread per device, so a slow PC does not hold back the others. It is in the
    menu of a row, of an album card and of a selection, on the album page and
    on the artist page. From 50 tracks it asks first, saying how many tracks and
    how much space (“at least” when some sizes are unknown), with “Cancel” as
    the default; a large selection is prepared one batch at a time, saying that
    it is counting, and a set of more than 5,000 is sent in blocks. Only audio
    files with the extensions the scan reads are written. A file is written as
    `<name>.<8 digits>.part` and renamed when complete: two queues for the same
    song never write the same part, a file that appears meanwhile is never
    replaced (the new one takes “ (2)”), the same song already there with the
    same size is not downloaded again, and the parts an interrupted download
    left behind are removed the next time that device downloads into the same
    folder. The download folder is scanned at the end, and once the file is
    here it joins the copy already in the library. On the phone a notification
    — “Rymembra is downloading · 3 of 12 · title” — keeps it going with the
    screen off (a `dataSync` foreground service, stopped at the end of the
    queue).
- **The lyrics of a track on another device.** The lyrics panel asks the device
  that owns the track for its text (timed or plain, with its source and offset)
  and falls back to your own lookup — LRCLIB, only with the panel open — if
  that device is off, older, or has none; there is never an error banner for it.
  The text the owner timed by hand arrives as a copy that follows that device:
  it updates when the owner redoes it, it is never published as your work, and
  “Not this one” — or a candidate you choose in its place — holds until the
  owner sends the same text again. Offset corrections, a text you timed by
  hand, a candidate chosen from the list and “not this one” on such a track
  apply here and are sent to the owner, where they wait if it is off; each one
  carries the clock of when you decided it. A plain text does not replace one
  with timings. In the timing editor of a track on another device “Straighten”
  becomes “Next”, with a note that the audio is on that device.
- **The artist page is complete.** The artist’s name in Now playing, on the
  phone and on the PC, is a button that opens the page — the album’s artist
  when there is one — and Back returns to Now playing. Under the albums the
  page lists all the artist’s tracks, including those with no album, sorted by
  album, year, title or most played; “Also appears on” shows tracks that carry
  the name on someone else’s album, such as compilations; and “May also appear
  on”, labeled as a search that can be wrong, shows tracks that name the artist
  in their credits, after “feat.” for example. On the PC the page has Play,
  Shuffle and Download here, and the library filter applies to all of it.
- **The menu of a track of another device** no longer offers Show in folder,
  Remove from library or Delete from disk, which cannot work from here — and a
  selection that holds even one such track loses them too. “Shuffle” is in the
  album card’s menu.
- **Linking is easy to find.** The texts say to press “Copy link” on one PC and
  paste it in “Paste link” on the other, and that field has its own heading and
  line of explanation. A new QR code or link replaces the previous one, which
  is now written next to the code. After linking a computer you are offered a
  name that tells your PCs apart, on both sides. When several devices ask to
  link at once the question shows one at a time and says how many are waiting
  behind it; the next one opens with the focus on “Refuse”, so a second Enter
  cannot accept a device nobody has looked at. A second `rymembra://` link that
  arrives while the first is waiting for your answer is ignored — the first one
  wins — and a discarded link does not bring the window to the front.
- **The rest of the library works around them.** The library’s lists and
  counts — artists, albums, tracks, an artist’s page, search — are read without
  taking the library lock, so rereading them while a linked device’s catalog is
  being read does not make a scan, the analysis or the mirror wait. A changed
  filter drops the old selection and scrolls the new list back to the top;
  headers and the sidebar count what the filter shows, not the whole library;
  on a large selection (Select all) the context menu answers at once.
  “Fill the library” (lyrics) leaves tracks of other devices out: their titles
  and artists are never sent to LRCLIB without a panel open, and the next
  track’s lyrics are not prefetched from another device on a metered network.
  “Send all my history” and “now playing” never scrobble tracks of other
  devices: the owner does it, and a listen of such a track is written to your
  history and queued for its owner in one step, so a busy library cannot lose
  it. “Listen together” hosting with a queue that holds a track of another device
  that you also have here uses your copy — which then counts the listen on this
  PC — instead of refusing the whole queue, and refuses only the tracks you do
  not have on this PC. An open artist page reads only that artist, not the whole list
  of artists, so it does not re-read it every three seconds while a PC’s library
  arrives; “Play”, “Shuffle” and “Download here” on an artist, and “Download
  here” from a large selection, get the ids of the tracks to use from the app in
  one trip instead of loading full rows page by page. Showing a track of another device in its folder,
  from wherever that can be asked, says that the file is on the other device.
  The strips “Reading the library of …” and the download one are not live
  regions with a counter: a screen reader hears when a read starts, ends or is
  interrupted. The question “… no longer shares these tracks” waits for the
  first-run tour and “What’s new”, and the sort button on an artist’s page is
  named after what it shows. “Listen together” says why tracks of another
  device cannot join a session — a session plays only tracks on this device —
  instead of a generic error. Play and Shuffle on an artist play the artist’s
  own tracks, not the whole albums they appear on (a compilation used to bring
  in the other artists’ tracks).
- **The covers of other devices’ tracks** are saved in the cover store like your
  own, at 320 pixels, and replaced by the full-size cover when the same file is
  scanned here.
- **The Wi-Fi stays awake on the phone** during a «Listen together» session
  and while a track of another device plays or downloads (Android's Wi-Fi
  lock: low latency on screen, high performance with the screen off where
  Android still honors it).
- **A “Devices” section in Settings**, next to sync, with the switch, the QR
  code and **one list of all your devices**: the ones linked over the internet,
  the PCs paired for «Listen together» and the devices in sync, merged where
  they are the same device (a phone linked with the QR shows «Listen together ·
  sync» under its name). Rename, Forget, Block, Accept and “Show in library” are
  there; forgetting a «Listen together» PC or a sync device from this page asks
  first. The «Listen together» and sync cards point to it instead of keeping
  their own lists.

- **Linking two devices with the QR pairs them for «Listen together» too**,
  without the four-digit code: each tells the other its «Listen together» key
  inside the encrypted link. A PC you blocked stays blocked: the QR code does
  not prove you want it back — “Unblock”, or pairing it again with the
  four-digit code, does.
- **Listen together away from home**, between devices linked with the QR. A
  linked device that hosts a session tells so in its presence, and shows in
  the panel with «via internet» under its name; joining, inviting, asking to
  enter and the member's own tracks work as at home. A device that the home
  discovery also sees stays on the home network.
  - `rymembra-insieme` no longer knows only TCP: a `Presa` trait (a byte
    stream with deadlines, implemented for `TcpStream`) carries everything,
    `Dove` (`Lan(ip:port)` or `Lontano(key)`) replaces the socket address,
    and a `Strada` opens the internet ones. Over the link each of them is one
    QUIC connection on the `rymembra/insieme/1` protocol, with the usual Noise
    handshake inside, against the «Listen together» key that the QR exchanged.
  - A device that starts or stops hosting tells the linked ones at once, and
    they look for it at once: it shows within seconds, not half a minute.
  - Internet connections get wider timings — connect 15 s, handshake 10 s,
    silence 30 s, forwarded reads 20 s — and the heartbeat stays the same, so
    an older peer is not cut off. A session with a member over the internet
    schedules its starts 400 ms ahead instead of 250. The per-address caps of
    a host count by device key, so two members behind the same relay or
    carrier NAT do not share one.
  - A member's clock estimate keeps samples up to a 400 ms round trip, instead
    of 100 ms at home; the filter on the fastest samples is unchanged.
  - «Wi-Fi only» covers it: on mobile data, joining, accepting an invite,
    inviting or admitting someone over the internet asks first, as for the music of
    other devices.
- **A paired host is found where the broadcast does not reach.** The last
  address at which it answered is remembered (migration 040) and asked
  directly at every discovery round, like an address typed by hand: guest
  Wi-Fi with client isolation, two subnets, a host that had to take a port
  outside 47811–47820. Whoever answers there must still prove the paired key.
- **Forward compatible.** A connection opened for a use this version does
  not know is closed with `insieme.versione` («update Rymembra») instead of
  `insieme.protocollo`, and a frame of an unknown type is skipped — its length
  is in the header — instead of closing the connection: a newer Rymembra can
  add one without breaking the session for the older ones.

### New — in the background and at startup

- **Start with Windows** (Settings › Startup and closing, which used to be
  “Closing and background”). When you sign in to Windows, Rymembra starts
  minimized to the taskbar. The switch shows what Windows says: if you turned
  the entry off in Task Manager it tells you so and does not override your
  choice. It works on the installer copy (an entry in Windows’ startup list,
  removed on uninstall) and on the Microsoft Store copy (a startup task). Off
  until you turn it on. Installing a newer version by hand over this one keeps it
  as it was.
- **A one-time question** on the PC offers to start with Windows and keep
  Rymembra in the tray when you close it; the phone gets its own, about the
  background service below. It does not appear during first-run setup or the
  tour (on the phone, which has no tour, it waits only for setup and “What’s
  new”). “Later” puts it off until Rymembra next starts, and so does closing
  the window while the question is unanswered; once you answer, it is not asked
  again.
- **Stay active in the background** (Settings › Devices, Android). A foreground
  service keeps Rymembra running after you swipe it away from recent apps, so
  your PCs can reach the phone whenever they like, with a minimal notification
  (“Rymembra is active · connected to <PC>”, hidden on the lock screen) and a
  “Turn off” button. Off by default, and it costs battery. It does not turn on
  “Reachable from the internet” — that is a separate yes, and the card says so.
  A button opens Android’s battery optimization page, with a note for
  manufacturers (Xiaomi, Huawei, Samsung, Nothing, OnePlus, Oppo) that close
  background apps on their own; Rymembra never asks for the exemption itself.
- **It starts when the phone does, and after an update** (Android). With “Stay
  active in the background” on, after a restart of the phone Rymembra starts by
  itself, without opening the app, as soon as you have unlocked it for the first
  time — and again after Android replaced the app with a new version, whether
  by Google Play’s automatic update or by an update installed from Rymembra:
  the notification comes back, the PCs you linked reach the phone, Android Auto
  finds Rymembra ready (the tree, the resume), and the play key of a headset or
  a car works. “Start with the car” can start the music too, as far as Android
  grants the audio focus (see Known limits). When you open the app later it
  joins what is already running — one core, the music keeps playing. With the
  setting off nothing changes: nothing starts at power-on or after an update.
- **Android Auto does not need the app open.** When the car asks for the
  library and Rymembra is not running, it starts its core by itself, even with
  “Stay active in the background” off, instead of showing “Open Rymembra”.
  (Android may close the process again when nothing plays and nothing keeps it
  alive; the car then asks again.) Only the core starts: the backup, the sync,
  the enrichment, the analysis, the folder watch and the update check wait for
  the app, so a restart of the phone costs no battery and no disk for them. The
  notification says “Rymembra is starting” until the core is up, and
  “Rymembra is resting” if the core cannot even be loaded.
- **Start with the car** (Settings › Devices, Android, under “Stay active in
  the background”). When the phone connects to Android Auto, Rymembra starts
  playing by itself in place of the last app you used, resuming the queue it
  had saved. Off by default, it works only with the background service on and
  turns off with it. Rymembra asks for the audio focus first: if Android does
  not grant it — a call in progress, another app that will not give it up or,
  on Android 17, the restriction on audio asked for from the background —
  nothing starts. It is not in the Google Play build.
- **Start from a link.** `rymembra://collega/…` links open Rymembra on Windows,
  from the installer copy and the Store copy, and ask you to confirm the
  device’s name and fingerprint before linking anything.
- **The window reopens where it was** — same size and place, maximized if it
  was — after the X with the tray icon, after a `rymembra://` link and after a
  restart, instead of at Windows’ cascade position; if its monitor is gone it
  opens on the main screen. Rymembra remembers the window’s outer rectangle
  (`ui.window.geometry`, never in a profile) and, when it recreates the window,
  measures the new window’s own frame and checks the size it got, so a window
  that goes to the tray and comes back many times does not grow.
- **The log records the phases of start-up**, one line each (`[avvio] fase …:
  +N ms`, counted from the beginning of `run()`), so that a slow start can be read
  from it: the library opened, the rest of the start on the window’s thread, the
  gate, the page’s first questions, and which way showed the window — the page’s
  “ready” or the two-second safety net. Only phase names and milliseconds.

### New — updates that show where they are

- **A card in the notification stack shows each step**: downloading (percentage,
  size, speed and time left), verifying the signature, installing, restarting.
  It moved there from the top of the page, so it no longer pushes the page down.
- **“At close”** (PC, installer copy). The update is downloaded and verified
  right away and installs when you really exit Rymembra — “Exit” from the
  tray, or the × when there is no tray icon — without reopening it. After three
  days the card offers “Install now” again, and “Exit” from the tray installs.
  It never installs while Windows is shutting down or signing you out. The
  download stops at 256 MiB; turning “Check for updates” off stops one in
  progress and discards a package that finishes afterwards, so no installer
  waits for the next quit; and the copy that “Install now” restarts opens
  normally even when the one that ran the installer had been started by Windows
  or by a `rymembra://` link. The Store copy has no updater: the Store updates
  it.
- **A “What’s new” window** with a few illustrated steps opens once after an
  update, not on a fresh install — not even one that is linked to a PC right
  away. On the phone you swipe through it.

### Changed — what works differently

- **iTunes and Deezer are off by default, for everyone.** Each has its own
  switch on the Metadata card of *Settings › Folders and scanning*, with a
  note on its terms. There was no switch before, so this update turns them off
  on every copy: switch them back on if you want them. With both off,
  MusicBrainz alone does not confirm a single track, so only whole albums are
  enriched, enrichment adds no genre, and covers come only from the Cover Art
  Archive.
- **Similar tracks from ListenBrainz have a switch of their own**, in the same
  place, and are fetched even with no albums to enrich (a library tagged with
  Picard) and with enrichment off. Until you touch it, it follows automatic
  enrichment: if you had that off, nothing new is sent.
- **Playback pauses when the output in use disappears** — Bluetooth headphones
  switched off or out of range — on Windows too, with or without a pinned
  output, as it does on the phone. It also pauses when the PC wakes from
  sleep, instead of resuming by itself.
- **“Next” and “Previous” from outside the app skip a track that cannot be
  opened, as the end of a track already did.** That is the media keys, the
  tray menu, the taskbar thumbnail buttons, the notification, headset buttons
  and Android Auto. They skip a file that is gone, a file Rymembra cannot read
  or is not allowed to open, and a track that exists only on another device
  which does not answer or which mobile data does not allow. At most three
  are skipped in a row, each with a “was skipped” notice. A whole source that
  is missing — a network folder that does not answer, a drive or a cloud
  account that is not there — still stops on the track with the error. The
  buttons inside the app still stop on such a track, with the error and what
  to do about it.
- **An import never replaces a playlist you made.** A Spotify archive, a link,
  a playlist file, the old 1.0 database, a profile or a Drive restore that
  brings a different playlist with the same name puts it beside yours — “Name
  (Spotify)”, “Name (Internet Archive)”, “Name (file)”, “Name (1.0)”, “Name
  (.ryprofile)”, “Name (Drive)” — and the plan names both; restoring again
  finds that copy instead of making another. A playlist both libraries share
  still only receives the tracks missing here. Playlists imported from an
  archive or a file by 3.2.0 or earlier cannot be told apart from yours, so
  the first re-import puts the new copy beside them.
- **A disc split into folders is one album.** “Title (CD1)” and “Title (CD2)”
  — or “- CD1”, “CD2”, “[Disc 2]”, “Disc 1 - …” — make one album; “(Vol. 1)”
  and “(Vol. 2)” stay two. Existing libraries are regrouped once after the
  update, so some album cards merge.
- **Tracks that “Keep a copy” skipped in 3.2.0 go back to the queue once.** On
  a track already played from Explore it marked the copy done without
  downloading anything: after the update, press “Resume” on the Imports page.
  Tracks marked “not found” because of a canceled search or a catalog that was
  down can be searched again with the new “Also retry the N not found”.
- **The Microsoft Store copy keeps its own library**, in a data folder of its
  own (`…rymembra.store`, which Windows keeps under `%LOCALAPPDATA%\Packages\`
  and removes with the app). Opening the installer copy’s library from inside
  the package split the database from its `-wal` and `-shm`, which went to the
  package’s private folder. On first start, while its library is still empty,
  the Store copy offers to copy the library it finds — the installer copy’s,
  or its own from before this version — leaves the original untouched, and
  closes. “Start fresh” turns the offer down for good; Escape or a click
  outside only puts it off to the next start. It no longer moves Aether’s data
  folder, and its “Open the data folder” and “Open the log folder” open the
  package’s private folder, where Windows really keeps the files. The Store package
  requires Windows 10 2004 (build 19041).
- **A skin you can always get out of.** After you wear a skin from a file, the
  “Keep …?” question goes back to the previous skin by itself after 15 seconds
  without an answer, and holding Shift for half a second as Rymembra’s window
  appears switches back to Plain: Rymembra asks Windows about that one key, in
  the first seconds after its window shows, so it works before the page has
  loaded and even when the window opens behind another.
- **A folder you add is read at once** — from Settings, by dropping it on the
  window or from the empty Home: its tracks appear a few seconds later,
  without pressing “Scan”.
- **“Undo” waits for you.** Its notices pause while focused or under the
  pointer, Ctrl+Z undoes the last one, and deleting a playlist asks first.
- **The window is no longer a web page.** A right click on an empty part of it
  no longer opens Edge’s menu (Back, Refresh, Save as, Print), and the
  browser’s shortcuts — F5, Ctrl+R, Ctrl+P, Ctrl+S, Ctrl+F, F3… — no longer
  reload, print, save or search the page. Text fields keep Cut, Copy and
  Paste, and Rymembra’s own shortcuts are unchanged.
- **The window no longer waits for the library.** The library opens in the
  background, and a migration with it: the window appears at once and says
  “Opening the library…” or, when the library has to be updated, “Updating the
  library…”, with the name of the copy made first
  (`rymembra.db.schema-NNN.bak`) and a note that on a large library it can
  take a few minutes. Before, nothing appeared until the library was open, so
  a long update ran invisibly, and opening Rymembra a second time meanwhile
  hung.
- **The analysis after a scan stays out of your way.** The fingerprint and
  loudness passes run in Windows background mode — lower processor, disk and
  memory priority, so a program in the foreground gets the processor first —
  and on battery they use a single thread, where they used three
  (fingerprints) and two (loudness) and kept two or three cores busy for as
  long as the analysis lasted. The work is the same and takes longer on
  battery; the player’s own audio and decoding threads are never put in
  background mode. Elsewhere than Windows the battery is not known, and the
  passes go as they did.
- **The X really closes the window** when “The X closes the window and Rymembra
  stays in the tray” is on — in 3.2.0 it only hid it. The music, the media keys
  and the tray icon stay, and the window’s WebView2 processes go away. “Show”,
  a click on the icon, opening Rymembra again, a `rymembra://` link or a
  “Listen together” invitation bring the window back. With the Skin Studio
  open, closing waits for it to save, like every other close. The tray menu
  labels are remembered, so the icon needs no window to appear, and the media
  keys and the volume flyout hang on a window of the program’s engine, not on
  the app window. The X asks Windows whether the tray icon is really there: if
  Explorer is missing or not answering, the X closes the program as it always
  did, instead of leaving a process with no window and no icon. A playback
  error that happens while the window is closed is shown when you open it
  again.
- **The sync documents carry a capability mark.** Each device’s document has a
  `capacita` field inside `content` (`["voci-assenti-1"]`). The version of the
  format is the same, 1, for 3.2.0 and 3.3.0, and 3.2.0 ignores the field;
  nothing reads it yet, but a later 3.3.x will be able to tell a 3.3.0 device
  from a PC still on 3.2.0. Each device rewrites its own document once, on the
  first sync after updating.
- **The log writes the same line at most three times a minute**, then counts
  the rest and says how many it left out, so a linked device that keeps asking
  while a scan holds the library can no longer fill the three log files (2 MB
  each) in a few hours. Panics and start-up failures are never held back.

**Folders in the cloud.**

- **The track cache no longer makes one track wait for another.** One lock
  held the whole cache, disk included: a two-megabyte window being written on
  a slow disk stopped the next track being prepared, «Listen together»
  streaming and the analysis. The lock now keeps only the bookkeeping; bytes
  are read and written outside it. A writer *reserves* the holes it fills,
  so two readers asking for the same bytes do not write them twice; a
  segment enters the index only once its bytes are on disk; a copy in use is
  marked and goes away with its last user.
- The cache index is written every 4 MiB, when a copy completes, when its
  stream closes and when the cache closes — not after every window — and
  `sync_data`, the index and the reassembly of out-of-order copies run on
  the cache's own thread («rymembra-cache»), not on the one that plays. A
  copy that was complete but not yet reassembled when the app closed is
  reassembled at the next start.
- «Clear cache» and «Disconnect» wait, up to two seconds, for a copy being
  read at that moment: when they return, its files are gone.
- **Dropbox notices a new folder, «Refresh now» and a disconnection at
  once.** The long-poll runs on a helper thread, and the account's thread
  waits on a bell that a wake-up rings too; before, it waited for the
  long-poll to end, up to about two minutes. The request already sent is not
  thrown away: the next round with the same cursor waits for it. A
  `backoff` from Dropbox no longer sleeps the account's thread: it delays
  the next long-poll, and a wake-up interrupts it.
- **Google Drive says why a track will not download.** A `403` on the bytes
  now reads its reason: the file's download quota (`downloadQuotaExceeded`)
  is `cloud.quotaExceeded`, not retried; a file whose sharer turned
  downloading off, or that Drive blocked (`cannotDownloadFile`), is the new
  `cloud.downloadForbidden`. Both were a bare `net.http 403` before.
- **A `503` with `Retry-After` is waited for as asked.** It becomes the new
  `net.unavailable`, which carries the wait, and every retry — the network
  layer's and the account thread's pause — honors it, instead of doubling
  from one second. A `503` without the header stays `net.http`. A wait of
  more than 30 seconds is not cut to 30 and retried — which earned another
  `429` — but reported at once, with its wait inside the error, for whoever
  can afford to wait (the account’s thread, the scan) to honor in full.
- **WebDAV follows redirects** for a track's bytes: up to five, `https`
  only. The password follows a redirect only while it stays on the same
  server (scheme, host and port: `Rete::con_permesso_in_casa`); a CDN with a
  signed address gets nothing. A `PROPFIND` still does not follow redirects —
  an item's identity is its path — and the error says where the server
  wanted to go.
- **A WebDAV server that ignores `Range` is played anyway**, read in order
  (`Rete::di_fila`): one response serves the windows one after the other,
  and only a jump back reopens it. It was `cloud.rangeUnsupported`, a track
  that did not play.
- **OneDrive lists four folders at a time**, level by level, like WebDAV:
  in a library of a thousand folders the cost is the round trips. The
  listing also asks for `@microsoft.graph.downloadUrl`, the signed address
  that `/content` redirects to: the tag reading that follows the listing
  starts from there, one `302` fewer per file. It is kept in memory only,
  for 45 minutes at most, and an expired one goes back to `/content`.

**Building and the code.**

- The app crate is a library (`rymembra_lib`, with `run()`); `rymembra.exe`
  is a one-line binary that calls it.
- Desktop-only dependencies — the tray, the updater, single instance, SMTC,
  the Recycle Bin, the native error dialog, the Credential Manager — moved to
  a `[target]` table, and the modules that use them have an Android
  counterpart in `src/mobile/` with the same commands. `media.rs` became
  `media/`: the shared gestures in `mod.rs`, SMTC in `smtc.rs`, the Media3
  session in `android.rs`.
- A new crate, `apps/desktop/rymembra-android`, is the bridge to Kotlin: one
  JNI method, `Ponte.chiama(command, arguments)` with JSON in and out, and its
  `unsafe` stays in `jvm.rs`, under the same declared exception as
  `rymembra-barra`.
- On Android the TLS roots are the Mozilla list compiled in (`webpki-roots`):
  `rustls-platform-verifier` there needs JNI and a Gradle component.
- `apps/desktop/src-tauri/gen/android` is versioned now; only `gen/schemas`
  is ignored.
- **The CI builds Android.** A new `android` job runs clippy for
  `aarch64-linux-android`, `tauri android build --apk --debug` and the Gradle
  lint; `deny.toml` checks the Android dependency graph too (`jni` and
  `ndk-context` were outside it).
- `rust-version` is 1.91, the minimum of `iroh` 1.0 (see the device link).
- **A clean `npm ci` builds the interface again.** `vite.config.ts` reads
  `process.env` and `@types/node` was not a declared dependency, so `tsc`
  failed and with it `build:web`, CI and the release build; it is now a dev
  dependency.
- **`cargo deny check` passes**: BSD-2-Clause (`spez`, through iroh) is allowed, and the few
  advisories that do not reach Rymembra's code are listed in `deny.toml`, each with its
  reason. Two are closed by an update and no longer listed: `tokio` 1.53.3 (`AsyncFd`) and
  SQLite 3.54.1, which `rusqlite` 0.41.1 bundles (a database opened with a `-wal` built by
  someone else).
- **Dependencies.** `tokio` 1.53.3; `tauri` 2.12.7 with `wry` 0.57.1 and
  `tauri-plugin-dialog` 2.8.3 (patch releases: an empty URI path no longer panics the IPC
  and asset handlers, among others); `zip` 9, which closes the advisories about extraction
  that Rymembra never calls; and `rusqlite` 0.41.1 with SQLite 3.54.1.
- **Gradle 9.8.2**, with the distribution’s SHA-256 checked by the wrapper; vite 7.3.8.
- **The release workflow checks the APK’s Android Auto icons.**
  `strumenti/apk.js controlla` runs `aapt2 dump resources` and stops the
  release if one of the project’s `auto_*.xml` drawables is missing from the
  resource table: Android Auto asks for them by name, and R8’s resource
  shrinking had removed all of them in a test release (`res/raw/keep.xml`
  keeps them).
- **Releases start from the tag**, a manual run from a branch stops at once,
  and a release already published is never uploaded to again. The
  `niente-di-vietato` check covers `rymembra-android`, `rymembra-barra`, the
  interface tests and the Kotlin sources; `strumenti/firma.js` accepts a key
  without a password, as `tauri signer` does.
- **The release starts with a short job that checks the five signing secrets**
  of the `release` environment — the shape of the minisign key, the Android
  keystore opening with its password and alias, and the certificate’s
  fingerprint — before any long build, so a missing or wrong secret shows up in
  two minutes instead of after an hour and a half. It is a third approval of
  that environment, at the start. A minor or major release (patch 0) is stopped
  at the tag if it has no “What’s new” steps; a patch release can still go out
  without them. The CI check on R8 also covers the native functions of the
  Android bridge that start the core from the service, read from the Kotlin
  source: a renamed one stops the release.
- **A security advisory published on release day no longer stops the release
  build**: it is flagged at the top of the draft. The workflow that builds the
  Microsoft Store package reports it as a warning too. Licenses and bans still
  block. Release jobs have longer time limits, and the desktop build no longer
  produces a static library nobody uses.

- `npm run version:set` rewrites `Cargo.lock` and `package-lock.json` too, and
  `check:version` checks them and refuses a version the Android
  `versionCode` cannot hold. `npm run verify` uses `--locked`; the new
  `npm run verify:ci` runs the Rust checks with CI’s toolchain and
  `-D warnings`.
- `THIRD-PARTY-NOTICES.md` includes the license files over 32 KiB, which were
  dropped (crossbeam-channel’s CC BY 3.0 and the Go texts); a file too large
  is listed and stops the build. The signing preflight stops a key pasted with
  a trailing newline.
- The website’s build checks catch external resources on any element, in
  `srcset`, in `@import` and in copied JavaScript, protocol-relative links,
  translations that drop a placeholder or a link, and repeated JSON keys. The
  docs’ links to the sources are checked against git, so a wrong letter case
  no longer becomes a 404 on GitHub.

### Security — lyrics, linked devices, files and updates

Three reviews of the code, in November 2026. The first, on the 10th, read
eleven areas against `SECURITY.md`, fuzzed the untrusted parsers for three
hours and probed the phone build on an emulator; the second, the day after,
checked those fixes again, read the interface, the texts, the documents and the
release, and fuzzed the parsers once more; the third, on the 20th, went through
everything that is new since 3.2.0 with twelve readers, and tried the upgrade
from 3.2.0 in Windows Sandbox. What they fixed is below, by area. Some low-risk
findings are still open, and signing the sync documents is planned work
(`SECURITY.md`).

**Lyrics.**

- **A crafted lyrics text can no longer take all the memory.** A text of a few
  dozen kilobytes — `[0:0]` tags and `<0:0>x` words — took about a gigabyte of
  memory and seconds to read, and one of 256 KiB tens of gigabytes, because
  every time of a line cloned all its words. The flaw was already in 3.2.0,
  reachable through LRCLIB (where anyone can publish, with no account), a
  `.lrc` beside a track and the tags of a file; this release added linked
  devices, which can send a text too. The reader now bounds its own cost
  whatever it receives — 32 distinct times and 512 timed words per line, 16,000
  rows and 200,000 words in all, 16 secondary lines per row, the closing `>` of
  a word tag looked for only within 32 bytes, an `[offset:]` beyond one hour
  counted as none — and drops the excess instead of leaving it as text, so
  saving a text and reading it again changes nothing. Every entry point also
  caps the bytes before the reader sees them: 256 KiB for a `.lrc`, a tag or an
  LRCLIB field (an LRCLIB entry with a text field over that, or a name over
  1 KiB, is dropped and the others of the list stay), 48,000 bytes for a
  correction from a linked device (more is refused, not cut). A text of
  thousands of different lines at the same time, or of nothing but `<`, no
  longer takes seconds to read (it was quadratic), and the rejected-entries
  list of a track keeps the last 64 instead of growing without end.

**Your devices over the internet.**

- **Linking a device needs its QR code and a «yes».** The code's random
  16-byte token is valid for ten minutes and once, compared in constant time;
  each device gets at most ten attempts a minute, and a wrong token does not
  end the code, so nobody else on the network can expire it. The
  device showing the code asks its user before anything is linked. The
  `rymembra/associa/1` protocol is closed whenever no code is on screen, and
  `rymembra/lontano/1` turns away any key that is not linked before it can ask
  anything. So does `rymembra/insieme/1`, and over it «Listen together» still
  proves its own key in the Noise handshake, checked against the paired PCs as
  at home: two locks, each with its own key.
- **What a linked device can read**: the lists of tracks in local and network
  folders — only the ones this device watches now, so a folder you take away
  stops being shared at once — and the file of such a track by its id, while it
  is still under a watched folder, with size and date checked around every
  read. No path crosses the connection. Frames are capped at 1 MiB, and
  inflated at 16 KiB while linking and 64 KiB for a request. An answer is read
  in two steps, with a ceiling for each kind — a presence 16 KiB; “done”, a
  refusal and the head of an answer of bytes 1 KiB; data 8 MiB and a weight of
  at most 560 Ki, where a JSON value counts one and an object five, because
  that is what it costs to hold — so 8 KB that open into 8 MiB cost about
  10 MiB instead of 150 to 260, 20 KB of tiny objects that used to take 164 MiB
  are refused, and the worst answer accepted takes about 65 MiB (measured),
  while the largest catalog summary that fits on the wire and a page of 500
  rows stay inside with a margin of one and a half; and an answer of bytes is
  never longer than what the request asked for (a piece of up to 2 MiB, a cover
  of 1 MiB), which the head says before anything is allocated or downloaded.
  Lists are capped at 500 entries,
  requests at 8 at a time and connections at four per device (a fifth closes
  the oldest).
- **The device's key** is in the system keychain (`lontano.chiave.<device>`;
  the Android Keystore on the phone), never in the database, and an existing
  one is never overwritten. The log names no key, address or device.
- **New questions between devices**: the catalog (a summary, then pages of 500
  ids), a heart or rating (`Valuta`), the lyrics of a track (`Testo`) and a
  correction to them (`TestoScrivi`). A device is asked a new question only after
  it declared the matching capability — `catalogo` or `testi` — in its presence;
  an older build is never sent one, and answers the old ones as before. The
  answering side serves only devices that are still linked, and checks that on
  every question, not only when the connection opens.
- **Which tracks are shared**: only files in watched local and network
  folders, never cloud folders, catalog tracks, a path, or the rows of another
  device — though what a device sends for each of them, and what the other
  keeps, is quite a lot: genre, album artist, when it was added and last
  played, codec, bitrate, sample rate, a content key, the MusicBrainz ids and
  the times of the last heart and rating (PRIVACY § 4-quinquies lists them).
  The rows of another device are not shared onward, not in the profile, the
  Drive backup, sync, playlist files or scrobbles, and a restore or an account
  import no longer writes statistics onto them. A playlist that contains one
  carries the track’s key — artist, title and album, normalized, in clear —
  which does travel in the profile, the Drive backup and the sync file, because
  the playlist must find the track again. The other thing that reaches a
  profile you export is the text of a song fetched from the owner, which sits
  in the lyrics table.
- **Writes from another device**: `Valuta` and `TestoScrivi` act only on tracks
  the answering device shares (never cloud, catalog or a third device’s
  tracks), and count together against a limit of 60 writes a minute for each
  device. Lyrics are written to the library only: a linked device never writes
  a file in the owner’s music folders. A text is capped at 256 KiB when read
  and 48,000 bytes when written, 4,000 lines, 40,000 words, times up to 12
  hours, an offset up to one hour, no control characters; at most six
  corrections wait per track, and a device can write at most 100 lyrics texts
  in 24 hours on another one. A correction carries the clock of when it was
  decided and does not override a hand-timed text that is more recent; when it
  replaces one, the old text is kept as a copy of one level, and “Restore the
  previous lyrics” in the lyrics panel puts it back. Hearts and ratings keep a
  clock each, so a heart given before some stars does not override a heart you
  removed in between, and an entry waiting for a device that rebuilt its
  library follows the track to its new id instead of being dropped.
- **Everything received is validated field by field** before it reaches the
  library: at most 200,000 rows per device, names of 200 characters, keys of
  300 — a track whose key is longer is not shared, because a cut key could name
  another track. A bad page is discarded alone. A device cannot make this one
  hold the library lock for tens of seconds: rows leave in blocks of 2,000,
  10,000 at most per round; at most 20,000 rows are matched in memory; a round
  stops after 2,000 pages or 10 minutes; whether the device is still linked is
  checked inside the write transaction, so a page that arrives after “Forget”
  brings nothing back. Listens received from a linked device never move “last
  played” back, a future start counts as now, and at most 120 an hour are
  accepted per device — one that arrives again with the same track and start
  counts toward them without rewriting anything. A device that declares the
  same MusicBrainz id as one of your albums cannot change that album’s title,
  artist or cover on your side, and enrichment never reads, sends to
  MusicBrainz or rewrites the rows of a linked device’s tracks.
- **The quality a device declares for a track** is checked against the size and
  duration it also declares.
- **Covers from another device are held to tighter limits than the ones in
  your files**: at most 1 MiB, only JPEG, PNG or WebP (also in “Listen
  together”), at most 1024 pixels a side read from the header before anything
  is decoded, two decodes at a time in the whole program, and at most 256 MiB
  in the store, counted on what is written (the re-encoded cover and its
  thumbnail), not on the size of the image received. A 0.4 MiB progressive JPEG of 8192×8192 used to cost 577 MiB
  of memory. They are cached per device, read only while the device is still
  linked, shown only when their bytes are an image of those three kinds, and
  never kept by the window; every `rymembra-cover` response says
  `X-Content-Type-Options: nosniff`. A linked device can ask only for the cover
  of a track you share, and cannot tell whether another image is in your
  library; a decoder that fails on a hostile image does not take down the
  thread that serves the covers of “Listen together”. What a device says about
  itself (name, platform, version) is cut to 64 characters of plain text.
- **A device that insists cannot cost much.** More than 30 presence
  announcements a minute from one device are refused, and 30 wrong requests a
  minute make it ignored for a while — without disconnecting it; the node
  writes at most 20 diary lines a minute, the app’s diary writes the same line
  at most three times a minute and counts the rest, and the window’s mailbox is
  bounded, so a device that insists can neither wake the window’s thread without
  end nor rotate the diary away. A device that asks for large answers and never reads
  them does not keep its seats: each 64 KiB piece of an answer has 30 seconds,
  and a link attempt that never opens its stream is closed after 10.
- **“Download here” cannot be made to write without limit.** The size a device
  declares must be close to the one in its catalog, never zero and never above
  8 GiB; on Windows the disk space is reserved before the first byte (on
  Android a full disk shows up while writing), a file that ends early is not
  counted as downloaded, and only audio files with the extensions the scan
  reads are written.
- **A forgotten device can no longer read the library on connections it had
  already opened.** Every request of the device link checks that the key is
  still linked, and forgetting a device — here or there — closes all of its
  connections and “Listen together” streams; a track of that device that was
  playing asks it for nothing more, and listens queued for it are not sent.
  “Forget”, a “forget me” from the other side and a new link take effect at
  once, even while a scan keeps the library busy, and no later read of the
  library undoes them. At most 8 requests are served at a time per device,
  across all of its connections.
- **Linking shows who is on the other side.** The link names the device as it
  calls itself and a short fingerprint of its key, to compare with the one
  next to the QR code; the PC asking for the «yes» shows the same. Showing a QR
  code or opening a link no longer turns on «Reachable from the internet»
  without a separate yes. «Forget» also removes the «Listen together» trust
  the QR gave, and a QR code never unblocks a PC you blocked.
- **Turning off “Reachable from the internet” closes the node at once**, even
  while a command still holds it: nothing is accepted any more, every
  connection closes and the QR code stops being valid. Before, the node stayed
  reachable for up to about four minutes. `rymembra/associa/1` no longer
  counts an attempt when no QR code is shown, and the QR code is canceled when
  you leave the Devices page or the window goes to the tray, one still being
  made included.
- **The internet link uses only the system's DNS servers** — no fallback to
  Cloudflare, Google or Quad9 — and makes no plain-HTTP captive-portal check.

**Listen together.**

- **Discovery no longer pauses on datagrams it drops**: a PC on the LAN
  sending about twenty long datagrams a second could keep a host from being
  found. Messages waiting for the session are capped at 256 and 8 MiB per
  connection, with TCP holding the sender back.
- **A fake discovery reply no longer hides the host.** One sent right after
  the real one took its place; a PC now keeps up to four addresses per
  fingerprint, skips for a minute an address whose connection never proved the
  key, and tries the next at once. Discovery announces at most two hosts per
  source address per round, and replies from typed or remembered addresses
  always get through.
- **A pairing request no longer opens the code dialog by itself**, nor brings
  the window forward. The host sees a row — a PC calling itself by some name
  is asking to pair — with “Show the code” and “No”, and the code and its
  attempts start only from that click, so a stranger can no longer use them up
  by sending commitments and hanging up. One request at a time and three per
  address in ten minutes; a key refused, or left unanswered, shows no new
  request for ten minutes.
- When a member is lowered to “Listen” or removed, the gestures it had already
  queued on the host are discarded.
- Names declared by other PCs go through the same cleanup as saved names,
  which now also removes lone direction marks, word joiners and soft hyphens.
  They are isolated from the text around them, and the pairing dialog says
  that the other PC picks its own name, and warns when it matches a paired PC.

**Profiles, sync and backup.**

- **A profile can no longer make Rymembra delete files outside its cover
  store.** The cover hash in a `.ryprofile` went into the library unchecked,
  and the automatic cleanup of orphan covers built a path from it and deleted
  it: `../`, an absolute path or an uppercase twin reached any `*.jpg` on the
  disk. The store now never builds a path outside itself for anything that is
  not lowercase hex, and such rows are dropped on import.
- **Archives that lie about their size are stopped by what they really
  inflate.** Profile entries are read at most up to their declared size, with
  a budget on the real bytes of the whole archive; the Spotify archive takes at
  most 10,000 entries and 1 GiB, and its JSON files — like sync documents — are
  value-counted before parsing, so a few hundred kilobytes of zip can no longer
  ask for gigabytes of memory. A sync document that fails to parse is not
  downloaded again at every pass.
- **Sync no longer adds watched folders on network hosts this PC does not
  already use** (`\\host\…`, also written with mixed separators or as
  `\??\UNC\…`), so a sync document cannot make the scan open SMB connections —
  and send the Windows login hash — to an arbitrary host; the Drive restore
  plan shows such folders as not checked instead of probing them. The sync
  folder must still be writable by you alone: its documents are not signed
  yet, which is planned work.
- **A profile that carries library data with an empty library identity** is
  treated as coming from another library.
- Renaming a sync device that is waiting to be accepted no longer accepts it.
- A zip entry that unpacks beyond its declared size is refused by the library itself, as
  corrupt, before Rymembra’s own total limits are reached.

**Imports and catalogs.**

- **Catalog downloads start only from the catalog the row claims** — an
  `archive.org/download/…` file or Audius’ own download path — and follow
  redirects only inside it; a crafted profile could make the download queue
  fetch any address and drop a `.url` or `.lnk` into the music folder. What is
  downloaded must be audio (FLAC, MP3, AAC, Ogg, WAV, AIFF, MP4), its
  extension comes from its content, every download has a byte cap, and Audius
  nodes, cover addresses and redirects go only to public host names. A file
  that a profile’s row names in advance is used only if it is the track the
  row is for.
- **The old 1.0 database chosen for import is opened as an untrusted file**:
  only its main file is read — never the `-wal` or `-shm` beside it
  (RUSTSEC-2026-0459) — with `trusted_schema=OFF` and read-only queries, and
  it is refused if the tables it reads are views or virtual tables. The plan
  says when a pending `-wal` was ignored.

**Cloud folders.**

- **Only the chosen folders are kept.** The change feeds of OneDrive, Google
  Drive and Dropbox cover the whole drive, and every change anywhere in it was
  written to the database and never removed; those rows go at the account’s
  next pass, or when Rymembra starts for an account that is waiting to be
  reconnected, which has no pass of its own. The log no longer names cloud
  folders, and the WebDAV password, Dropbox temporary links and Drive upload
  sessions no longer appear in debug output or errors.
- **A connected account with no folder chosen contacts nothing.** Its pass
  asks the service no question — no change check, no listing — until you add
  a folder, which wakes it at once; what the mirror still held of the last
  folder removed is deleted, and the stale change cursor is forgotten, so the
  next folder starts from a fresh one.

**Skins and the Skin Studio.**

- **A skin can no longer redraw a consent dialog.** Inside the dialogs that
  ask for a yes — linking a device, the “Listen together” code, invites, the
  firewall question, deleting from disk, removing rows from the library,
  moving a folder you already watch under another name, reviewing or replacing
  a skin, restores and applying a profile — skins apply no layers, images or
  fonts; the text uses the system font and the skin’s colors stay. Those
  dialogs also sit above notifications and menus, which a skin could enlarge
  over their buttons.
- **Skin files are checked before they are opened.** Images are capped at 4096
  × 4096 pixels, read from their header (skins installed before the cap keep
  working); an archive with more than 64 entries or zip64 is refused; Windows
  device names (`con`, `nul`…) are refused as ids and file names, also in
  profiles and in skins restored from Drive, and an installed skin with such a
  name shows as broken and can be uninstalled. A resource address built from
  `..` or `.` no longer leaves the skin’s folder.
- Skin names, authors and descriptions can no longer contain bidirectional
  controls or invisible characters, and names inside questions are isolated.
- A hostile Skin Studio draft — one from a profile, say — with one enormous
  key no longer exhausts memory or processor time while the Studio locates its
  lines.

**The window and the log.**

- **The window can no longer be taken to another page**: on Windows and
  Android anything that is not Rymembra itself — a website, a blank page, the
  app’s own resource addresses — is refused in the main window, and the log
  notes the refusal.
- **AI service errors no longer carry the API key** to the screen or the log.
- **Links opened in the system browser are always `https` pages**, parsed and
  normalised first; a catalog link must have a real domain name.
- **The log names no audio output** (Bluetooth headphones are often named
  after their owner) — only a short fingerprint — nor the address a browser
  failed to open, which can carry a token; and text from outside can no longer
  write fake lines into it.

**Windows.**

- **`rymembra:` links on Windows are untrusted input**, as on Android: only the
  exact prefix, at most 1,024 characters of `A-Za-z0-9-_/=`, anything smuggled
  after the closing quote of `"%1"` is ignored, and nothing is linked without
  your confirmation. The handler is registered by the installer (and by the
  Store package) for the current user only. A second link that arrives while
  the first waits for your answer is ignored, and neither it nor a link that is
  not a linking one brings the window to the front.
- **The startup entry** is never written by a test copy (one with a custom data
  folder), and an entry turned off in Windows is never overridden.
- **`unsafe` in six new places.** 3.2.0 had it in two, both in
  `rymembra-barra`: the taskbar buttons (`finestra`) and the drive type
  (`unita`). It is now in eight, all declared, each block saying why it is
  correct: seven in `rymembra-barra` — those two and, new, background mode and
  battery (`sottofondo`), USB eject (`espulsione`), the Shift key at startup
  (`maiusc`), the three registry calls for the startup entry (`registro`) and
  the never-shown native window that hangs the media keys (`messaggi`) — and
  `jvm.rs` in the new `rymembra-android`, where the two pointers `tao` hands
  over become `jni` objects. The lists in the `Cargo.toml` comments agree.

**Phone.**

- **Updates: the APK is checked before Android’s installer sees it, and again
  right before it does.** It is verified with the updater’s minisign key, for
  the version announced — an APK without a signature is not offered — then
  opened to make sure it is the same package, signed with the same certificate;
  and it is downloaded only from a GitHub release asset. The signature is
  checked once more when you tap “Install”, against the bytes that are then on
  disk, so a file changed in the cache while it waited is deleted and never
  reaches the installer. Android’s own check protected only an update over
  Rymembra: an APK with another package name was offered as a new app.
- **Only trusted controllers browse the music session**: the app, the system
  (notification, lock screen, Bluetooth), Android Auto, the car’s media center,
  Google Assistant, and the watches and remote controls you gave notification
  access. Other apps cannot browse the library or read the history. What any
  app can do, as with every Android music app, is send Rymembra a media key —
  play, pause, next, previous, stop — or ask it to play something by name
  through the system’s “play from search”: the session cannot tell such a key
  from a headset’s, and a secret token would break the real Bluetooth and car
  controls. It moves what plays and nothing else: it cannot read the library or
  the history, and cannot change a setting.
- **The page gets no camera, microphone or location**: the WebView refuses
  those permissions and has content access, geolocation and windows opened by
  scripts turned off, and the system WebView is opted out of usage metrics.
- **“Save” takes only the document Rymembra wrote**, the file provider shares
  two cache folders instead of the whole storage, the activity has an empty
  task affinity (StrandHogg on Android 8–10), and an unreadable intent extra
  no longer crashes the app.

- **Android.** The background service is not exported and has the new
  `FOREGROUND_SERVICE_CONNECTED_DEVICE` permission. The media-button receiver
  is exported, because the system sends the key, but disabled by default: it is
  enabled only while “Stay active in the background” is on, and it starts
  nothing when the core is not running. The receiver that restarts the service
  at power-on and after an update listens to `BOOT_COMPLETED` — after the first
  unlock, never the locked-boot broadcast — and to `MY_PACKAGE_REPLACED`, which
  the system sends only to the app it has just replaced; it is not exported,
  not direct-boot aware, and starts the service only when “Stay active in the
  background” is on. The Car App Library (`androidx.car.app:app` 1.7.0,
  Apache-2.0) is used only to learn whether the phone is connected to Android
  Auto: it adds two components that are not exported, no permission and a
  query for Android Auto’s connection provider on the same phone. “Start with
  the car” and its observation of the connection never leave the phone, not in
  profiles, not in backups.
- **Covers served to the system.** The Android cover provider’s second root
  holds only the covers of a “Listen together” session, under a name derived
  from a hash of the cover’s access token (never the token itself), removed
  when the session ends. It opens only `lontane/<64 hex>/<2–128 hex>.jpg`
  inside that root, read-only, with the canonical path checked.
- **On the computer the update package is kept in memory, not on disk**, until
  it is installed: the signature is checked when it is downloaded, so a file
  left on disk could not be checked again, and the download stops at 256 MiB
  (the plugin keeps it in memory). The installer is written to a temporary
  folder only at the moment it runs, and only when a person closed Rymembra.
  The Google Play build does not contact GitHub to look for updates and does not
  request the permission to install apps.

**Installer and release.**

- **The installer removes a previous version only if it really is Aether**:
  publisher “Federico Baratti”, name “Aether”, the same folder in its
  uninstall entry and in its product key, with `uninstall.exe` and
  `aether.exe` inside. Until now any program registered as “Aether” was
  uninstalled and its uninstall entry deleted.
- **Updater signing key in a protected environment.** The release job that
  signs updates runs in the `release` environment, so the key can live in
  environment secrets instead of repository secrets readable by any workflow;
  CI builds `cargo-deny` from crates.io instead of downloading an unchecked
  binary, and the website is built by a job that cannot publish.
- **The release is checked against the bytes.** Before it publishes, the
  release workflow verifies the minisign signature of the installer, the one
  inside `latest.json` and the APK’s — BLAKE2b-512 and Ed25519, with Node’s own
  crypto, as the updater does — instead of comparing only the key id and the
  version: a signature that is not the one of the file being published stops the
  release, rather than being discovered by every installed copy.

### Fixed — what the reviews found

What the reviews fixed in what 3.2.0 already had, by area. What they found in
the new parts is described with the feature, above.

**Library, folders and Home.**

- **«Delete from disk» could delete for good a file the dialog had promised to
  the Recycle Bin.** The confirmation was a plain yes, and at execution a share
  slow to answer could leave a local folder with no answer — and so with no
  Recycle Bin. The confirmation now lists the files that go for good and
  carries that exact list; any other file without a Recycle Bin stops
  everything and the dialog asks again. The drive type is read on the volume
  the file is really on (a junction or a folder-mounted USB stick is no longer
  a fixed disk), and the confirmation answers once.
- **Folders.** “Remove from library” and “Delete from disk” refresh the tree,
  its counts and the track panel at once, and the panel no longer stops at the
  first short page. When a deletion cannot happen at all — a single track of a
  CD image — the dialog says so instead of asking. The panel’s track menu
  knows its rows: on the phone “Add to favorites” no longer removes a
  favorite, and cloud tracks get “Open on OneDrive” (or their own service) and
  a disabled “Delete from disk”. Under a folder that is not responding, “Play”
  is disabled with the reason instead of filling the queue with unreachable
  tracks; in a “Listen together” session without the right to the queue it is
  disabled like “Add to queue”.
- **Ejecting a USB stick or a USB disk no longer answers “The device is in
  use” because of Rymembra.** A watched folder on it kept a handle open for as
  long as Rymembra ran, even in the tray. On Windows, when you eject the
  volume, Rymembra now lets go of its folders on that volume — and only
  those — and picks them up again if another program refuses the eject or
  when the volume comes back. A track from the stick that is playing, or a
  scan or an analysis pass reading it, still holds files open, and then
  Windows still answers that the device is in use.
- **Scanning and analysis no longer download “online-only” files.** In a
  folder kept by the OneDrive, Dropbox or Google Drive app on your PC with
  its files on demand, a file that exists only as a placeholder was opened to
  read its tags or to be measured, which made the app download it: a whole
  library, over a metered connection. A scan — by hand, by folder watching or
  after a download — and the analysis no longer read such a file. The scan
  counts them (“N online-only files not downloaded”), does not flag them as
  unreadable or remember them, so the next scan reads them once they are on
  the PC, and a folder holding some removes no track in that pass, since the
  file may be a track that was moved. The analysis skips them and measures
  them when they are there. Playing a track still downloads it.
- **The first scan shows itself**: library counts, the Home and the welcome
  screen’s “Listen” update while the folder is being read, instead of staying
  at zero until the end, and a folder picked by hand on the first-run screen
  no longer says “0 tracks”. A window reloaded while a scan was finishing no
  longer stays on “scanning”.
- **A file that changes at the same path is measured again** — a re-ripped CD,
  a remaster, a download measured halfway: its loudness and fingerprint no
  longer stay those of the old file for good (“Re-read all tags” does not
  trigger this). A scan no longer writes a track back with the file and tags
  it had planned on if another change moved that track or reused its number in
  the meantime: the track is skipped, and the next scan looks at it again.
- **Albums and tracks.** A compilation with no album artist shows “Various
  artists”, not the guest with the shortest name. The album grid sorts like
  Artists: accents and a leading article are ignored
  (“Édith Piaf” under E, “The Beatles” under B), and a leading “I” is an
  article only in Italian names — “I Cani” under C, “I Prevail” under I. The
  Tracks list sorts the same way, by title and by shelf order (artist, album,
  disc, track): “È sera” and “Ça plane
  pour moi” no longer come after Z, at the same speed as before (this needed
  migration 042, see Database). Smart playlists ordered by shelf follow that
  order, and “recently added” ones keep disc order on ties. A tag year of
  “0000” is no year: no “0” under the cover, and the album no longer sorts
  first.
- **On first launch “Play” no longer plays the library backwards**: tracks
  added in the same instant keep album, disc and track order in “Recently
  added” and in the Tracks view.
- **The Monday collections fill an empty week**: one that came out empty is
  made again when a listening history or the sound analysis arrives, “Rescued”
  no longer repeats tracks from the last four weeks, and collections made
  while the clock was set ahead are removed instead of hiding tracks for
  years. The Home renews them at local midnight on Monday and when the window
  comes back; “You haven’t played these in a while” leaves out tracks added in
  the last 30 days; a Home that fails to load says so, with “Try again”,
  instead of an endless skeleton.
- A file whose tags cannot be read is no longer offered “Try again”.
- **Files too small to be tracks are counted.** Audio files under 32 KB —
  empty, truncated, half downloaded — were skipped by a scan without a word;
  Settings › Folders and scanning now says “N skipped: too small to be
  tracks”, and the log counts them.
- After a USB drive is ejected, its folders are no longer walked every five
  minutes: their absence is noted once when they go and once when they come
  back.
- The big cover placeholder — side column, an album on the phone, “Now
  playing” on the phone — is centered again, and a cover that is still loading
  shows its frame instead of a hole (it no longer fades in).

**Playlists, the queue and selection.**

- **Removing or moving a row of a playlist or of the queue carries the track
  you saw in it**: a double click on × removed two tracks, and a list that had
  changed underneath lost the wrong one. A double click on a row’s buttons no
  longer starts playback, and dragging a row moves the row that was picked up,
  even if the playlist changed during the drag.
- **Smart playlists.** The rule editor no longer offers “Save” before an
  existing playlist’s rules have loaded, or after reading them failed: saving
  then wiped the rules, and the playlist took the whole library on every
  synced device. “Save” stays off until at least one condition is complete,
  and a smart playlist without a valid condition is refused. The editor’s
  count is exact beyond 5,000 tracks and says how many fit, with a note on the
  5,000-track cap. A missing year, rating or duration no longer counts as 0:
  “Year less than 1980” no longer takes every track without a year — “is
  empty” finds those — and a rule saved as “Rating equals 0” matches nothing.
- **The queue.** Holding Alt+↓ keeps moving the same track, and a pending move
  no longer pulls the focus into the queue later. Rows still loading show a
  placeholder instead of “track no longer in library · id 12345”; tracks that
  left the library are removed from the queue (outside a “Listen together”
  session), and a failed read is retried. The tracks that leave it through
  the “Remove” you confirm after a scan, and through folder watching, leave
  the queue too, without stopping the one that is playing. Screen readers
  hear each row’s real position in the whole queue.
- **Reordering without dragging.** Queue rows and the rows of a manual
  playlist have “Move up”, “Move down” and “Move to top” in their menu (right
  click, or ⋮ on the phone); in the queue “to top” means right after the
  playing track.
- **Selection.** A Shift-click range that straddles a list refresh, or crosses
  a page that failed to load, is dropped instead of mixing old and new rows or
  leaving a hole; after a scan has moved the rows, an anchor that moved acts
  like a plain click; in the Folders tree, Shift-click after expanding a
  folder above the anchor starts from the row clicked. Clicking the heart, the
  stars or × no longer closes or changes a multiple selection, and Shift+↑/↓
  extends the selection from the keyboard in track lists too.
- Scrolling away from the focused row of the queue or of the Folders tree no
  longer drops the keyboard focus, and the playlist menu says “Delete…”, since
  it asks first.
- Importing a very large playlist file no longer holds the library for
  seconds: the matching runs outside the lock, which is taken only to read the
  indexes and to write.

**Playback.**

- **Changing what plays next in the last seconds of a track** (Play next,
  removing or moving the next track, shuffle, repeat, the end-of-track timer)
  no longer plays the old next track and skips the one the queue shows: the
  engine withdraws the next track it had already started, at the cost of a
  ~12 ms gap in that case only. A seek in those seconds is no longer dropped.
- When the next track can no longer be withdrawn — a change in the last
  fraction of a second — the queue shows the track that is actually playing,
  and that track no longer plays a second time. A “Play next” in the last
  seconds of a track, with a next track slow to open (a stream, a cloud file,
  a network share), no longer stops playback: the track starts as soon as it
  opens.
- **Loudness measurement really stops** at its deadline or when music starts,
  instead of decoding on in the background; an offline network folder no
  longer stops the analysis of the whole library, and a track on a slow share
  is retried after a day. Long digital silence no longer leaves the equalizer
  in denormal numbers.
- **A pause is never lost.** One pressed while the audio output was reopening
  by itself — headphones sending “pause” as they disconnect — stays a pause,
  and on the phone unplugged headphones no longer make the track resume from
  the speaker. Pause from the media keys, the tray, the taskbar thumbnail or
  the phone’s notification no longer waits behind a slow “Next”. The threads
  that run those gestures, and Android Auto’s, survive a crash in one gesture;
  without them a key press is dropped and logged instead of running on the
  system’s or the window’s thread.
- **A network drop mid-song.** On the phone a catalog, cloud or other-device
  track that loses the network now stops with “Retry” at the same point,
  instead of being reported as a damaged file and skipped. “Retry” continues
  the same listen, so a long track is no longer counted and scrobbled twice,
  and a cloud track interrupted says it comes from the network, not that a
  network folder is unreachable.
- The “resume where you left off” mark is reset at the end of the queue even
  after a failed output reopen, and the periodic mark can no longer overwrite
  it once the queue has ended.
- Deleting the playing track from disk, or confirming held removals, no longer
  hides the player bar or shows the Windows media card as “stopped” while the
  music plays on.
- When the audio engine cannot start, the notice says what to check — an
  active sound card, or on the phone a free audio output — instead of a
  technical cause in Italian.
- **A slow audio output no longer holds the window up.** Opening the output
  used to happen before the window existed: Bluetooth headphones still
  connecting or a USB DAC restarting could delay it by up to 20 seconds, and
  on the phone risk an “app not responding”. The output now opens in the
  background, with yesterday’s queue put back as before; if it cannot open,
  the error band says so.
- A pause pressed while a track is still opening — a sleeping network drive, a stream —
  takes effect at once instead of waiting for the opening, and the track no longer
  starts playing after you paused it.
- “Save curve” in the equalizer saves the curve you see, even while a slider is
  still moving.

**Listen together.**

- **A follower stops as soon as the host pauses**, even during a scheduled
  start, a resync or a correction, and without a clock estimate; a track that
  finishes opening after the pause is delivered paused. A network that gets
  faster no longer throws away the estimate of the host’s clock.
- **“In sync” means in sync**: the host’s track loaded at the host’s position,
  and a clock estimate within 5 ms. After 30 seconds of exchanges over the
  round-trip limit the panel says “The network is too slow to follow the
  session”.
- A track a follower cannot open is retried with a growing delay, from half a
  second up to eight, instead of ten times a second.
- **Pairing.** “Cancel” while waiting for the code cancels at once, without
  “the codes did not match” and without counting an attempt. A pairing
  confirmed on both PCs while the library is busy is retried instead of half
  saved, and the other PC is not told it is no longer recognized; pairing
  again keeps the name chosen here. The host sees each member with the name it
  chose for it and, in parentheses, the name the member’s PC declares.
- When two members press Next together, the second gets a short notice instead
  of a red error banner; a follower’s clicks in the queue act on the track the
  row showed, even if the host changed the queue a moment before; “Invite”
  keeps the keyboard focus after being pressed.

**Imports, profiles and backup.**

- **Importing a profile only adds.** It no longer deletes playlists, switches
  off watched folders, removes likes or clears ratings, and dates from the
  future are clamped to the import. In a playlist both libraries share it only
  appends the tracks missing here: it no longer removes or reorders tracks
  there, nor turns the playlist into a smart one.
- **Out-of-range values from sync, profiles and the Drive backup** — a rating
  above 5, huge play counts, future timestamps, an extreme playlist position —
  are brought back into range: they no longer stop every sync pass, overflow
  the totals or freeze edits made elsewhere, and a synced playlist with a
  future date no longer keeps its tracks from syncing.
- **A Drive restore made before the music is scanned** no longer leaves
  playlists incomplete for good, or uploads the incomplete copy over the full
  one: restoring again after the scan completes them, and the plan says so.
  Restoring a playlist, or replacing one in an import, also drops the places
  held for its old tracks, so a track that comes back no longer returns to it.
- **The Drive backup settles.** Two PCs with different versions of the same
  skin or draft, different watched folders or different active skins no longer
  rewrite it at every pass: the newest version wins, each device keeps its own
  active skin, and duplicate copies on Drive are removed. Removed watched
  folders, uninstalled skins and deleted drafts leave the backup and are no
  longer offered by a restore.
- A skin made active by an imported profile goes through the same review as an
  installed `.ryskin`; if it fails, it stays installed but is not worn, and
  the plan says so. After the import the notice counts what reached the
  library (history, playlists…) too, not only settings, and its undo button is
  “Restore the previous settings”, with a note on what stays.
- “No backup on Drive” explains that the backup belongs to the Google app that
  made it; after a restore retried because the Google token expired, the
  summary counts every skin and draft restored; with sync on Drive, the
  backup’s library file is no longer read as a device named “libreria”;
  remapping a profile’s folders recognizes an already scanned file whose path
  differs only in the case of a non-ASCII letter (É/é) instead of adding it
  twice.
- **Re-importing the old 1.0 database** no longer empties a playlist it
  brought before, turns a manual playlist into an automatic one or drops an
  automatic one’s rules: it only adds the tracks the playlist lacks, so tracks
  found after a new scan arrive and what you added stays. Automatic playlists
  without any condition are left out and listed.
- **Spotify archive.** Re-importing it no longer puts back the hearts you
  removed in Rymembra, and the plan says how many stay off; the plan also
  lists the playlists that go in beside yours and the ones imported before
  that will be rewritten. After a failed plan the numbers of the previous
  choice no longer stay on screen with “Import” on; “Tracks found” counts each
  track once; audiobook chapters are counted with podcasts, not as unreadable
  rows. The studio version of a track is no longer swapped for the only live
  or acoustic one in your library, and titles like “Act II - The Deliverance”
  or artists like “Little Feat” are no longer cut at a word that merely
  contains “live” or “feat”.
- Playlist files: the plan is made again for the name you type, “Import” waits
  until it matches, and the warning names the playlist that would really be
  replaced. Re-importing a playlist removes from the download queue the tracks
  its source no longer has and that were not downloaded yet; nothing leaves
  the library.
- A track you only listened to from Explore — a stream, no file — no longer
  counts as already in the library when you import: it is queued for download,
  or listed under “To buy”, and plays from the playlist meanwhile.
- A history row with an impossible year is skipped like any malformed row,
  instead of crashing the import or dating a play thousands of years ahead.
  Sending the history to ListenBrainz again no longer resends what that
  account already has: only listens added since are queued.
- Errors in the import dialogs are announced to screen readers, and while a
  Spotify archive is being written the window’s × closes the window instead of
  doing nothing. Importing from a link, the button says “Importing…” only
  while it writes, “Reading…” while the link is read again and “Calculating…”
  while the plan is recomputed.
- **Reading a profile into a new library applies all of it.** On a library
  that had no identity yet (a reinstall, a second computer), the safety copy
  taken just before the import gave it one, so the import saw “another
  library” and dropped play counts, ratings, favorites, history and playlists
  while reporting only “3 settings applied”. If the library part of a profile
  is ever refused, the result now says so.
- **A profile read before the music is scanned says what it can’t attach
  yet** — play counts, ratings, favorites, history, corrections and playlist
  entries for tracks the library doesn’t have — before you apply it. Scan,
  read the same file again, and it completes what was left: playlists get
  their tracks in the profile’s order, once, and nothing is counted twice.
  The release notes now say to scan first, and no longer list “resume
  positions” among what a profile carries.
- On the phone, the plan of a profile no longer runs off the right edge: the
  folder field and the track count are whole, and long paths wrap.
- **With device sync on, a playlist no longer loses tracks that another device
  doesn’t have.** An entry for a track missing on one device — a phone with
  only part of the computer’s music, a file deleted or moved out of the
  watched folders — was taken as removed there, and the removal reached every
  device. It now stays in the playlist everywhere else and comes back in its
  place when the file arrives. Renaming a playlist, or deleting it and
  creating one with the same name before the next sync (and undoing a delete),
  no longer drops those entries, and neither does a playlist deleted on one
  device and recreated or edited on another; a removal made on another device
  while a file was missing no longer comes back when the file returns (an
  external drive reconnected); a profile read before the music is scanned
  keeps each playlist whole, with the identities it came with, and reading a
  newer profile of the same playlist no longer adds a track twice after the
  next sync. Removing a track from a playlist still syncs as before. A PC
  left on 3.2.0 still does what it did (see Known limits).

**Explore, catalogs and metadata.**

- **Catalog downloads keep their license.** Tracks imported from a link and
  “Keep a copy” from Explore are downloaded with the license and permission
  read from the catalog at download time; the attribution is written into the
  file’s tags, in English (“Public Domain”, “Non-commercial distribution”, “CC
  BY-SA”), and “Now playing” shows the license of such a file (its source page
  stays in the tags). Items in the Archive’s `stream_only` collection,
  restrictions in unexpected forms, 78 rpm records without an explicit
  license, unknown license links and Audius tracks without explicit permission
  are listen-only, and “listen, do not copy” shows on tracks a catalog has but
  does not let you keep. A canceled search or a catalog that is down no longer
  marks a track “not available anywhere”.
- **A download takes a catalog file only when its title and artist match the
  wanted track.** A different number is not a typo — “Sunrise, Pt. 2” is not
  “Pt. 1”, “Symphony No. 10” not “No. 1”, “Class of 1999” not “Class of 1984”
  — and among the matches the exact title comes before the duration. One piece
  of an artist’s name is not the artist: an uploader named “Simon” is not
  Simon & Garfunkel, nor “DJ X feat. Radiohead” Radiohead; “&” and “and”
  match, and “Bach, Johann Sebastian” is “Johann Sebastian Bach”. “Accept
  different recordings” admits a live or a reissue by the same artist, never
  someone else’s cover.
- When an Audius artist turns downloads off after you imported a link, or the
  file is gone, the queue searches the other catalogs before putting the track
  on the list to buy. “Keep a copy” after “Listen” replaces the streamed entry
  with the downloaded file, keeping its heart, rating, plays and playlist
  places, instead of showing the track twice.
- The download queue’s state is read again if it fails at startup; the queue
  no longer shows as running after it has finished, and a finished queue says
  “done” with a full bar instead of “paused · 0 left”.
- Explore: “Listen” and “Add to queue” on a result removed from the library in
  the meantime add it back instead of doing nothing, and screen readers hear
  the outcome of a search (“24 results”, “No results”, “The catalogs aren’t
  responding”).
- Metadata: “Song (Live …)”, “Song (Remix)” and “Song” no longer share, for a
  week, the iTunes or Deezer answer of whichever was looked up first. “Forget
  the enrichment” asks first, and afterwards says how many tracks went back to
  their files’ tags and how many files could not be read (a sleeping NAS,
  say).
- **A streamed Internet Archive or Audius track recovers when its storage
  node stops answering.** The node the first redirect led to is remembered for
  the track, and a node that went down halfway, or an Audius signature that
  expired during a long pause, failed the track for good; now the remembered
  node is forgotten at the first failure that is not a cancel, and the
  original address — which redirects to a live node — is asked once.

**Cloud folders.**

- **WebDAV listings can no longer run forever** on a server that lists an
  ancestor or loops through symbolic links; a cloud folder moved into a chosen
  folder is listed at once instead of staying empty, and a crash right after
  the move no longer leaves it empty until the next full listing: the
  account’s folders are marked incomplete in the same transaction that records
  the change, and complete again only with the new cursor, so after a crash
  the next pass lists them in full.
- On the first start, a cloud folder whose tracks are still arriving no
  longer says that Rymembra found no tracks.
- **A reassembly interrupted at the wrong moment could serve the wrong
  bytes.** The in-order copy was renamed over the old file and the index
  written after: a crash in between left the index of the out-of-order
  pieces on top of the in-order file, and after a restart the cache served
  bytes from one point of the track in place of another. The old index is
  now deleted first; a crash in between leaves a file no index names, which
  the next start throws away.
- **A file changed on the service while its copy is being made is no longer
  stored as a mix of two versions.** WebDAV sends `If-Match` with the file’s
  strong ETag, and a `412` becomes `cloud.fileChanged`; Dropbox compares the
  `content_hash` and `rev` it knew and then asks for the link tied to
  `rev:<rev>`, so a track takes two `get_temporary_link` requests. Playback
  then stops with “The file changed on the service while it was playing…”, and
  the library picks the new version up at the next check. OneDrive and Google
  Drive requests are not tied to a version yet.
- **Two Rymembra processes on the same data folder no longer delete each
  other’s cloud cache.** A lock on the cache folder (the `blocco` file) goes
  to the first; the second runs with the cache off, leaves its files alone,
  and says so in the log. Cache indexes written by 3.2.0 are discarded once,
  with their copy, so a copy that a 3.2.0 crash had mixed is downloaded again.
- **A WebDAV server that ignores `Range` no longer costs shifted bytes or
  whole downloads.** A read-ahead cut short by a seek left the in-order read
  behind by the bytes it had already taken, so the next piece arrived
  shifted — and was cached that way; every block is now counted as it
  arrives. Reading a file’s tags there no longer reads and throws away whole
  files to reach the end: a jump of more than 8 MiB is refused
  (`cloud.rangeUnsupported`), so the trailing ID3v1 or APE tag of a large
  file is skipped.
- **A `206` answer that starts at another byte than the one asked for is
  refused** (`download.badResponse`), and a file whose size the service does
  not declare — a WebDAV server without `getcontentlength`, a OneDrive item
  without `size` — is no longer taken for an empty one.
- **A server certificate the system does not recognize says so.** A home NAS
  with its factory certificate is still refused, and now the message says why
  (`net.untrustedCertificate`) and the way out: a recognized certificate
  (Let’s Encrypt, or your NAS maker’s service), or adding the NAS as a
  network folder instead.
- **“Reconnect” with another account is refused**, naming both accounts
  (“You signed in as … not as …: nothing was changed”). Cancelling a cloud
  connection no longer saves the account or its password, and a new account
  cancelled midway takes its password back out of the keychain.

**Skins.**

- **Installing a skin with the id of another one asks first**, showing both,
  and replaces only the skin the question showed; the last three versions it
  replaced are kept aside to put back, and uninstalling removes them. “Put it
  back” can no longer swap twice on a double click, the question opened twice
  in a row for the same file always answers, and replacing the skin you wear
  and answering “Not now” to its review no longer puts the rejected version on
  at the next start.
- **Neon and Vinile**: the full-screen “Now playing” has its background again
  — a one-radius elliptical gradient compiled to invalid CSS, and the page
  underneath showed through.
- **A valid skin can no longer break the window.** The frame sizes (sidebar,
  player height and gap, content margin) have bounds, and the layout budget
  counts “hug” zones made of fixed widgets and the sidebar at the skin’s own
  width, so a skin can no longer push the player off screen or squeeze the
  page to nothing. Effect parameters (corner cut, background blur, grid cell,
  stripes…) have the bounds of the Studio’s sliders, and pattern, palette and
  curve names that would overwrite each other in the stylesheet are refused.
- **The review before you wear a skin asks about more**: an essential part
  (frame, page, navigation, player controls, full screen, window controls,
  dialogs) that is transparent or clipped, a focus ring 0 px wide, a required
  text color missing, a part that flashes by scaling to zero, clipping shut or
  moving away. Contrast is measured on what the window shows.
- In the light themes of Plain and Vinile, danger, warning and success text on
  its tinted background reads at 4.8:1 or more, and progress bars follow the
  skin’s colors instead of Plain’s cyan.
- *Settings › Appearance*: hovering a skin card previews it only with a mouse,
  and the preview is cleared when you leave the page; screen readers hear
  which skin is worn and who made the others; Plain’s description no longer
  calls it dark.

**Skin Studio.**

- The “+” next to a trigger creates the animation and assigns it in one step;
  the assignment no longer erased the animation it had just created.
- “Throw the draft away” asks first, and sets the files added in the Studio
  and the chat conversation aside in a “Before throwing the draft away”
  snapshot, which brings them back.
- Code typed in a part’s Code tab is applied when you leave the field or
  switch part, tab or theme; code that isn’t valid JSON is kept until you come
  back, and leaving the Studio asks first. Closing Rymembra waits for the
  Studio to save your last edits — with the title bar’s ×, and also with
  Alt+F4, the taskbar’s “Close window” and “Quit” in the tray — for a few
  seconds at most if the page does not answer. Without the Studio open
  nothing waits.
- Choosing or creating another skin during “Try on the app” ends the trial
  with a notice, and “Open in the Studio” on another skin really opens it.
  Double clicks on “Try on the app”, “Save and use”, “Export” and “Keep it” no
  longer run the action twice.
- A draft that names a file its package does not contain is marked broken,
  listed under Problems and sent back to the assistant; “Add a layer” stops at
  the format’s limit (4 backgrounds, 3 on `::before` and `::after`).
- The names and descriptions of parts, effect parameters and ready-made
  animations, two tooltips, the code editor’s search panel, validation errors
  and warnings, and the reasons the chat rejected parts of a reply follow the
  interface language; two token descriptions no longer name skins that do not
  exist. The inspector of dialogs notes that consent dialogs cannot be
  customized, and in Italian the chat’s “Agent” mode is «Assistente».
- Shortcuts no longer fire while a dialog is open, single-letter shortcuts can
  be turned off, and leaving the Studio returns the focus where it was. The
  canvas no longer redraws the whole preview at every validation when the
  layout has not changed, and its Folders page no longer probes your real
  drives or reads your saved panel state.
- **The assistant’s requests have limits, and its errors say what is wrong.**
  Every request carries a `max_tokens` ceiling: 4096, or what the profile’s
  “Longest reply, in tokens” says (64 to 262,144; a value outside is refused,
  not trimmed). A reply stops at 4 MiB of text, or at 64 MiB read from the
  network, and keeps what has arrived, but a half-finished block of changes is
  not applied; a service that goes quiet for two minutes after it began
  answering ends the turn as a timeout, and an endpoint that sends one huge
  line is rejected at once — before, the only limit was ten minutes. A stream
  cut off midway is reported as a timeout, not as “the server replied with an
  error”. A custom profile whose service wants `max_completion_tokens`
  (OpenAI’s reasoning models) keeps working: the request is repeated once
  under that name. And the errors name the cause — a missing key, a key
  written for another address, an incomplete profile, the limit of 16
  profiles — instead of “No model is configured”.
- **Drafts that travel.** A Studio draft arriving from a profile or from Drive
  with a manifest over 512 KiB (`MAX_MANIFEST_BYTES`, the cap a skin package
  already had) is not written, and the restore says so; and a draft whose id
  is a Windows device name (`aux`, `con`…) no longer drops out of the backup:
  it is listed, and read from its verbatim path.
- Studio: text typed into a field and not yet confirmed — name, author,
  description, id, a rename, a JSON value, a hex color — now reaches the draft
  when you close the window or save.

**Settings.**

- *Folders and scanning* checks the watched folders when its tab opens and
  marks one that is not responding (“Not responding”). The red
  “This track’s file cannot be reached” banner, born when a folder was
  unplugged, now goes away by itself once every folder responds again — after
  “Re-check” on the Folders page, or after that tab’s own check.
- If the lyrics status cannot be read, its card says so with “Try again”
  instead of leaving “Fill the library” off for good. The import card shows
  why “Accept different recordings” did not change, and no longer shows it on
  before its state is known.
- Buttons that start work — Scan, Clean, Empty, Save now, Restore, Disconnect,
  Sync now, Forget the enrichment — keep the keyboard focus while they work.
- WebDAV: while it is trying to sign in, the dialog cannot be closed or
  switched to another tab, so a canceled attempt can no longer save the
  account.
- Equalizer: closing the panel right after moving a slider no longer loses the
  last curve; on a phone the band labels are short (“31”, “1k”) and no longer
  overlap. Its fields, and those of Scrobbling and AI Models, have accessible
  names; band sliders are named after their band, and their value is spoken
  once, localized.
- AI Models: deleting the profile open in the form clears the form. Last.fm’s
  “Use these credentials” is off while the fields are empty.
- Lyrics editor: once every tap is done, Space and Enter on a focused button
  press that button (Save, Back, ±10), and the focus moves to “Straighten”.
- Keyboard shortcuts: the button that removes a key says which key and from
  which command, “Assign” announces when it is listening, and refusals and
  clashes are announced. The rows no longer look like the “/” key of the
  search field.
- Before the Microsoft form, Rymembra says that registering your own app for
  OneDrive needs an Azure account (usually verified with a card) or a work or
  school account.
- The ReplayGain, track or album level and spectrum quality choices have a
  visible label; the index entries match the card titles (“Devices”, “Import
  from a service”), and “Motion and access” opens on its own card. Icons no
  longer contradict what they do: closing and background behavior no longer
  uses the “remove” cross, playback cards have distinct icons, and Explore no
  longer uses the “opens the browser” arrow.
- Texts: no “or drop it here” on the phone and no leading space in the Google
  Drive note; restore and Spotify archive texts no longer say “1 skins and 1
  drafts” or “1 duplicates”, nor the Italian ones «1 brani» or «1 aggiunti».
- The cards of Settings have a maximum width, so on a wide screen a switch no
  longer sits a thousand pixels from its label.

**The window, keyboard and screen readers.**

- **Dialogs.** The window’s minimize, maximize and close buttons keep working
  while a dialog is open; with a dialog on top, × first closes it, as a “no”,
  except on the first-run screen. Confirmations answer once, the context menu
  closes when a dialog opens on its own, and files dropped on the window while
  a dialog is open do nothing, with a notice that says so. “Now playing”
  closes when the queue is cleared.
- **After a reload** (“Reload” on the error screen), lyrics for the next track
  are no longer asked of LRCLIB with the lyrics panel closed, and the
  spectrum’s audio tap and a pairing QR code no longer stay active out of
  sight. The log records the code and message of an unhandled failure in the
  window instead of “[object Object]”.
- **Screen readers.** Live announcements are no longer silenced while a dialog
  is open; the track that starts playing is announced, automatic advances
  included, and so are retryable warnings and “sound moved to another output”.
  The first-run screen, the phone’s menu sheet, the guided tour, the
  equalizer panel and the “Listen together” panel of the player bar make the
  rest of the app inert; the content area is a main landmark, and on a computer
  a “Skip to content” button — the window’s first control, shown only while it
  has the focus — moves the focus to it, past the whole navigation; opening an
  album or an artist moves the focus to its title, and closing it returns the
  focus to the card.
- **Notices and error banners no longer push the page down.** On a computer
  they float in the stack at the bottom right, above the player, on a solid
  background; there is one copy at a time (full screen, the first-run screen
  and the Studio show their own), and on the first-run screen they sit at the
  top, under the title bar, so the buttons no longer move while you reach for
  them. The phone is as it was. Jumping to a far row of a list no longer
  leaves it under the sticky notices, the rows of the queue that are still
  loading show placeholders of the right height, and “Re-check” on the Folders
  page no longer sits glued to its text.
- On the guided tour’s “Full screen” step the bubble no longer covers the
  lyrics and spectrum buttons it describes: it tries the top center, then the
  top corners, then the bottom, and takes the first place that leaves them
  free.
- **Buttons.** The heart and mute buttons have a fixed name with their pressed
  state, and every column header of a track list has a name. Transport buttons
  disabled in a session stay focusable and say why, and buttons and switches
  disabled that way now look disabled and no longer light up under the
  pointer.
- The last rows of a list and the keyboard focus are no longer hidden behind
  the player or the selection bar, and the rating stars and the expand arrows
  of the Folders tree are larger targets (24 px).
- Export no longer proposes a backslash in the file name; AltGr, dead keys and
  lock keys can no longer be assigned as shortcuts; English dates and times
  follow the system region when the language matches.
- **Windows contrast themes**: the open destination, the selected tab,
  selected rows, pressed toggles (shuffle, repeat, queue, lyrics, spectrum),
  the active lyric line, the confidence ticks of an import and the Studio’s
  selected items use the system highlight colors, and their labels no longer
  vanish into a solid box. Search fields show a focus ring around the whole
  field; skin previews and the Studio’s color swatches keep their colors.
- **Contrast.** The “Now playing” header over the blurred cover (side column,
  full screen, phone) stays readable with very light or very dark covers.
  Small labels — counts on the active destination and tabs, an offline folder,
  a disconnected output, the spectrum bar selector, inherited values in the
  Studio — are no longer faded below readable contrast. In full screen with
  the spectrum on and a light theme, the playback controls get a light halo
  over the bars. The missing tracks of an import report are listed one per
  line again.
- **Alt on its own no longer freezes the window.** Pressing Alt (or F10) by
  itself sent the frameless window into an invisible system menu that
  swallowed the next key and, while Rymembra was starting, could leave the
  window black and unresponsive; Alt+Space still opens the system menu.
- **A minimized window stops drawing.** A frameless window reports a 144×19
  area when minimized, which was taken for a visible window, so animations and
  the spectrum kept drawing at 60 frames per second behind the taskbar.
- Screen readers: the queue list no longer contains an invalid placeholder
  item, and each track row’s play button says the row number it shows
  (“3, Play …”), as WCAG 2.5.3 asks; so does “Put it back” after a skin is
  replaced or left with Shift (“Put it back: “Neon””).

**Responsiveness.**

- **Nothing that waits for a slow disk or a busy library holds up the window
  any more**, nor other commands: opening a Spotify archive or a playlist
  file, exporting a playlist, installing a skin, adding a file to the Studio
  or exporting from it, the Metadata and Drive backup cards, import reports,
  the Lyrics card and the lyrics editor, and the spectrum, technical data,
  normalization and equalizer preset settings. Some of these froze the window
  for seconds during a scan. With the library busy, a burst of gestures no
  longer leaves the window, the Windows media card and the tray minutes
  behind.
- **Less work when nothing happens.** The decoding thread no longer wakes
  about 250 times a second while paused or with nothing playing: it waits for
  a command. A minimized window stops drawing: while music plays, the page no
  longer repaints, or runs the 3D spectrum, behind the taskbar.
- “Select all” and “Play from here” in large lists read only track ids, from
  the sort index. The metadata cache inside the library is capped at 32 MiB
  and pruned while the app runs, not only at startup. Fingerprint and loudness
  passes leave out the tracks of a network share that is off in a single
  query, instead of reading and skipping them batch by batch under the library
  lock.
- Only the interface language in use is loaded at start, and the other one
  when you pick it: the main script goes from 1.46 MB to 0.90 MB. On the
  phone, the first frame is in the language you chose, not for a moment in
  the phone’s. The window does not redraw on every state of a linked device.
- On the PC an action no longer gives up after four seconds with “The database is busy”:
  it waits and completes.
- Removing a cloud account or adding a cloud folder no longer ties up a background
  worker while a scan holds the library.
- A crash inside a background thread — the device link, the forwarding of listens,
  the downloads, the “now playing” scrobble — no longer switches that feature off
  until you restart the app.
- The player no longer sends the whole queue with every state update: with 50,000
  tracks that was 289 KB each time, and 8 MB a second while holding the seek arrow.
  The queue goes to the window only when it changes.

**Updates and the library’s data.**

- **A library that does not open no longer leaves an empty window** — an
  update stopped partway, a database written by a newer version, a damaged
  file. Rymembra uses the built-in skin, the error band says what happened,
  and for database errors it offers “Open the data folder”, where the copy
  from before the update sits next to `rymembra.db`.
- **Going back to the copy from before an update no longer spoils it.**
  Rymembra closed without folding its journal back into the database, so
  `rymembra.db-wal` stayed full, and a copy put in place of `rymembra.db` as
  the README said took that journal as its own and came back as the new
  schema, or malformed. A clean exit now leaves the journal empty, also when
  it happens with a track playing, and
  *Settings › Library and data* has “Go back to the copy from before the
  update” (see Database).
- The message for a database update that stopped partway no longer says the
  previous database is intact — after a step already applied the previous
  version cannot open the file — and, like the one for a database from a newer
  version, it names the copy made before the update and the action that puts
  it back. The damaged-database notice says to delete `rymembra.db-wal` and
  `rymembra.db-shm` before putting the copy in place; on the phone, where the
  data folder is private, it says to export the profile, reinstall and import
  it.
- Moving the data from Aether: when a stray journal or a half-moved database
  holds one of the names Aether’s database needs in the new folder, Rymembra
  stops with a dialog naming the files. Before, it opened an empty library and
  never looked at Aether’s folder again.
- **An update whose installer could not start** no longer leaves Rymembra
  running without a window: it says so and closes. `RYMEMBRA_DATI` is read
  once, a relative path is refused, and a refused start leaves its reason in
  `avvio.log`.
- A missing or failing update download (HTTP 404, 429, 5xx) is no longer
  reported as “No internet connection”, and its progress bar is visible again.
  A release the update server cannot find, or one that does not include the
  update, is no longer reported as “the service’s reply does not have the
  expected shape”: the message says the server answered, that the published
  release can’t be found or doesn’t include the update, and that it isn’t your
  connection (`net.releaseMissing`).
  Update notes list the Security sections first, skip “Known limits”, and end
  with “… and N more in the changelog.” in English.
- **An update whose signature doesn’t verify says so**: “The update that was
  downloaded isn’t signed with Rymembra’s key, so it wasn’t installed. Try again
  later, or download Rymembra from the website.” It used to say “Something went
  wrong in a way that wasn’t expected”. On the phone a signature that doesn’t
  read, doesn’t match or covers another version says the same; a failure to
  check at all is still reported as unexpected.

**Words and error messages.**

- **Error messages no longer show a line of Italian under the translated
  sentence** in the English interface. The developer detail stays in the
  diary; the window receives only the sentence of the error code, the few
  values it names, and, for AI providers, what the provider itself wrote.
  Installing a broken `.ryskin` no longer lists the validator’s Italian
  messages under the error (the Studio lists them, translated), and “file
  rejected” says the real limits: PNG, JPEG or WebP up to 4096×4096 pixels,
  WOFF2 fonts, text. An AI profile whose address answers with a redirect says
  to correct the address instead of “the server replied with an error”.
- **Errors say what to do.** “Something went wrong in a way that wasn’t
  expected” no longer points to a detail that was never shown: it says to try
  again, to restart, and where the diary is. “The service replied with an
  error” says what to do, and “The service is temporarily down” no longer
  promises an automatic retry where nothing retries. The damaged-database
  instructions move `rymembra.db`, `-wal` and `-shm` together before copying
  the `.bak`.
- **The diary no longer calls an expected outcome an error.** Codes of
  severity “info” — the audio output still opening at start-up, which showed
  up at every start with a restored queue, “no results”, “canceled” — are
  written as `[esito]`, not `[errore]`.
- **The English interface uses American spelling, curly quotes “ ” and the ’
  apostrophe everywhere**, and no longer has calques such as “Redo the last
  one”.
- **One name for each thing**: “Create a skin…” (not “theme”), “To buy”,
  Windows Credential Manager, “Reachable from the internet”, and “structure” in
  the Studio. Rymembra speaks about itself in the third person, and progress
  lines are action names (“Saving…”, “Searching the catalogs…”).
- The guided tour says “In 14 steps” with the real number; “Open the latest
  version” says it opens GitHub; the migration screen no longer promises a
  copy that can be skipped. Singular slips such as “1 lines added” are gone,
  and texts that said “PC”, “click” or “network folder” have the phone’s
  wording on the phone.
- Native dialogs introduce “Aether” as Rymembra’s previous name, and the
  “installer did not start” dialog says where to download the update. Android
  Auto says “Play all” and “Shuffle”, and the QR scanner says “your other
  device”.
- For whoever builds Rymembra: `npm run check:lingue` now reads the texts, not
  only the keys (placeholders, quotes, spelling, dead keys, quoted labels,
  counters), and `test/segnaposto.test.ts` checks the values every `t()` call
  passes.

**Installer, website and documents.**

- **The license, the third-party notices, the privacy policy, the terms and
  the font license can be read offline.** *Settings › Updates › Documents*
  opens each in a small window from the copy that travels with the app — next
  to the executable, in the installer and in the Store package; in
  `assets/legale/` of the APK — and “Open the latest version on GitHub” opens
  the up-to-date one in the system browser. Where the copy is not
  there, that page opens at once, as before. The font license (SIL OFL), which the notices name without
  reproducing, is the fifth.
- The installer and the uninstaller speak Italian on an Italian Windows and
  English elsewhere, and their messages about Aether say it is Rymembra’s
  previous name.
- The website: the 404 page works both at the domain root and under
  `/Rymembra/`; screen readers announce the docs’ search results and “Link
  copied”; language links have full names; decorative animations stop after a
  few seconds. The issue form asks where Rymembra runs, and explains how to
  get the log on Android and from the Store copy.
- **`PRIVACY.md` was compared with the network requests in the code**, and
  corrected where it differed: the Cover Art Archive redirect to
  `archive.org` and the image hosts of iTunes and Deezer, what MusicBrainz
  receives (titles and track counts, not durations), iTunes paced at 3.1 s
  (not 350 ms), the model list a language-model profile asks for when saved,
  the Google token revoked on disconnect, Drive bytes from
  `*.googleusercontent.com`, the import preview's cover, the update check's
  redirect to GitHub's file host, how often the device link republishes its
  address and what mDNS carries, and the DNS servers it asks.

### Database

Six migrations, schema 38 → 43, all additive, run in one opening of the
library.

- `039_dispositivi` — three tables, none of which travels in a profile, in the
  Drive backup or in sync: `dispositivi` (each linked device: its public key,
  name, platform, sync id, «Listen together» key, last addresses, when it was
  linked and last seen, and whether it was revoked), `dispositivi_ascolti`
  (listens of other devices' tracks made here, waiting to be sent to their
  owner, with a key that makes a repeat harmless) and `dispositivi_ricevuti`
  (the keys of the listens already counted here).
- `040_insieme_indirizzi` — one table, `insieme_indirizzi`: the last
  `ip:port` at which each paired «Listen together» PC answered, by its key.
  It does not travel either.
- `041_indici_musicbrainz` — two partial indexes, on `tracks.mb_recording_id`
  and `artists.mb_artist_id` (`idx_tracks_mb_recording`, `idx_artists_mb`),
  for the rows that have one. Each ListenBrainz neighbor was written with a
  query that read the whole table, inside a transaction holding the library
  lock, so a heart, a rating or a playlist edit made during that pass could
  give up as “busy”. No row changes.
- `042_chiavi_d_ordine` — three columns added at the end of `tracks`
  (`ordine_titolo`, `ordine_artista`, `ordine_album`: the title, artist and
  album without accents or a leading article, the way Artists and Albums
  sort), two indexes shaped like the Tracks orders
  (`idx_tracks_scaffale_per_nome` and `idx_tracks_titolo_per_nome`) and a
  trigger, `chiavi_d_ordine_da_rifare`, that clears the keys when a title,
  artist or album changes. No table is rebuilt and no row changes; the keys
  are written by Rymembra, not by the migration. Every transaction that
  writes tracks fills them before it closes, and the open that migrates fills
  them for the tracks already in the library: 1.7 seconds for 50,000 tracks
  in a debug build, which is the only build it was measured in. The two
  indexes of migration 024 (`idx_tracks_scaffale`, `idx_tracks_titolo`) stay,
  unused, and are still kept up to date at every scan until a later migration
  removes them.
- `043_libreria_unica` — `tracks.copia_di` (no foreign key, so the way back can
  drop it) with a partial index; and four tables: `lontano_cataloghi` (one
  state per device), `lontano_secchi` (the buckets of 500 ids and their
  fingerprints), `lontano_brani` (what a row of another device has more than a
  row of this one, with indexes on the owner’s content key, the cover and,
  partial, on the rows not sent any more) and `dispositivi_posta` (the outbox
  of hearts, ratings and lyric corrections that wait for their owner). A track
  of another device is a `tracks` row with `path = 'lontano://<64 hex>/<id>'`
  and `source = 'lontano'`; its `content_key` stays NULL, on purpose. Nothing
  in it travels in a profile, the Drive backup or sync.
- No other migration: the new settings (`daemon.attivo`, `daemon.auto`,
  `lontano.lasciati`, `ui.trayLabels`, `ui.proposta.sottofondo`,
  `ui.novita.vista`, `ui.window.geometry`, among them) are rows of `settings`
  and stay out of profiles. Start with Windows lives in the registry, not in
  the library.

**The copy.** Before it migrates, Rymembra makes a full copy of the library
beside the database, named after the schema it holds: coming from 3.2.0 it is
`rymembra.db.schema-038.bak`. On a library of 29,000 tracks, tried in Windows
Sandbox, the five steps took 3.7 seconds with the copy included (0.4 for the
copy), while the window says “Updating the library…” and names the copy. It is
skipped when the disk has no room for it,
and then the screen says so. While a chain of steps runs, a row `db.catena_da`
in `settings` records where it started, so that a chain that stopped partway
and is resumed still offers the copy made before the first attempt, not the
copy of the half-updated library; it is removed when the chain ends. A full
disk or a locked database file during a step is reported as such — “The disk is
full…”, “The database is busy…” — instead of “the update stopped partway”. The
sort keys that an interrupted update left empty are rebuilt at the next start,
not only right after an update. On the phone the copy is deleted after the
first successful start of the new version: it could not be restored there,
because Android does not install an older version over a newer one without
uninstalling it, which takes the library along.

**Going back.** 3.2.0 refuses a library at schema 39 or later (`db.versionAhead`)
and, because it cannot say so, shows a black window with no message (see Known
limits). The first way back, on the computer, is “Go back to the copy from
before the update”, in *Settings › Library and data*, **before** installing
3.2.0 again: it sets the current library aside as `rymembra.db.messa-da-parte.bak`,
puts the copy in its place with SQLite’s backup API, renames the copy it used
to `rymembra.db.schema-038.ripristinata.bak` — so that updating again makes a
fresh copy of the library as it is then — and closes Rymembra. The renamed copy
is a full copy of the library: like `messa-da-parte`, it stays until you delete
it.

By hand: quit Rymembra — from its icon next to the clock too — and move
`rymembra.db`, `rymembra.db-wal` and `rymembra.db-shm` aside together: the last
two belong to the new database, and next to the copy SQLite would read them as
the copy’s own and spoil it. Then copy the `.bak` to `rymembra.db` — copy, not
move, so that the `.bak` stays as a fallback — and open 3.2.0, because this
version would update the copy again at once.

Without the copy, going back to 3.2.0 is one block of SQL. **Quit Rymembra, and
switch off sync and the Drive backup on every device first**: 3.2.0, opening a
library that still has sync rows for tracks of other devices, would bury them
with tombstones that reach your other devices. It needs `sqlite3` 3.35 or later
(`DROP COLUMN`). `PRAGMA foreign_keys = ON` goes **outside** a transaction —
inside one SQLite ignores it without a word, and the cascade stays off — and
everything else **inside** `BEGIN; … COMMIT;`, so that a failure halfway rolls
back instead of leaving the library half taken apart with `user_version` still
43:

```sql
PRAGMA foreign_keys = ON;
BEGIN;
DROP TABLE dispositivi_posta; DROP TABLE lontano_brani;
DROP TABLE lontano_secchi; DROP TABLE lontano_cataloghi;
DELETE FROM tracks WHERE path >= 'lontano://' AND path < 'lontano:/0';
DELETE FROM albums WHERE album_key NOT IN (SELECT album_key FROM tracks WHERE album_key IS NOT NULL);
DELETE FROM artists WHERE name NOT IN (SELECT DISTINCT TRIM(COALESCE(NULLIF(TRIM(album_artist), ''), artist)) FROM tracks);
UPDATE libreria_stato SET aggregati = 0;
DROP INDEX idx_tracks_copia_di; ALTER TABLE tracks DROP COLUMN copia_di;
DROP TRIGGER chiavi_d_ordine_da_rifare;
DROP INDEX idx_tracks_titolo_per_nome; DROP INDEX idx_tracks_scaffale_per_nome;
ALTER TABLE tracks DROP COLUMN ordine_album; ALTER TABLE tracks DROP COLUMN ordine_artista;
ALTER TABLE tracks DROP COLUMN ordine_titolo;
DROP INDEX idx_artists_mb; DROP INDEX idx_tracks_mb_recording;
DROP TABLE insieme_indirizzi;
DROP TABLE dispositivi_ricevuti; DROP TABLE dispositivi_ascolti; DROP TABLE dispositivi;
PRAGMA user_version = 38;
COMMIT;
```

It costs the playlist entries and the listening history of the tracks of other
devices, the hearts and stars not yet delivered, the sort keys and the indexes,
and the devices linked over the internet (made again with a QR code) with their
listens not yet delivered; the “Listen together” addresses come back at the
next connection. No track of this device is lost, and the albums and artists
that no track has any more go with the DELETEs. The same recipe is written,
without the transaction, at the top of `043_libreria_unica.sql`: those comments
are frozen with the migration, and this is the one to follow. `DROP COLUMN` rewrites the
tracks table, so on a large library it takes a few seconds and needs room for
a second copy of the table while it works.

### Known limits

See README, «Known limits and planned work». The ones that belong to this
release:

- **A device that has not updated.** A PC left on 3.2.0 cannot link to your
  other devices — the device link is new in this release — so none of its music
  is in your library and none of yours is in its.
  - **Inside a sync group it still does what it always did.** With only part of
    the music, a 3.2.0 PC removes from the playlists the entries of the tracks
    it does not have, and those removals reach the devices that updated: also
    the playlists that hold other devices’ tracks, which a 3.2.0 PC can never
    have. What it already removed does not come back by itself. Update every
    device that syncs together, or use “Forget” on the 3.2.0 PC in the list of
    devices until it is updated: its old state is not lost, and it can be
    accepted again afterwards.
  - **A Google Drive backup shared by a 3.2.0 and a 3.3.0 computer**: 3.2.0
    rewrites the file with only the fields it knows, so folders, skins and
    drafts removed on the 3.3.0 side can come back, and the two computers keep
    re-uploading the file. Update both.
- **3.2.0 over a migrated library.** Opening a library already updated to 3.3.0
  with 3.2.0 shows a black window with no message: 3.2.0 refuses the newer
  database and cannot say so. Nothing is lost and the database is not touched.
  Use “Go back to the copy from before the update” first, then reinstall 3.2.0
  (see Database).
- **Doze and manufacturers.** A foreground service does not exempt an app from
  Doze: with the screen off and the phone still, Android suspends the network of
  apps that are not excluded from battery optimization, so your PCs may not find
  the phone even with “Stay active in the background” on. The setting’s card
  opens Android’s page for it. Some manufacturers close background apps on
  their own, and the Google Play review of the service type is not settled.
  The service restarts after a reboot and after an update of the app, and
  starts the core by itself; the notification says “Rymembra is starting” until
  the core is up, and “Rymembra is resting” only if the core does not start at
  all — the library could not be opened, a full disk for example. Then opening
  the app starts the core again from scratch, and if the problem is still there
  the app shows the library’s error as after any other start, and the
  notification asks you to force stop Rymembra and open it again once you have
  fixed it: a process that is already running does not reopen the library by
  itself. If the core falls over halfway, the notification says the same, and
  the app shows “Rymembra did not start properly” instead of its screens. A
  file that lives in a cloud folder plays only after the app has been opened
  once in that run: the cloud folders start with the app. The battery cost is
  not measured.
- **“Start with the car”** needs Android Auto and is not offered in the Google
  Play build, because Google’s quality rule for media apps in cars (MA-1)
  forbids starting playback without a user action. It has been tried with
  Android Auto’s desktop head unit, not with a real car. A loose cable that
  connects and disconnects makes the music start again each time. On Android
  17 it may not get the audio while Rymembra is in the background: Android
  restricts the audio asked for from the background. After a restart of the
  phone, until you open Rymembra, it does not start at all (the same is
  expected after an update of the app); it did start a couple of minutes after
  the app had been on screen, and it did not start hours later. When it does
  not start, the log says why and ▶ in Rymembra on the car’s screen starts the
  music. If Android Auto resumes by itself the last app you used in the car
  (its own setting) and that app is Rymembra, the music starts anyway.
- **Covers.** A cover from another device is the 320-pixel version until the
  same file is scanned here. Covers from other devices stop being saved at
  256 MiB: after that, new rows keep no picture until room is made. After you
  forget a device its covers stay as unused covers until the next cleanup
  (Settings › Covers and database health, which also runs by itself after a
  scan), which is what makes room. The queue of Android Auto has no covers for a
  “Listen together” voice, which has no row in the library.
- **Greyed-out rows.** Play on a selection or on a whole view that includes
  tracks of a device that is off skips them one by one, with a “was skipped”
  notice each. A copy of the track on this device hidden behind a greyed-out
  row is reachable from “This device”. If the owner’s device is off while a
  copy of the same track exists on another reachable device, it plays; if it
  goes off a moment before Rymembra notices, only the copy on this device is
  tried.
- **Mobile data and the radio.** With “Ask” on a metered network, the radio and
  the smart playlists you start from the app also leave out the tracks that
  exist only on another device, because nobody can be asked while they are
  built; “Yes” brings them back.
- **Linking dialogs.** After accepting two linking requests in a row with the
  keyboard, the focus does not return to the control that had it before the
  dialogs.
- **The log and “Recently added”.** The log’s cap holds for a line that repeats:
  a flood of different lines is not capped by it (the node’s own cap of 20 lines
  a minute for linked devices still holds). Deep pages of “Recently added”, past
  the middle of a library of tens of thousands of songs, cost 40–90 ms, because
  the order among songs added at the same moment follows the disc order and
  needs every earlier song to be read.
- **Playback.** The track boundaries of an MP3 CD image played from another
  device are estimated, as on the cloud: exact only at a constant bitrate. When
  the audio device is lost, a pause still waits for the device to reopen.
  “Next” or “Previous” from outside the app (media keys, tray, notification,
  headset, car) waits for each track it tries: if the next tracks exist only on
  a linked device that does not answer, it can take up to about 80 seconds
  (four tries of about 20 seconds) before it stops on the fourth. In the
  meantime the other keys wait too, except pause, and so do the controls of the
  people listening together.
- **Duplicates, sync and history.** A corrected tag can make a track appear
  twice in a playlist, which loses nothing. A declared quality is checked, not
  proved: an MP3 at 192 kbps passed off as a 44.1 kHz FLAC is not caught.
  Listens you made on a track from another device that move to your copy of it
  — when the device is forgotten, or stops sharing the track — become part of
  your history, and “Send all my history” to a scrobbling service can send
  them again if you never sent it before (the service drops the duplicate).
- **Lyrics from other devices.** The copy of the lyrics that a linked device
  replaced keeps one level: a second replacement of the same track overwrites
  it, and the copy does not follow the track if its key changes. A text saved by
  the timing editor beyond the reader’s limits (16,000 lines, 512 timed words
  in a line, 16 secondary lines per row) is truncated when it is read back.
- **“Download here” and the shared catalog.** The album track list that a
  linked device sees stops at 500 tracks. On Android, “Download here” finds out
  that the disk is full while writing, not before the first byte. The parts
  that an interrupted download left behind are removed when that device
  downloads into the same folder again. A linked device that already mirrored a
  folder you took away from the watched ones drops those tracks at its next
  round, about five minutes later.
- **Updates.** “Install now” after three days is seen only with the window
  open. The update package holds about 16 MB of memory while it waits. On the
  phone a notification is shown only if notifications are already allowed. The
  update manifest (`latest.json`) is read on the computer without a size
  ceiling, because the updater plugin offers none; the installer download has
  one, 256 MiB. The Google Play build has no In-App Update, and it keeps
  `MANAGE_EXTERNAL_STORAGE`, declared to Google for review: Google may not
  allow it for a music player, and without it the app works with the tracks
  only (no `.lrc`, `.cue` or covers next to them, no deleting non-audio
  files).
- **The window on Windows.** Events sent while there is no window are lost (a
  notice that was shown and missed does not come back); a playback error is the
  exception, and is shown when the window opens again. If the tray icon is not
  there — Windows refused it, or its menu labels have not been remembered yet,
  as on a very first start — the X closes the program, as it always did. A
  second launch of Rymembra, or a `rymembra://` link, that arrives while
  Rymembra is quitting (it can take about two seconds) is ignored: open it
  again, since starting a new copy during the quit would put two processes on
  the same library. Choosing “Uninstall” on the installer’s own reinstall page
  leaves the “Start with Windows” entry in place, pointing at a program that is
  no longer there; Windows ignores it.

## [3.2.0] — 2026-10-27

**Folders in the cloud.** A music folder can now live on OneDrive, Google
Drive, Dropbox or any WebDAV server (Nextcloud, ownCloud, pCloud, Koofr,
kDrive…) and sit in the library next to the folders on the disk: same lists,
same albums, same plays and ratings, same «Folders» panel. Nothing is synced to
the disk first. The tracks appear while the service is still listing them, and
they are streamed when you play them. OneDrive, Google Drive and Dropbox are
reached through an app **you** register with Microsoft, Google and Dropbox,
and Rymembra walks you through it: no app is built into Rymembra, for any
service, the Drive backup included. It is a minor and not a patch because a
library with cloud folders, synced to a 3.1.x, shows those folders there as
unreachable: the copy that stays behind has to keep up. It also migrates the
schema, which by the 2.3.1 rule is said in its own section (see Database).

After the date in the heading, and still as 3.2.0, the whole code was read
again and what that review found was fixed in place: see «Fixed — the
whole-code review», and the third migration under Database. A 3.2.0 built
before the review has the same number, and refuses a library the later one
has opened.

### New — folders in the cloud

- **One place to add a folder.** «Add folder…» opens a single dialog for every
  source: «This PC» as before, then each service. A service you have not
  connected yet explains what will happen and connects with one button; if
  you have not registered an app for it yet, the dialog shows the steps first
  (see the next section). OneDrive, Google Drive and Dropbox connect in the
  system browser, and Rymembra asks only to **read** your files. WebDAV takes
  an address, a user and an app password. Then you browse the service's
  folders as you would on the disk and pick one. Several accounts per service
  are fine.
- **Instant, in the order you notice it.**
  - The folder is in the library as soon as the service has said where it is,
    and the first tracks follow the first page of the listing. A large folder
    keeps arriving while you are already listening.
  - Tags are read afterwards, in the background, a few hundred kilobytes per
    track, and the rows fill in. On OneDrive (personal) title, artist, album
    and duration are there from the first second, because the listing carries
    them.
  - A track starts after its first 256 KB; seeking costs one request.
  - A change on the service reaches the library by itself: within seconds on
    Dropbox, which can wait for changes, and within a minute on OneDrive and
    Google Drive. On WebDAV, Nextcloud and ownCloud announce a change in the
    folder's tag, which triggers a new listing; other servers are listed again
    every 30 minutes.
- **The scan takes turns.** Reading the tags of twenty thousand tracks on a
  service takes a while, so it happens in rounds of 200 files. Between rounds,
  the scans of the folders on the disk get their turn. A service that asks
  Rymembra to slow down is obeyed: the round ends early, and nothing is given
  up.
- **A cache of what you listen to.** The tracks you play stay on the disk up to
  a ceiling (200 MB by default, from 200 MB to 10 GB in *Settings → Folders
  and scanning*). The oldest go first, and a replay starts from the disk. It
  can be switched off, and emptied. It is never used for the free catalogs,
  whose terms forbid it.
- **Loudness and similarity without downloading the library.** Rymembra
  measures a cloud track (EBU R128, and the fingerprint behind «Similar
  tracks») from the complete copy that listening left in the cache, right
  after the track ends. It never downloads a track just to measure it. With the
  cache off, cloud tracks use the ReplayGain/R128 tags they carry.
- **Read-only, and it says so.** A cloud track cannot be deleted from Rymembra,
  its tags are not written back, and a `.lrc` is never written next to it.
  Corrections stay in the library, as they always have. «Show in folder» becomes
  «Open on OneDrive» (or Drive, Dropbox, Nextcloud) in the browser. M3U exports
  skip cloud tracks, as they skip catalog tracks.
- **Listen together** works with the host's cloud tracks: the host reads them
  and serves them to the other PCs, checking at every read that the file has
  not changed on the service.
- **Disconnecting** removes the account's secrets, its listing and its cached
  tracks. Its folders stay in the library, dimmed, ready for when you connect
  it again — then they are listed again by themselves — unless you also choose
  to remove them. A folder that arrived with sync from another PC appears the
  same way; after you connect the account here, choose it again in «Add
  folder» (see Known limits).
- **A chosen folder renamed or moved on the service.** On OneDrive and Google
  Drive the library follows it within a minute: its tracks take the new path
  and keep their plays, ratings and playlists, as when a disk changes letter.
  On Dropbox and WebDAV a renamed folder is a new folder: the old one stays in
  the library, dimmed, with its tracks, and says «moved or removed on the
  service: choose it again». The same for a chosen folder deleted on the
  service. In no case does the empty path left behind count as an empty
  folder: nothing is removed from the library because a folder is no longer
  where it was chosen.
- **Accounts, cache and your apps** each have a card in *Settings → Folders
  and scanning*. The «Folders» panel shows a cloud folder with its service's
  name.

### New — your own app at each service

A desktop program cannot keep a secret: whatever is compiled into it, `strings`
finds in half a second. One app shared by every user would put all of them on
the same quota — which anybody could use up by copying its ID out of the
executable — and behind the same publisher, which means the same review: Google
asks for a security assessment before an app can read Drive (`drive.readonly`)
for the public, Dropbox for its approval beyond fifty users, Microsoft for a
verified publisher before a work or school directory accepts the consent. With
an app of your own the quota is yours, you give the consent to yourself, and
nobody can switch it off for everybody else.

- **Nothing is compiled in.** Rymembra carries no client ID for any service.
  The build no longer reads `RYMEMBRA_GOOGLE_CLIENT_ID` and
  `RYMEMBRA_GOOGLE_CLIENT_SECRET` from the environment, nor an
  `oauth.local.toml` (nor the Microsoft and Dropbox counterparts that existed
  for a while during this release's development), and
  `oauth.local.toml.esempio` is gone. The installers published here never
  carried a client; now a build of your own cannot either. `.gitignore` still
  lists `oauth.local.toml`, so one left over from before is not committed by
  mistake.
- **You register the app, and Rymembra shows you how.** The new card «Your
  apps», in *Settings → Folders and scanning*, keeps the apps you registered:
  at Microsoft Entra for OneDrive, in the Dropbox App Console for Dropbox, in
  the Google Cloud Console for the Drive backup and the Google Drive folders.
  For each platform it lists the steps, with the exact return addresses and
  permissions to type, and a button that opens the console in the browser.
  Those addresses and permissions are read from the same constants Rymembra
  uses when it talks to the provider, so the screen cannot say one port while
  the code uses another. The «Add folder» dialog and the backup's section lead
  to the same steps when an app is missing. Then you paste the app's ID — and,
  for Google, its client secret — and Rymembra checks its shape before saving
  it: a GUID for Microsoft, lowercase letters and digits for a Dropbox app key,
  an ID ending in `.apps.googleusercontent.com` for Google. A client secret
  pasted with its quotes around it is refused, instead of failing later at
  the consent.
- **One Google app for both, unless you want two.** By default the same Google
  app serves the backup and the Drive folders, with two separate consents
  (`drive.appdata` for the backup, `drive.readonly` for the music). You can
  register more Google apps and choose which one the backup uses, and which
  one an account connects with. Google revokes an app's consent as a whole,
  not one token: so disconnecting the backup revokes nothing while a Drive
  account uses the same app (the diary says so), and changing the backup's app
  never revokes.
- **Changing an app's ID asks first.** The accounts connected through it gave
  their consent to the old ID, so they show «reconnect»; their folders and
  tracks stay in the library, with their plays and ratings. Putting the old ID
  back brings those accounts back by themselves. Changing only a Google app's
  secret reopens them with the new one, without a reconnection. If the app is
  the backup's, the backup disconnects and asks to be connected again. Removing
  an app leaves its accounts to be reconnected with another one, and their
  folders in place.
- **The backup's private folder on Drive belongs to the app that wrote it.**
  With another Google app the earlier backups may not be visible, nor the
  other PCs in sync through Drive: choosing another app for the backup says
  so before it happens. Use the same app on every PC.
- **Disconnecting the backup no longer deletes the Google client** you typed:
  the app stays in «Your apps», for the next connection and for the Drive
  folders.
- **Coming from 3.1.** If you had typed your Google project's client in the
  backup's settings, migration 037 turns it into the app «Google», already
  bound to the backup: nothing to type again, nothing to reconnect. Its secret
  stays where 3.1 kept it in the keychain until you type it again. A project
  set up for the backup alone has only the `drive.appdata` scope on its consent
  screen: before adding a Drive folder with it, add `drive.readonly` as the
  steps say.

### How the services are reached

- **OneDrive** through Microsoft Graph, with your app registered in Microsoft
  Entra as a public client: platform «Mobile and desktop applications»,
  return address `http://localhost`, public client flows allowed, and the
  delegated permissions `Files.Read`, `User.Read` and `offline_access`. There
  is no secret, and PKCE protects the exchange. Rymembra signs in through
  Microsoft's endpoint for personal accounts, so the app must accept personal
  Microsoft accounts; OneDrive for Business is a known limit.
- **Dropbox** through its v2 API, with your app from the App Console («Scoped
  access», «Full Dropbox»), also a public client with PKCE. Dropbox compares
  the return address port included, so the app lists exactly
  `http://127.0.0.1:53682`, `http://127.0.0.1:53683` and
  `http://127.0.0.1:53684`, and its permissions (`files.metadata.read`,
  `files.content.read`, `account_info.read`) must be submitted **before** the
  first connection: changing them later means connecting again. Tracks are
  read through Dropbox's four-hour temporary links, renewed by themselves.
- **Google Drive** with your Google app — by default the backup's — and a
  **separate** consent with the `drive.readonly` scope. Disconnecting the music
  does not touch the backup, whose scope stays what it was. Besides «My
  Drive», the folders other people share with the account are in the picker
  under **«Shared with me»** (shortcuts to them too, from «My Drive»), and their
  tracks live under `nuvola://gdrive-…/Shared with me/…`. Shared drives are a
  known limit.
- **WebDAV** over `https` only. The password would travel in every request, and
  a NAS at home is better added as a network folder, which Rymembra already
  watches.
- **MEGA** is not in 3.2.0: the program knows its name and the dialog has its
  tab, but there is no MEGA client. It will come with a MEGA app key of your
  own, like the other services, once MEGA's terms for applications are
  cleared. In the dialog MEGA says «coming».

### Changed

- The client that talks to the network can send `PROPFIND` (WebDAV), and can
  read a byte range with headers of its own.
- The OAuth code serves three providers instead of one. A provider that rotates
  its refresh token (Microsoft) has the new one saved. The Google backup's
  consent address is identical to 3.1.0, and a test compares it character by
  character.
- The backup's settings no longer ask for a client ID and secret of their own:
  they choose one of your Google apps. Disconnecting the backup leaves that app
  where it is.
- Sync through Drive without a Google app answers `cloud.clientMissing` («no
  app for this service: register one») instead of `sync.authExpired`: what is
  missing is the app, not the account's consent.
- New error codes for the apps: `cloud.appRejected` (the provider refuses the
  app: wrong ID or secret, not registered as a desktop or public client,
  personal accounts not allowed, permissions missing), `cloud.appChanged` (the
  account's consent belongs to the app's previous ID: reconnect),
  `cloud.appIdInvalid` (the ID, name or secret does not have the right shape),
  `cloud.appDuplicate` (that app is already registered) and
  `cloud.appSecretMissing` (a Google app without its client secret).
  `cloud.clientMissing` now means that no app is registered for the service.
- **A next track that will not open is tried again, then skipped.** Until now
  the track after the current one was opened once, minutes ahead, and if that
  failed the queue stopped on it for good — even when the NAS had woken up or
  the network was back by the time the current track ended. Now it is opened
  again when its turn comes; if it still will not open because of the file
  itself (gone, unreadable, not a format Rymembra reads) the queue moves on,
  and a notice names the track that was skipped and why. If what is missing is
  the whole source — a network folder that does not answer, a cloud account
  disconnected or with its consent expired — nothing is skipped: the queue
  stops there as before, with the error and «Retry». At most three tracks are
  skipped in a row. In «Listen together» the host skips with the scheduled
  start, so the others stay in time; a member never skips by itself.
- **Errors lead to their fix.** The banner offers the gesture its sentence
  names: «Open cloud accounts» for a cloud consent that expired or an account
  not connected, «Scan» for a file that is gone, «Open Folders» for a network
  folder that does not answer. A cloud account that needs reconnecting is
  announced at the top of every page, by name, with its «Reconnect…».
- **Scanning says how it went.** At the end of a scan you start — from an
  empty library or from the settings — a notice gives the numbers, and says
  when a folder did not answer or removals were held back; before, only
  *Settings → Folders and scanning* did. The scans that folders run by
  themselves still end quietly, as before. The scan's progress
  stays visible in the rest of the settings, and has «Cancel» next to «Open».
  «Reread all tags» asks before starting: on a library on a NAS it is minutes.
- **Five new keyboard shortcuts**: next and previous track (`Ctrl+→`,
  `Ctrl+←`), volume up and down (`Ctrl+↑`, `Ctrl+↓`) and mute (`M`). The
  arrows stay with a text field while you type in it. Shortcuts you had
  already customized keep theirs, and get these as defaults.
- **The settings search takes you to the card**, scrolls it into view and
  highlights it for a moment. «Tag enrichment» and «Accent that follows the
  cover» opened a section they are not in; lyrics could not be found at all.
  Sentences that sent you to «Settings › Listen together» or «the Backup
  section» now name the real path.
- **Empty pages have a button.** Folders and Home offer «Add a folder…»
  instead of «go to the settings»; Imports offers «Open my archive…» next to
  «Paste a link», and no longer names an «Import my account» button that does
  not exist.
- **The «?» on the settings cards says what it opens**: the technical
  documentation, in English. It used to say «guide».
- **The Spotify archive can be closed.** It stays in memory between one
  opening of the dialog and the next, to import it again without reopening the
  zip; «Close the archive» gives back the memory — hundreds of megabytes for a
  long history — without restarting Rymembra.
- Reconnecting a WebDAV account starts with the user name filled in.
- The guided tour counts only the steps it shows: it no longer jumps from «4 of
  14» to «6 of 14» when a step has nothing to point at. Its sidebar step names
  Explore too.
- The link dialog no longer suggests a Jamendo address: Jamendo is switched
  off in this build.
- **An artist's page shows every album the artist plays on.** The page asked
  for albums by the album's artist, while the list of artists counted them by
  each track's: a compilation gave «N albums» over an empty grid. Now both use
  the same key, so a compilation is on the page of every performer on it.
- **Untagged tracks are not scrobbled.** A track without an artist tag went to
  Last.fm and ListenBrainz as «Unknown artist». Now a placeholder artist
  («Unknown artist», «Various Artists», «VA», «Track 01»…) is not sent, a
  placeholder album is sent as none, and such rows already queued are dropped.
- **iTunes is asked at most once every 3.1 seconds**, inside Apple's limit,
  and three 403s in a row pause it as a request to slow down. Enrichment
  through iTunes is about three times slower, in the background.
- **Asking first.** «End the session» asks for confirmation from the panel,
  from Settings and from the «Listen together» switch too, not only from the
  banner, whenever someone else is in the session. The lyrics sync editor asks
  before Esc or «Cancel» throws your taps away. In the Studio, «Remove» on a
  file of the package asks first and lists what uses it.
- **Smart playlist rules take a duration in minutes and seconds** («5:30»),
  no longer in milliseconds.
- **The built-in skin's light theme has a darker accent**, `rgb(96 74 206)`,
  so accent text on its tint passes 4.5:1; lyric lines already sung are no
  longer faded.
- **Rymembra follows the proxy set in Windows**, as the update check already
  did; names without a dot (a NAS) and this computer go direct. A setup
  script (PAC) or automatic detection (WPAD) is not read. README › Known
  limits has the details.
- **USB sticks, SD cards, CDs and RAM disks have no Recycle Bin**, and «Delete
  from disk» now knows it: as on a network share, the confirmation says their
  tracks will be deleted for good.
- **A start that fails says so.** When the window could not be created —
  usually a damaged WebView2 — Rymembra closed without a word. Now a dialog
  says why and what to try, and the line goes to the diary or, before it is
  open, to `avvio.log` (PRIVACY.md, «The log»).
- **The window redraws the progress bar only when it moves.** While a track
  played it was redrawn many times a second, and each redraw is a frame the
  WebView composes in full: that, not the animation loop or the blurred tint,
  was most of the WebView's work while playing. Now the bar is redrawn when
  it moves by at least a pixel, or when the second it shows changes.
  Measured while a track plays, median of five runs: Rymembra and its WebView
  together went from 17 % of one core to 2 %.
- **The largest source files are split into modules**, `library.rs`,
  `motore.rs`, `stile.css` and `ipc.ts` among them. Pure moves: the same code,
  the same tests by name and number.

### Removed

- **«Write the tags back into the files»** (*Settings → Metadata*). It wrote
  back into your files the tags that enrichment had overwritten up to 2.3.0, and
  2.3.1 promised to keep it for one release; it stayed for eight. It was the
  last thing in Rymembra that opened your music for writing, and when a track's
  row was gone it wrote into whatever file now sat at the old path. The copies
  it read stay in the database (`enrich_undo`), where nothing reads them; your
  files stay as 2.3.0 left them. The command `arricchimento_riporta_nei_file`
  is gone with it.

### Fixed

- **Sync, «Where»: «Folder» before a folder is typed.** Switching from «Drive»
  to «Folder» without a folder saved answered «invalid path» (`fs.pathInvalid`)
  and stayed on «Drive», so the field where the folder is typed never
  appeared. Now the choice is saved, the field appears, and sync waits for the
  folder. The sync switch can always be turned off, even while the store is
  not ready, and «Use» is off while the field is empty.
- **The consent's local server.** A connection reset by another program before
  Rymembra accepted it (an antivirus probing ports, a browser's spare
  connection) ended the consent with «offline» while you were still on the
  provider's page: now only that connection is dropped. A client sending its
  request a byte at a time could hold the wait past its three minutes and past
  «Cancel»: each request now has five seconds in all.
- **«Reread all tags» waits for the scan in progress** before marking the
  tracks, up to fifteen seconds, and otherwise says a scan is running. Before,
  an automatic scan halfway through its batches wrote the real date over the
  mark of every track it saved afterwards, and those tracks silently skipped
  the reread. The diary now records the request and how many tracks it marked
  (`[scansione] rilettura dei tag chiesta`), so the long scan that follows no
  longer looks like an ordinary «Scan».
- **Reopening a track in the middle is one command.** «Undo» of a replaced
  queue, «Retry» after a network drop and the resume after a device came back
  still did «play, then seek (then pause)», and between the first and the
  others a few milliseconds of the track's beginning could be heard — the
  click 3.1.0 had removed from every other start. They also ignored a pause
  pressed while the file was opening, and when hosting a session started
  without the scheduled start. Now all four take the same path.
- **«Previous» right after a track change goes back.** Pressed while the new
  track was still opening — a NAS, a cloud folder — it read the position of
  the old track, decided «restart» and rewound the wrong one; then the new
  track started from the top. Seen twice in 200 gestures in the 3.1 tests.
- **A listen is counted when you quit.** Three and a half minutes of a
  four-minute track, then «Quit», «Update» or Windows shutting down: the
  listen was lost, and was not scrobbled. Now it is closed and counted on the
  way out, and the «resume where you were» mark is written too — also after
  moving the cursor while paused, which used to resume from the old point.
- **A sleeping computer no longer counts as listening.** Five seconds of a
  track, the lid closed for an hour, and on waking the track counted as heard
  for an hour. The time heard now leaves out any gap of more than ten seconds
  in which the player was not running.
- **Errors from the media keys, the tray and the taskbar buttons are shown.**
  «Next» from the tray onto a file that is gone stopped the music and said why
  only in the diary.
- **A scrobble lost to an unreadable keychain** is now written in the diary;
  before, it vanished without a trace.
- **«Listen together» and the diary.** A trusted PC that is switched off is
  still tried again every minute, as designed, but the diary writes its first
  failure, a change of error, and its return («reachable again after N
  attempts») — no longer one line per attempt, which over a night was
  hundreds.
- **«Listen together» lets go of Bluetooth headphones again.** 3.0.2 made a
  pause free multipoint headphones within two seconds, so a video started on
  the phone plays in them. In a session the audio stream never rested, paused
  or not, with nothing loaded or not, so the headphones stayed with the PC for
  as long as the session lasted — host and members alike. The stream used to
  stay up because the scheduled start that keeps everyone together could not
  start from a resting stream; it now wakes the stream first, and the host
  wakes it before choosing the instant, so a resume still starts together. In
  a session the stream now rests as it does outside one: one second into a
  pause on Bluetooth, thirty seconds on other outputs. The price is the one
  already paid outside a session: after a pause the headphones may take a
  moment to come back and the first instant can be lost, an HDMI or optical
  receiver paused for more than thirty seconds misses the start, and a paused
  session no longer keeps the PC awake — if the host's PC goes to sleep, the
  session ends.

### Fixed — the whole-code review

Each finding of the review was checked against the code by a second reader:
283 distinct defects, one of them critical. Most could not be seen from
outside — a comment that said the wrong thing, a rule with no test — and are
not listed; these are the ones you could have met. The three left as they
are, and why, are in Known limits.

- **Plays and playlists.** The critical one: the first track played after a
  restore from Drive or a profile import rewrote its play count from the tally
  sync keeps per device, which knew nothing of the restore — forty plays
  became one. A renamed playlist came back under its old name through sync or
  the backup. Two PCs adding to one playlist while apart lost a track; now both
  stay, and the price is that the same track added on both stays twice.
- **Imports, profile and backup.** Spotify history imported from the account
  data and then from the extended history was counted twice; two playlists
  with the same name in one account became one, and now the second is refused
  and the report says so. A profile carries the plays from your other synced
  devices, adds watched folders instead of replacing them, and is refused if
  too large to open again (`profile.tooLarge`); exporting over an old one no
  longer destroys it when the write stops. A restored rating keeps its date,
  and one corrupt copy of the backup no longer reads as «no backup».
- **Library, scan and folders.** With a whole drive watched, the scan walked
  Windows' Recycle Bin and `System Volume Information`, and the tracks you had
  deleted came back; those folders are skipped now, and the tracks leave at the
  next full scan. A failed scan could leave albums and artists wrong for good.
  «Start a radio» looks at the track's real neighbours, not only at two
  hundred tracks picked at random, and «Rescued» at the loved tracks you
  forgot. An exported
  playlist says how many tracks it left out, and playlists with `..\` lines or
  in a Windows code page find their tracks.
- **Audio engine and output.** A slow source no longer stops the engine from
  running commands and moving the position; the soft limiter catches what
  normalization and a crossfade raise; «Retry» after a failed seek resumes at
  the right point; a DAC set to 705.6 or 768 kHz resamples instead of failing
  every track as a damaged file. After the tray icon was rebuilt, «Next» in
  its menu skipped two tracks and «Pause» did nothing. The new track's title
  and media card no longer wait for the last listen to be written, and
  clicking through tracks on a sleeping NAS no longer holds up every other
  command.
- **Listen together.** A member's addition to a full session queue was lost in
  silence while the host saw the red banner; a PC blocked while the library was
  busy stayed trusted; a crash in one step of the sync stopped it for the
  session, still showing «In sync». On slow Wi-Fi the clock no longer restarts
  as if the host had, and whoever has a request pending hears that the session
  ended, not that the host went silent.
- **Skins and the Studio.** The Studio's validation hung forever on `[}`.
  «Save and use» overwrote another installed skin with the same id; now it
  refuses. Ctrl+Z did nothing after moving a slider, twenty Ctrl+S pushed out
  every useful snapshot, and «Throw the draft away» deleted a draft with
  nothing to go back to. «Stop» in the chat no longer waits for a local
  model's first word. The anti-flash rule skipped animations repeating three
  times or less, and the accent of Neon and Vinyl pointed at itself.
- **Cloud folders.** «Disconnect» now removes the account's cached tracks, as
  PRIVACY.md said; a file larger than twice the cache ceiling stays out of it;
  a refresh token refused for good is no longer asked for at every read.
- **Catalogs, enrichment, lyrics and scrobbling.** A suspended Last.fm app key
  spent ninety-nine requests every fifty listens, and «throw them away» under
  one service threw away the other's stopped listens too. A download folder
  out of reach made each track download three times. Deezer's errors were
  cached as «no match», enrichment came back to tracks you had told it to
  forget, and lyrics lost the words before a line's first timed word.
- **Interface and accessibility.** The default `/` search shortcut works on
  Italian, German, French and Spanish keyboards. An error banner no longer
  vanishes on an unrelated reload, the sleep timer's tab no longer says «Off»
  while it runs, and Escape no longer closes Restore, Accounts or Import while
  they write. In Windows' high contrast the progress bar, the volume and the
  equalizer can be seen again, and the 3D spectrum comes back after losing its
  WebGL context.
- **Network.** A stream with no declared length ends as a track ends, not with
  a network error, and turning off the update check during a check no longer
  brings its notice back.
- **Documents.** README, PRIVACY, TERMS and SECURITY say what the code does:
  network folders are watched by default, «Delete from disk» deletes for good
  on network and removable drives, no lyric goes up to Drive, and the cloud
  cache can reach twice its ceiling while a copy waits to be measured.

### Known limits

- **OneDrive needs a Microsoft Entra tenant to register the app.** A personal
  Microsoft account alone can no longer register apps outside a directory. In
  practice that means a free Azure account (Microsoft usually asks for a card
  to verify it, without charging it) or a work or school account whose
  administrator allows registering apps. The OneDrive you then connect is your
  personal one.
- **Google shows its «unverified app» screen** for your own app: «Google hasn't
  verified this app». You go on with «Advanced», then «Go to … (unsafe)»: it is
  your app. Verification is not needed for personal use (an unverified app is
  capped at 100 users). An app left in «Testing» gives consents that expire
  after seven days: publish it («In production»).
- If the return address is not registered, or the ID does not exist, Microsoft
  and Dropbox show the error **in the browser** and never come back to
  Rymembra: the window keeps waiting until «Cancel», or three minutes.
- OneDrive for Business and Google shared drives are not supported.
- On Google Drive a shortcut inside a chosen folder is not followed: add the
  folder it points to on its own. A file whose owner turned off downloading for
  viewers is listed, but cannot be played.
- A `.lrc` next to a cloud track is not read. Lyrics come from the library and
  from LRCLIB as for any track without one.
- The same OneDrive added both through its sync client (a folder on disk) and
  as a cloud folder appears twice.
- A cloud folder that arrived with sync, a profile or a restore is not listed
  by itself when you connect its account on this PC — the listing of what is
  in it does not travel. Choose it again in «Add folder» (it may say the
  folder is already there: choosing it registers it all the same).
- On WebDAV the change signal is the tag of the account's top folder: on a
  Nextcloud where anything changes often (photos uploaded from a phone), the
  chosen folders are listed again more often than they need.
- On Google Drive a folder moved into a chosen folder from elsewhere in the
  Drive appears empty: Drive reports the folder that moved, not what it
  contains. Its files arrive when they change, or with the next full listing.
- Google Drive allows two files with the same name side by side; in the
  library the second gets a short suffix. Which one gets it depends on the
  order Drive lists them, and after disconnecting and reconnecting the account
  it can swap — plays and ratings then follow the other file.
- A cloud track that fails halfway (the account's consent revoked, the file
  deleted) first shows the network's «stream interrupted»; the real reason
  appears with «Retry».
- MEGA is not in 3.2.0 (see above).
- A long track quit halfway counts as a listen if you had heard enough of it,
  and resumed the next day and played to the end it can count again.
- A track of a CD image that ends up empty (a `.cue` pointing past the end of
  a truncated image) stops the queue instead of being skipped.
- Tracks the enrichment left alone, and corrections by hand, have no screen of
  their own yet: the review that the code already has is coming in a later
  release. The texts no longer promise it.
- A copy from the Microsoft Store and one from the installer on the same PC
  read the same library, and have not been tried side by side: keep one per PC.
- Pause from the media keys, the tray or the taskbar still waits behind a slow
  «Next»: pressed while the next track opens on a NAS that is waking up, it
  takes effect once that track has opened. Letting it jump the line would
  break the order of the gestures, a pause and a play pressed in a row.
- On a 30 Hz screen the 3D spectrum's «Automatic» quality drops to its lowest
  step without having lost a frame: there, choose the quality by hand.
- A CD image stored as one MP3 with its `.cue` in a cloud folder plays with
  estimated track boundaries — exact at a constant bitrate, off by up to
  seconds at a variable one — because an exact seek would read the file again
  from the start over the network.

### Security

- **No client is compiled in**, for any service: there is no shared ID or
  secret to read out of the executable, and nobody else's quota to spend.
- **New secrets**, all in Windows Credential Manager and never in the database:
  the refresh token of each connected account (`nuvola.<account>.refresh`), the
  WebDAV password (`nuvola.<account>.password`) and the client secret of each
  Google app you register (`nuvola.app.<app>.segreto`). The secret typed in 3.1
  stays under its old entry, `google.client_secret`, until you type it again in
  3.2; then it moves to the app's entry and the old one is removed.
- **App IDs are in the database** (`nuvola_app`), because they are not secrets:
  an app's ID is in the address of every consent screen it opens. Neither the
  apps nor the connected accounts travel in a profile, in the Drive backup or
  in sync; the cloud folders you chose do, as watched folders, and on another
  PC stay dimmed until their account is connected there and the folder is
  chosen again.
- **The cache holds plain copies** of the cloud tracks you played, in the local,
  non-roaming application data folder. They are your own files, but a decrypted
  copy is still a copy: the cache can be switched off and emptied.
- Temporary links and pre-authenticated download addresses never reach the
  log: errors name the service's endpoint instead.
- **Previewing someone else's profile no longer reaches the shares it names.**
  The preview looked up the `\\host\share` folders written in the file before
  any confirmation, and Windows offers your sign-in (NTLM) to such a host. Now
  only drive letters, and shares this PC already uses, are looked up.
- **The diary no longer writes your music folders' paths**, artist and album
  names included, as PRIVACY.md promised: a folder is written as
  `cartella 1 [1a2b3c4d]`, its number among the watched folders, how deep it
  lies and a short fingerprint that changes every session.
- **A WebDAV address with `user:password@` in it is refused**
  (`cloud.credentialsInAddress`): the password ended up in the account's name,
  in the database and in the diary. An account saved that way no longer opens:
  remove it and add it again with the address alone.
- **On the local network** a hostile device can no longer take all of a
  member's connection slots with fake hosts, nor hold the host's handshake
  slots with connections that go silent.

### Database

Three migrations, schema 35 → 38. The first and the third are additive; the second also moves one setting into its new table and deletes three.

- `036_nuvola` — three tables: `nuvola_conti` (connected accounts: service, name
  shown, non-secret details, change cursor), `nuvola_voci` (the folders and the
  audio, `.cue` and `.lrc` files under the chosen cloud folders, with the name
  assigned to each in the path) and `nuvola_radici` (the chosen folders, and
  whether their first listing finished). It is a cache: it never travels, not
  in a profile, not in the Drive backup, not in sync. Nothing else changes.
- `037_nuvola_app` — the apps you register. A table, `nuvola_app`: one row per
  app, with its platform (`google`, `microsoft` or `dropbox`), the name you
  gave it and its client ID, unique per platform, and no secret. Two columns in
  `nuvola_conti`: `app`, the app an account is connected with, and `client`,
  the ID that app had when the account gave its consent — when the two IDs
  differ the account has to reconnect, and that is all «changing an app's ID»
  does to it. The migration moves the backup's Google client from the setting
  `nuvola.client_id` into the app `google-ereditata`, named «Google», binds
  the backup (the new setting `nuvola.app`) and any Google Drive account to it,
  and deletes `nuvola.client_id` together with `nuvola.microsoft.client_id`
  and `nuvola.dropbox.app_key`, which no screen ever wrote. The client secret
  is not moved: it stays in the keychain entry where 3.1 keeps it.
- `038_vicini_indice` — one index, `idx_brano_vicino_vicino` on
  `brano_vicino(vicino_id)`, from the review above. Removing a track also
  deletes the rows that name it as another track's neighbour, and without the
  index SQLite read the whole table for each track removed, holding the
  library. No data changes.

As with every migration, the library is copied first, named after the schema
it holds: coming from 3.1.0 the copy is `rymembra.db.schema-035.bak`, from a
database already at schema 36 it is `rymembra.db.schema-036.bak`, at 37 —
opened by a 3.2.0 built before the review — `rymembra.db.schema-037.bak`.
3.1.0 opens none of schemas 36 to 38, and that earlier 3.2.0, with the same
number, does not open 38 (`db.versionAhead`). Going back means putting that
copy in place of `rymembra.db`, or doing it by hand in three steps. First
38 → 37, which loses nothing: `DROP INDEX idx_brano_vicino_vicino; PRAGMA
user_version = 37;`. Then 37 → 36, the SQL at the top of
`037_nuvola_app.sql`:

```sql
INSERT OR REPLACE INTO settings (key, value)
  SELECT 'nuvola.client_id', client_id FROM nuvola_app
   WHERE app = (SELECT value FROM settings WHERE key = 'nuvola.app')
     AND piattaforma = 'google';
DELETE FROM settings WHERE key = 'nuvola.app';
ALTER TABLE nuvola_conti DROP COLUMN client;
ALTER TABLE nuvola_conti DROP COLUMN app;
DROP TABLE nuvola_app; PRAGMA user_version = 36;
```

which gives the backup's Google client back to the setting 3.1 reads and loses
the other apps. Then 36 → 35: `DROP INDEX idx_nuvola_voci_genitore; DROP TABLE
nuvola_voci; DROP TABLE nuvola_radici; DROP TABLE nuvola_conti; PRAGMA
user_version = 35;`, which loses only the listings, rebuilt at the next
connection. Rows of cloud tracks already in the library would then be tracks of
folders that 3.1.0 cannot reach: kept, not played. If you typed the Google
client secret again in 3.2, it has moved to the app's own keychain entry, and
3.1 needs it typed again in the backup's settings.

> **Corrected in 3.3.0.** «Putting that copy in place of `rymembra.db`», as
> written above, spoils the copy if it is done the way it reads. 3.2.0 left
> its journal full on exit, and next to the copy SQLite reads
> `rymembra.db-wal` as the copy’s own. Quit Rymembra — from its icon next to
> the clock too — move `rymembra.db`, `rymembra.db-wal` and `rymembra.db-shm`
> aside together, then copy the `.bak` to `rymembra.db`, without renaming it,
> so that it stays as a fallback. From 3.3.0 a clean exit leaves the journal
> empty, and “Go back to the copy from before the update”, in *Settings ›
> Library and data*, does it for you.

## [3.1.0] — 2026-10-26

**Listen together.** Two or more PCs with Rymembra on the same network now
play the same music at the same moment, close enough for two sets of speakers
in one room: one PC hosts, the others follow, and each still decodes the music
for itself. It is a minor and not a patch under the rule above, for the reason
that rule gives: a colleague's Rymembra has to be 3.1 to listen with you. A
3.0.x that stays put loses nothing, and simply does not see the session.

Everything else in this release serves that feature or came out of building it.
Some of it changes how every user's playback starts, even someone who never
turns the feature on; that part is listed first, because it is the part
nobody asked for.

### Changed — playback starts exactly where it should

- **Resuming in the middle of a track no longer lets a few milliseconds of its
  beginning slip out.** Opening a track at a position used to be three
  commands in a row (play, seek, pause), and between the first and the others
  the output could already be playing from zero: a faint tick at the start of a
  resume. Opening and seeking are now one command, carried out before anything
  is decoded. The same goes for a track reopened on another output while
  paused: it stays paused at the same millisecond.
- **The reported position no longer loses up to a millisecond after a seek or
  a crossfade.** It was kept in whole milliseconds from the seek point on; it
  is now counted in frames and rounded once, at the end. Synced lyrics may
  move by that millisecond.
- **The output latency setting is remembered per output.** The value you set
  for the speakers stays with the speakers, the one for the Bluetooth
  headphones with the headphones, and switching between them — by hand or
  because one disappeared — brings the right value back. An output that never
  had a value of its own uses the old single value. Like that one, it is a
  fact of this machine and does not travel in a profile export. The slider
  now moves in steps of 1 ms instead of 10.

With nothing asking for the new timing features, the audio that leaves the
engine is bit-for-bit what it was in 3.0.3, and a test checks exactly that.

### New — Listen together

Off by default: *Settings › Listen together*, or the button beside the volume.

- **Hosting.** «Host a session» turns your queue into the session's queue;
  everyone who joins hears it from the track and the millisecond you are at.
  The first time, a dialog explains the question Windows is about to ask —
  choose «Allow», tick «Public networks» too, or make the network Private —
  and that «Cancel» creates a blocking rule that has to be removed by hand,
  with where. Only the hosting PC opens a port (47811, TCP and UDP, or one of
  the nine after it); a PC that follows opens none.
- **Finding each other.** PCs with the feature on find hosts on the local
  network by themselves. Where broadcasts do not pass, an address can be typed
  by hand.
- **Pairing, once.** The first time two PCs meet, both screens show the same
  four-digit code and both people confirm it; from then on they recognise each
  other, and either side can rename, block or forget the other. Everything
  after the discovery datagram is encrypted (Noise, X25519 and
  ChaCha20-Poly1305), and only paired PCs exchange anything beyond their names.
- **Joining.** The host invites a paired PC that is online, with an invitation
  that brings Rymembra to the front even from the tray and expires after a
  minute; or a PC asks to join, and the host accepts. Up to nine people.
- **In sync.** Each follower measures the offset between its clock and the
  host's, and keeps its own output aligned to the host's by dropping or
  repeating single frames, by short exact steps, or by reopening the track;
  resumes, seeks and track changes are scheduled a quarter of a second ahead
  so everyone starts together. On one PC with two outputs — the built-in
  speakers and Bluetooth headphones — the engine kept the second within 0.3 ms
  of the first (median, by the engine's own timestamps), was back under 1 ms
  within 0.3 s of every pause, seek and forced step, and had no dropouts in six
  minutes of scripted pauses, seeks, track changes and forced drift.
- **Calibration.** Bluetooth adds a delay Windows does not report. «Calibrate»
  plays identical clicks on every PC of the session, generated on each PC so
  nothing travels, with the latency slider of the current output beside them:
  stand halfway between the speakers and move it until the click seems to come
  **from the centre** — or, with Bluetooth headphones and speakers together,
  until the double knock disappears.
- **The host decides who controls what.** Every time someone joins — on a
  join request or with an invitation — the host picks one of three levels next
  to «Let in» or «Invite», and can change it later from «In the session»:
  **Listen** (no controls), **Control** (pause, skip, previous, seek, repeat)
  or **Everything** (the queue too: play a track of the queue, remove and
  reorder, and add tracks **of their own**, which then play from their PC for
  everyone, labelled «by Marco»). «Control» is preselected, and nothing is
  remembered per PC. The host checks every gesture as it arrives and answers
  «The host hasn't given you this control»; on a member's PC the buttons that
  aren't theirs are greyed out — in the player, the queue and the selection
  bar — the library menus leave out «Play next» and «Enqueue», and the media
  keys don't even send it. Volume, equalizer, output and latency stay each person's own at
  every level. Shuffle, radio, autoplay, the sleep timer and «Undo» on a
  replaced queue are off during a session, and say why: each would change the
  music for the others without them seeing it.
- **Identical copies stay local.** When a follower already has an identical
  copy of a track — the same file on the same network share, or a file with the
  same size and the same fingerprint of its first and last 64 KiB — it plays
  its own copy instead of streaming it. That copy counts as a listen on that
  PC; a track only streamed from another PC is not counted and not scrobbled.
- **Leaving.** A member leaves, or the host ends the session, and everyone finds
  their own queue exactly as they left it — same track, same point. During a
  session nothing is written to the saved queue, the resume point or the
  settings, so not even a crash in the middle of one changes them.
- **Catalog tracks are never passed on.** A track from the Internet Archive or
  Audius in the session queue is fetched by each PC from the catalog, under
  that catalog's terms.

What it sends, to whom and when is in `PRIVACY.md` § 4-ter; what it must
withstand is in `SECURITY.md`; what it means for the music's licenses is in
`TERMS.md` § 3-ter.

**Tested between two PCs, and fixed after.** On 26 October the whole path ran
between two real PCs on an office network, with the music on a NAS: discovery,
pairing, joining and following worked, and three things did not — gestures
that arrived seconds late or seemed lost, connecting that took guessing, and
a panel and a bar that drew badly. What follows came from measuring them, on
three instances on one PC with a proxy in the middle that behaves like a cable
or like a Wi-Fi link, and the numbers are those. Still unmeasured between real
PCs: whether the follower's discovery triggers the firewall question, and the
acoustic delay of Bluetooth outputs, which no driver reports.

### Fixed — after the first test between two PCs

- **Gestures no longer wait seconds, or get lost.** The host sent every member
  the whole session state — the queue window, up to a thousand voices,
  hundreds of kilobytes — every time anything changed, and while it was still
  describing the voices of a new queue that meant nine times a second for the
  first twenty seconds of a session, and longer from a NAS: its session thread
  spent two thirds of its time on it, and a member's pause waited behind (up
  to 8 s measured in the queue; three of the first twenty gestures never
  arrived). Now a state that changes only because more voices are described
  goes at most once a second, the voice that is playing is described before
  all the others, trimming a state to the frame limit takes linear time
  instead of one full serialisation per voice removed, a copy descriptor no
  longer triggers a state of its own, and messages over 8 KiB are compressed
  (a 971-voice state: 603 KB → 118 KB, 2 ms) with only the newest state kept
  when several are queued. Measured with 40 random gestures from the host and
  two members: none lost, members aligned within 0.42 s (95th percentile) through a «cable»
  proxy and within 0.53 s through a «Wi-Fi» one (20 Mbit/s, 5 ± 15 ms); a
  pause reaches the members in about 0.2 s; a seek made while paused puts them
  at the new point, still paused, within a second, and the resume after it is
  aligned within 0.16 s.
- **A member always knows what the host is playing.** Anchors for a voice that
  no state had described yet made the member reopen a voice it did not have
  (`playback.sourceUnavailable`, in the log of that test), and a failed move
  left its regulator deaf to pauses and seeks for two seconds. The host now
  waits for the voice to be described and for the state that carries it before
  announcing it, the regulator decides again right after a move that failed,
  and when the host's engine has nothing in its hands — an open from the NAS
  that failed — the members hear an explicit stop instead of playing on alone.
- **«Next» and a track chosen from the queue start at once on members.** A
  change of voice was treated as a possible gapless transition, and members
  kept playing the old track for a second over the new title. Starts the host
  announced in advance now carry that flag, and are not waited for.
- **Gestures that no longer apply say so.** Two people pressing «next» at
  once: the second used to be answered «done» and did nothing; now it is
  answered «the track had already changed» (`insieme.superato`). A seek or a
  queue click on a member with nothing playing in its mirror is refused on the
  spot instead of vanishing.
- **A pause or a seek made while a track is still opening is kept.** An open
  from a network share can take seconds, and the title changes at the click:
  a pause pressed meanwhile stopped the old track, then the open finished and
  started the new one; a seek moved the old track, and the new one started
  from the beginning (in a session, six seeks out of ten right after a voice
  chosen from the queue). The latest pause or resume now wins, and a seek is
  kept for the track that is opening — for everybody, in a session or not.
- **Two quick choices land on the second.** Choosing a track and then, about
  a second later, another one — two people picking from the queue, or one
  changing their mind — could leave the player on the first track, under the
  title of the track *after* the second: the start of the first, announced
  late (a programmed start in a session, a Bluetooth output), was read as a
  gapless transition and moved the queue one step on, and nobody opened what
  it pointed to. Members followed the sound, so they stayed on the old track
  too. Found twice in 400 random gestures, then reproduced with two choices
  1.15 s apart; now the start of the track that was asked for never moves the
  queue — for everybody, in a session or not.
- **The clock settles on a slow Wi-Fi too.** Clock exchanges with a round trip
  over 20 ms were all discarded: on a busy Wi-Fi a member never got an
  estimate and never started. The cap is now 100 ms; below it, only exchanges
  close to the minimum count, as before, and the panel shows the uncertainty.
- **Connecting is in plain sight.** Settings › Listen together lists the
  hosting PCs it finds, with «Pair» and «Ask to join», and opens the panel; a
  hosting PC shows its own address, with «Copy», to dictate to a colleague; a
  pairing with a PC that is hosting offers «Join the session» right away; and
  «Host a session» while a paired PC already hosts offers to join instead. An
  unpaired connection that expires says so (`insieme.estraneoScaduto`), a
  pairing that runs out of time no longer says the codes did not match
  (`insieme.associazioneScaduta`), and a host busy pairing another PC answers
  «busy» without counting it as a failed attempt. The wait between attempts
  to reach a paired PC starts over when you search or type an address, instead
  of growing to a minute while you are trying to connect.
- **The panel and the bar.** Errors and notices raised while the panel is open
  are drawn inside it — behind its veil they were invisible, and a button
  seemed to do nothing; focus comes back to the panel after an action, so
  Escape and Tab keep working; a host that stopped hosting no longer lingers in
  the list; the equalizer panel no longer opens on top of this one; in the bar
  the session line takes the place of the file format instead of being cut off
  below it, and a long artist name no longer pushes the equalizer and the
  volume out of a narrow window; long PC names end with an ellipsis and a
  tooltip; queue rows of the session pick up their covers when they arrive,
  and a cover of a previous session no longer shows on a voice of this one.
- **The diagnosis is in the log.** When a session feels slow the log now says
  where the time went — how long a member waited for the host's answer, how
  long a gesture waited on the host, how long the session's thread was busy —
  in milliseconds and codes, never names or addresses (`PRIVACY.md` § 4-ter).
- **The transport, read once more.** An event could be delivered after the
  close of its connection; a newer peer's gesture or source type closed the
  connection instead of being ignored; a peer that became trusted while a
  message was being read was still held to the 4 KiB limit of strangers; a
  third read connection could close a healthy one instead of an idle one, and
  a read on a fresh connection that dropped was not retried; cancelling an
  open could wait up to eight seconds. Each has its test.
- **Failures, tried on purpose.** With the network stopped for 20 seconds the
  members leave after about 17 (15 of silence), each with its own queue back,
  and the host goes on hosting; with the host's process killed they leave
  within 2.3 seconds; with a member's killed, the host removes it within a
  third of a second and the others stay in sync. A PC that a paired PC has
  forgotten is now told so, once, with what to do («… no longer recognises this
  PC»), instead of trying to reconnect in silence.
- **«Retry» on a member no longer resumes everybody.** When a member's audio
  output went missing, or the track it was opening failed, «Retry» became a
  play — and a member's play is sent to the host, so one PC's broken
  headphones took the whole session out of pause. Now it reopens that PC's own
  output, and nothing else: the regulator already reopens the host's track by
  itself whenever that PC has nothing playing.

### Security

- **A new listening surface, and what it withstands.** A PC that hosts listens
  on the local network while it hosts, and only then. Before release the
  transport and the session were read by two reviewers trying to break them,
  and what they found was fixed, each with a test that failed before:
  - pairing attempts are counted from the moment they start, and a host runs
    one at a time — before, someone in the middle could open a dozen
    handshakes at once and reveal only where the code happened to match;
  - four silent connections from any PC on the network could keep everyone
    else out; now a handshake has two per address, a second to begin, and a
    PC that is not paired gets one control connection per address, eight in
    all, nothing larger than 4 KiB, and two minutes to start pairing;
  - a member could have taken over a file permission of the host and fed its
    own bytes to everyone; permissions can no longer be taken over, and only
    the members of the session can use them;
  - a member reading slowly could make the host hold hundreds of megabytes
    per connection; now at most 8 MiB wait, and the network does the rest;
  - a revoked permission now also stops the answers already queued, and a
    member connects to a discovered host only if its key matches the
    fingerprint that announced it.
- `snow` 0.10 (Noise), `if-addrs` 0.15 and `zeroize` are new dependencies, all
  under licenses already allowed. `snow` is built without its default features:
  one cipher suite, no `ring`, no BLAKE2, no AES. In development builds these
  crates are compiled with optimizations, so a debug instance is not a hundred
  times slower than the program that ships.
- `SECURITY.md` now names two listening surfaces instead of one, and says what
  the new one must withstand.

### Database

One migration, schema 34 → 35, additive.

- `035_insieme` — a new table, `insieme_pari`: the PCs paired for «Listen
  together», with their public key (64 lowercase hex digits), the name shown,
  whether they are blocked, and when they were paired and last seen. No
  foreign keys, nothing else changes. It never travels: not in a profile, not
  in the Drive backup, not in sync.

As with every migration, the library is copied first, to
`rymembra.db.schema-034.bak`; 3.0.3 does not open schema 35. Going back means
that copy, or by hand `DROP TABLE insieme_pari; PRAGMA user_version = 34;`,
which loses only the pairings.

## [3.0.3] — 2026-10-25

**A release for the Microsoft Store, and nothing to look at.** A copy installed
from GitHub behaves exactly as the 3.0.2 did: the installer, the updater and
the data folder are the same. What this release adds is a second way of
packaging the same program, for the Store, and the one switch that package
needs to be a good citizen there.

### Added — a package for the Microsoft Store

A Store submission as an EXE/MSI installer must be signed with a certificate
from a certificate authority the system already trusts, and the Store does not
sign it for you. An MSIX package is signed by the Store itself, after its
certification, so the program needs no certificate and the package needs no
SmartScreen warning. That is the reason for the format, and the reason the NSIS
installer was left alone.

- `strumenti/msix.js` builds the package from the executable that
  `tauri build --no-bundle` produces — not from the one inside the installer,
  which has the installer's kind written into it for the updater — plus the
  same resources the installer carries, read from `bundle.resources`, the logos
  in `apps/desktop/src-tauri/msix/Assets`, and a manifest whose identity (name,
  publisher) is the one Partner Center assigned. It refuses the example values,
  and checks with `makeappx` that the manifest and the logos hold together. It
  has its own tests, run with the other tools'.
- `apps/desktop/src-tauri/msix/scheda-store.md` has the texts of the Store
  listing in Italian and English, inside the limits of each field.

### Added — a workflow that builds the package from a tag

`.github/workflows/msix.yml` runs by hand on a tag that already exists, under
the same rules as the release: actions pinned to a hash, no cache, the tag
checked against the version in the files, `verify` first. It needs no secret
and writes nothing to the repository: the package it produces is not signed, on
purpose, because the Store signs it after certification. Nothing here replaces
`release.yml`, and the installer on GitHub is built exactly as before.

### Changed — a copy from the Store does not check for updates

Inside the package, next to the executable, there is a file named
`rymembra-store.txt`. When it is there, the program knows the Store keeps it up
to date: the check for new versions never starts, *Settings → Updates* says why
instead of showing a switch, and Rymembra does not contact GitHub for it at all.
Measured on the same build: without the file, two connections to GitHub within
fifty seconds of starting; with it, none.

It is a file and not a call to the system because the workspace forbids
`unsafe`, and the exact call (`GetCurrentPackageFullName`) needs it. It has a
side benefit: it can be tried on any executable, without installing anything.

A copy from the Store keeps its data in the package's private folder, under
`%LOCALAPPDATA%\Packages\`, and not in `%APPDATA%` — Windows does it by itself —
so its library is separate from the one an NSIS copy has. `PRIVACY.md` says so.

## [3.0.2] — 2026-10-22

**A release about what the logs said.** Almost nothing in it is new to look at
— the exceptions are the full-screen spectrum, which looks cleaner because it
was repaired, not redesigned, and CD images with a cue sheet, which the library
now splits into their tracks. It is what a real library, kept on a network share
and listened to every day for six weeks, wrote in its log while things went wrong — read line by line, matched
against the Windows event log, reproduced on a copy of that library, and fixed
where each fault was born. Most fixes below come with a test that failed before
them; the others — the supervision of the player's threads, the order of its
locks, parts of the interface — were checked by reading and by running the
program, and the ones that can only be checked with real headphones and a real
restart of Windows are listed as such. Most of the changes were also read a
second time by someone trying to break them, and one fix did not survive that
reading: it is described, with the reason, in the audio section.

### Fixed — scanning is fast, and it sees everything on the share

Measured on the library this release was built on: 20,490 tracks in two folders
of a NAS, 2,567 folders and 29,558 files, over Wi-Fi.

- **A scan with nothing to do takes 8 seconds instead of 16 to 20.** What is
  left is the time the NAS takes to list its folders.
  - Folders are now listed by four threads instead of one. On that NAS the walk
    went from 10–12 s to about 7 s; more threads gain nothing, because by then
    the NAS itself is the limit.
  - A file the tag reader refuses is now remembered by path, size, date and
    reader version, and is not opened again over the network at every scan.
    It is tried again when the file changes, when a newer Rymembra reads tags
    differently, or with «Re-read all tags». Network errors and timeouts are
    never remembered: those files are tried again next time, as before.
- **131 songs that never entered the library now do.** All are files nothing
  was wrong with:
  - 104 MP3s whose first bytes after the ID3 tag are not audio, so the format
    could not be guessed from the content: the extension now decides;
  - 26 MP3s with one malformed ID3 frame, which made the whole file unreadable:
    they now enter with their sound properties and the ID3v1 tag, if any;
  - one more whose content looked like another format.

  The 54 WMA files of that library stay out, because nothing in Rymembra can
  play them, but they are no longer re-read at every scan. The same goes for a
  zip file renamed `.flac`.
- **Tags are read four files at a time.** On a share this is what made the
  first scan slow: the first scan after updating read 5,215 tracks in 14 s.
  After a timeout or a network error the reads on that folder drop back to one
  at a time, so a share that is failing is not hit four times harder.
- **The scan says what it is doing while it walks.** It shows «Looking for
  files… N folders, M files» instead of an empty bar for the whole walk, which
  on that share was most of the scan.
- **Pressing «Scan» while an automatic scan runs now waits for it and says so**,
  instead of answering «busy» after thirty seconds. «Cancel» ends the wait.
- **Sound analysis and enrichment now pause while a scan runs**, so they no
  longer compete with it for the share. They resume by themselves afterwards.
- **A scan that changed nothing no longer starts the rest.** Maintenance,
  analysis, enrichment and the Drive backup used to run after every scan.
- **The search index is no longer rewritten when only a play count, a date or
  an album key changes.** On that library, rebuilding every album after
  «Re-read all tags» went from 330 ms to 114 ms, with album keys now rewritten
  in one pass instead of two.
- **The log now says how every scan went:** where it came from (by hand,
  watching, realignment, downloads), how many folders and files it saw and
  read, and how long each phase took. It also says which thread held the
  library for more than two seconds. The log of that library showed the window
  waiting 62 to 77 seconds without saying who for.

### Changed — network folders are watched by default

Until now, watching was on only for local disks unless you changed it. A
library on a NAS was never scanned by itself: not at startup, not after sleep,
and not when a new CD was copied onto the share. It stayed as it was until
someone pressed «Scan».

- **Watching now covers network folders by default** for everyone who never
  chose. A choice you made stays as it is.
- **Network folders now receive the system's change notifications**, as local
  disks always have. Checked on that NAS: a new folder, a new file and a rename
  arrive in 10–70 ms, and only the folders that changed are scanned.
- **A realignment backs the notifications up.** It is a scan of the whole
  folder that reads only what changed: about 8 seconds on that share. It runs:
  - at startup;
  - after the computer wakes from sleep;
  - when a share that stopped answering answers again;
  - every 30 minutes.

  The notifications are re-armed before each realignment, because the library
  behind them stops listening without saying so when the network drops. If
  they cannot be armed at all, the realignment runs every 5 minutes on its own.
- **The realignment replaces the old polling**, which read the date of every
  folder every five minutes. It did the same walk, but had three faults: it
  did not see tags edited in place, it threw away a walk that took longer than
  two minutes, and it forgot a change it had seen if the scan that followed
  could not run.
- **Local disks get a safety net too.** The system's notifications can stop
  arriving without a word — after a burst of changes larger than their buffer,
  or a USB disk that wakes up under a new name — so local folders are now
  realigned after sleep and every hour, with their watcher re-armed first.
- **Changes are no longer lost.** A folder that could not be scanned because
  another scan held the turn, the share did not answer or the scan failed is
  tried again: in seconds for a busy turn, in minutes for a share that is away,
  each folder on its own clock, so a NAS that is off does not hold back the
  local disks. A folder that could not be read is tried again after 1, 2, 4, 8
  and 16 minutes, then left until the next realignment.
- **An album moved between two watched folders keeps its plays,** its rating
  and its playlist places, even when the folder it left stays on the disk
  empty.
- **A new album is scanned by itself.** A folder copied to the top of a share
  used to make the whole share be walked.
- **A share that answers but holds no music** — mounted but empty, or still
  waking up — while the library knows at least fifty of its tracks is treated
  as not answering by automatic scans, and nothing is removed from it.

### New — CD images with a cue sheet, and Monkey's Audio

A whole CD ripped as a single file with a `.cue` sheet beside it is now split
into its tracks. That library had 299 such images: 157 FLAC files, which until
now appeared as a single track the length of the disc, and 142 Monkey's Audio
files, which did not appear at all. They became 4,877 tracks.

- **Titles, performers and track numbers come from the cue sheet.** Album,
  artist, year and genre come from the sheet when it has them, otherwise from
  the file's own tags. A track without a title is «Track NN».
- **Finding the image a sheet describes:**
  - the file named in the sheet;
  - or, if that name does not exist, a file with the same name and another
    extension — the usual case of a rip saved as `.wav` and compressed later;
  - or a file with the sheet's own name.

  Never «the only large file in the folder»: on that library this rule would
  have joined a sheet to an ordinary track. Sheets written in UTF-8, UTF-16 or
  the Windows Western code page are all read.
- **Each track plays exactly its part of the file, to the sample.** Two
  consecutive tracks of the same image play with no gap and no crossfade, as
  on the disc. «Repeat one», shuffle, and going from the last track back to the
  first are not consecutive, and are played as separate tracks. Seeking,
  resuming and lyrics count from the start of the track.
- **Monkey's Audio (`.ape`) now plays,** whether it holds a single track or a
  whole image. The decoder is pure Rust (`ape-decoder`). On nine files and
  ranges of that library, including seeks into the middle, it gave the same
  samples as ffmpeg, bit for bit. Files made with Monkey's Audio before 3.99
  cannot be decoded — one image on that library — and stay out of the library
  instead of appearing as silent tracks. A damaged block plays as silence of
  its exact length instead of stopping the track, and a truncated file ends
  where its audio ends.
- **The pairing follows the files.** An image renamed beside its sheet is
  followed at the next scan. A second sheet that appears next to an image does
  not take it from the sheet that already has its tracks in the library, so
  their plays and playlists stay where they are. Dropping the image file itself
  on the window, or finding it in a playlist file, means its tracks in order.
- **The rest of the program treats an image's tracks as parts of one file:**
  - tags are never written into the image;
  - lyrics stay in the library rather than in an `.lrc` beside the file, which
    every track of the disc would share;
  - «Delete from disk» works only when every track of the image is selected,
    and then sends the image and its sheet to the Recycle Bin;
  - «Show in folder» shows the image;
  - a playlist file lists the `.cue` once for a run of its tracks, and a `.cue`
    in a playlist file or dropped on the window becomes its tracks in order;
  - Folders lists the tracks by title, in disc order.
- A disc that was in the library as one long track is replaced by its tracks.
  Its plays and rating are not moved onto one of the tracks: on that library
  none of the 157 had any.
- **Still not supported:** WavPack (one image on that library) and WMA.

### Fixed — albums are rebuilt again, and your edits are kept

Since 2.2, in a library where only the identified tracks of a disc had been
re-read — which is what happened after the enrichment of those versions wrote
the tags it found into the files — two groups of tracks could end up claiming
the same album key. From then on every rebuild of the albums failed with
`UNIQUE constraint failed: albums.album_key`, and the log of the library this
release was built on shows it about 170 times in six weeks:

- the background enrichment never finished a pass;
- every scan, and the scan at the end of the download queue, reported failure;
- deleting tracks, confirming removals and manual metadata corrections — which
  rebuild the albums in the same transaction as their own change — were
  **rolled back**: the change you made did not stick;
- the album grid stopped following the library.

Groups that receive the same album key are now one album, as they were before
the re-read, and the rule that joins albums by a shared identifier is applied
until nothing more joins, so a second rebuild no longer merges what the first
left apart. The first scan after updating rebuilds the albums once, in full, to
clear what the failed rebuilds left behind. And if a rebuild ever fails again
after the tracks of a scan or an enrichment pass are already written, the
library now asks for a full rebuild instead of staying marked up to date with
stale albums.

### Fixed — the window no longer waits nine seconds

A command that runs on the window's thread gave up on a busy library after four
seconds — but inside those four seconds SQLite could start a five-second wait
of its own when another connection was writing, which made nine, past the point
where Windows calls the window «not responding». The second wait now takes only
what is left of the first.

The player no longer keeps itself locked while it does slow work: writing a
preference to the database, restoring the queue, computing the spectrum thirty
times a second and waking a sleeping audio stream now happen outside the lock,
so pause, seek and track changes stay responsive during a scan. The background
enrichment now stops at the next album when the app closes or its switch is
turned off, instead of finishing a batch of network requests. And the commands
that wait on the network or on a large file — link and account imports, catalog
search, lyrics lookup and publishing, the AI chat, history export to
ListenBrainz, playlist-file import — now run where waiting costs nobody else a
turn.

### Fixed — audio devices that come and go

The same log shows the headphones of this library's owner disappearing and
coming back forty-four times, often at the moment the computer went to sleep or
woke up, and the player following them less well than it should have:

- **The player no longer reopens on whatever device comes first.** When Windows
  is between two default outputs it briefly marks none, and in that instant the
  automatic reopen took the first device in the list — on that computer «AMD
  Streaming Audio Device», a virtual output at 16 kHz with no speakers behind
  it — only to reopen again a moment later. It now waits for Windows to choose.
- **A device caught in the middle of a change is a temporary loss, not a fatal
  error.** `0x8889000F` at startup and «Failed to get audio clock» during a
  reopen used to end in «restart Rymembra»; Rymembra now retries by itself, with
  one quick second attempt.
- **A crash in the middle of a reopen no longer disables reopening** for the
  rest of the session.
- **The threads that advance the queue, send the position, draw the spectrum,
  watch the devices and keep the stream open survive a crash.** They carry on,
  or hand the engine to the automatic reopen, instead of dying in silence and
  leaving the player mute or stuck.
- **When the first device appears after starting without one, the player comes
  up with your queue, volume and equaliser already in place**, so a play or a
  volume change made in that moment is no longer overwritten.
- **A local file whose format crashes the decoder is reported as unreadable**,
  instead of as a network share that does not answer, with a «Retry» that could
  never succeed.
- **Skipping, seeking or stopping also interrupts** the read-ahead of a
  streamed track, the read of the track fading in and long runs of packets that
  do not decode, instead of waiting for them to finish.
- When automatic playback resumes after a reopen, the log now says why it did
  or did not start playing again, and on which device.

A track with no audio at all still stops the queue where it is, as before. A
fix for it was written and then taken out: with «repeat one» on such a track it
made the queue start over fifty times a second, which is worse than stopping.

### Fixed — closing when Windows restarts, shuts down or logs off

The logs of 2.2 to 2.4 held twelve copies of the same panic, `cannot move state
from Destroyed`, and every one of them falls within seconds of Windows restarting,
shutting down, logging off or going to sleep: the panic came from the window
library, which declared its event loop finished on `WM_ENDSESSION` while
messages for it were still queued. The version of that library in use today
ends the process right after its last event, and no shutdown since 3.0.0 has
left a panic in the log.
This release checks it instead of hoping — the end of a session is reproduced
through the Restart Manager, the way Windows Update and installers ask a program
to close, and the whole shutdown sequence runs before the process goes — and
makes it visible: the sequence now writes when it starts and how long it took,
so a session that ended without it can be told apart from one that ended
cleanly. The scrobbling threads no longer panic when they find the app already
gone.

### Fixed — writing tags into your files can no longer leave a song cut short

«Restore tags into files» is the one place where Rymembra opens your songs for
writing, and the library behind `lofty` rewrites a file in place: when the new
tag is longer than the room the old one left, it moves all the audio that
follows forward. On a fifty-megabyte FLAC on a network share those are seconds
in which the file is half-written, and a power cut, a forced exit or a share
that goes away in that moment left the song truncated under its own name — a
file the next scan reads as good, and that stops halfway through.

Each song is now copied beside itself before the write, and the tags are still
written into the song itself, so its permissions, its sharing with a player that
has it open and its identity on the disk are exactly what they were. If the
write fails or crashes, the original is copied back from that copy; when it
succeeds, the copy goes. After a hard crash in the middle, a complete copy
stays next to the song — its name followed by `.<n>-<n>.tmp` — and is never
deleted automatically, since it may be the only good one. The pass also stops
between one file and the next when the app closes. A song whose name is a
dozen characters short of the 255 Windows allows is now refused instead of
written, because the copy beside it would not fit.

Replacing a file now also waits out the brief locks that antivirus scanners and
the search indexer take on a file they have just seen, instead of failing at
the first try. If the enrichment pass stops midway because the database could
not be read or written, the albums it had already saved still get their totals
rebuilt before the error is reported. And if the download queue crashes, the
window is told it stopped, instead of showing it running until a restart.

### Fixed — background work that stopped for the rest of the session

- A crash in the download queue or in the AI chat no longer leaves them «busy»
  until a restart: each holds its turn through a guard that is released even
  when the thread panics, and their threads no longer crash if the app is
  shutting down around them.
- A file that crashes the audio decoder during sound analysis is now marked
  unreadable and retried a month later, instead of being mistaken for an
  unreachable drive that stopped every later pass before the files behind it;
  and the analysis thread restarts after an unexpected panic.
- Creating a smart playlist can no longer leave the library's connection stuck
  inside an open transaction when the final commit fails — a reader holding the
  lock on a library on a network share is enough — after which every write
  failed until a restart.
- A migration whose final commit fails now rolls back instead of leaving the
  transaction open.
- A panic raised while the log file was being written on the same thread no
  longer freezes the app.

### Fixed — backups and restores of skins

A skin whose file is damaged on this computer — a copy interrupted half-way, a
disk that lost a sector — has a different fingerprint from the one in Drive,
and the backup took «different» for «changed»: the next pass uploaded the broken
file over the good copy, turning a damaged disk into a damaged backup. Skins
whose archive does not open are now left out of the backup, and a restore sees
them as missing and puts the good copy back. Restoring skins and drafts writes
them atomically, and replaces copies an earlier interrupted restore left
half-written, while never overwriting a skin or a draft that is someone's work.

### Fixed — smaller things that lost data or said the wrong thing

- Moving the library to another spelling of the same folder now waits for a
  scan in progress instead of running beside it, which could put the scanned
  tracks back under the old name; while it waits the question stays open.
- A lyrics `.lrc` file that exists but cannot be read is no longer treated as
  missing and replaced or deleted without a `.bak`; lyrics that fail to save are
  logged instead of silently lost.

### Fixed — the interface

- **Removing two watched folders quickly no longer brings the first one back.**
  Each change was computed from the list as it was on screen when you clicked;
  changes now run one at a time, each from what the core last reported, and the
  buttons wait until the change is done.
- **A screen that fails to draw no longer takes the whole window with it.** Each
  page, the Studio, the full-screen Now Playing and the spectrum have their own
  error boundary, with «Try again» in place; navigation, playback and the queue
  keep working.
- **A failed load no longer looks like an empty library:** the Artists page says
  the list could not be read and offers «Try again», and the Folders page shows a
  placeholder while the startup data arrives instead of «No folders».
- **Old answers no longer overwrite newer views.** After a failed delete or
  reorder, the tracks of the album or playlist you had left no longer replace
  the ones you opened meanwhile, and a slow startup read no longer switches the
  spectrum back off just after you turned it on.
- **«Add all» in Explore can no longer run twice.**
- **A live update that fails to start is reported** instead of leaving part of
  the window frozen, and three actions in Explore and Imports that failed in
  silence now say so.
- **Screen readers announce notices reliably** — queue replaced, playlist
  deleted, updates, import progress — from regions that are always there.
- **The search box keeps the focus while you type.** On Tracks, Albums,
  Artists, Folders, Favorites and Home the first letter turned the page into
  the search results and the field was drawn anew, so you had to click it again
  to keep typing; deleting the last letter did the same on the way back. The
  field now stays the same while the page changes around it, and Esc clears it
  without taking the focus away.

### Fixed — the full-screen spectrum: no grain, smooth motion, quiet in pause

Measured before and after, with the same track and settings, on the laptop this
release was checked on: Radeon 740M integrated graphics, 1920×1200 at 60 Hz,
512 bars, quality «High».

- **No more grain.**
  - At 512 bars the gaps between bars were narrower than a pixel: 0.85 px at
    the front, 0.2 px at the back. With the camera always swaying, every frame
    sampled them differently, so they flickered over the whole scene like a
    barcode.
  - Gaps now close where a screen cannot draw them, below about a pixel, and
    stay where it can.
  - Bars narrower than four pixels no longer turn into a flickering checkerboard
    of lit tops and dark sides. Their light moves toward the average of their
    faces, the way distance already fades them.
  - At 64 or 128 bars the scene looks as before.
- **Smooth scrolling.**
  - The scene used to move when data arrived. Data reaches the window through
    the same thread that runs everything else, so each event a few milliseconds
    early or late became a small jump or a pause. A busy moment became a jump of
    several rows.
  - The scene now keeps its own clock and draws a few milliseconds in the past.
    Its speed per frame now stays between 0.97 and 1.03 of the right speed,
    where it used to vary between 0.91 and 1.05.
  - A stall becomes a short catch-up instead of a jump.
  - The bars are smoothed on the music's time, not on the arrival rhythm.
- **The spectrum thread keeps time.** It slept 33 ms after its work, so its
  period drifted, and it waited for the player's lock on every round. It now
  keeps absolute deadlines and never waits for that lock.
- **Pause no longer keeps the graphics card busy.**
  - In pause, the spectrum went on transforming the last 85 ms of music thirty
    times a second. The scene never saw the silence that puts it to sleep, so it
    redrew forever.
  - A stream that stops is now silence: the past drains out, and the scene goes
    to sleep about 34 s into the pause.
  - GPU use in pause went from 36 % to 4 %.
  - Turning the scene off also empties what it had heard, so reopening it no
    longer starts from a fragment of earlier music.
- **Less work for the browser.**
  - Because a line ran one step too early, the skin's tokens were read again on
    every event with sound: thirty forced style recalculations a second.
  - The fade that keeps the title readable over the scene was a CSS mask, which
    cost a full-screen pass on every frame. It is now computed in the shader.
    That pass pays for the extra pixels the bars now cover with their gaps
    closed, so GPU use while playing stays about where it was, around half of
    this laptop's integrated graphics. No frame was dropped before or after.

### Changed — the interface

- **The queue and the history show whole names.** A long title, or a long
  «artist · album», used to end in «…» — in the third column a title has less
  than two hundred pixels, and what was cut was often the part that tells two
  versions of the same song apart. Names now wrap onto as many lines as they
  need, and a word wider than the column breaks instead of spilling out. The
  queue still draws only the rows on screen, now measuring each one: scrolling
  twenty thousand tracks, jumping with the scrollbar, PgUp/PgDn, Home/End,
  dragging and Alt+↑↓ behave as before, and a row moved with Alt+↑↓ stays in
  view even when it is several lines tall.
- Uninstalling a skin, removing a watched folder, disconnecting the Google
  account, forgetting imported plays and deleting an AI profile now ask first,
  and say what is lost; Cancel is the highlighted button.
- The mouse Back button and Alt+← step back one level, like Escape. Alt+← does
  nothing while you type, and one press is one level.
- Favorites with nothing in them say so, with a hint to press the heart.
- The search fields in Explore and Folders no longer draw a box inside a box.
- «Last pass» and «Last save» in Settings drop the seconds and fit beside the
  other numbers.
- The compact and spacious densities now resize text fields, search fields and
  buttons too.
- Nothing in the interface is smaller than 10 pixels.
- The English interface uses English quotation marks.
- Import dialogs show at most fifty missing tracks, with «…and N more»; the
  saved report still lists them all.

### Security

- **rustls-webpki 0.103.16 and webpki-roots 1.0.10.** Two advisories published
  after 3.0.1 (RUSTSEC-2026-0381 and 0382) are in the certificate checks every
  connection of the program goes through: the bundled roots still included
  `emSign ECC Root CA - G3`, and the verifier could accept a certificate path
  through emSign intermediates whose private keys are now publicly known. The
  updates are the patch releases that remove that root and reject those
  intermediates.

### Database

Three migrations, schema 31 → 34, all additive: no table is rebuilt and no
row is rewritten.

- `032_file_illeggibili` — the files the tag reader refused, with their size,
  date and reader version, so they are not reopened until something changes.
- `033_fts_solo_testo` — the trigger that keeps the search index in step now
  fires only when title, artist, album, album artist or genre change.
- `034_brani_da_immagine` — three columns on `tracks`: `immagine` (the audio
  file a track is part of), `inizio_cd` and `fine_cd` (its start and end in CD
  frames, 1/75 s, exactly as the cue sheet gives them). Also `fogli_cue`, the
  cue sheets already read, so an unchanged sheet is not reopened at every scan.
  A track of an image has the path `…\Album.cue|NN`: the `|` cannot appear in a
  Windows file name, so it never collides with a real file.

As with every migration, the library is copied as it was before migrating, to
`rymembra.db.schema-031.bak` beside it. 3.0.1 does not open a library at schema
34; going back means that copy. The internal version of the album tables also
changes, which makes the first scan after updating rebuild them in full.

## [3.0.1] — 2026-10-15

**Same program, new name, and nothing left behind.** The program is now called
Rymembra. A name is the one thing about a program that every other thing is
filed under — the folder where the library lives, the entries in the keychain,
the files in Drive, the extension of a skin — so renaming it was never going to
be a search and replace: whoever has the previous version installed has a
library, accounts and a backup under the old names, and a new name that makes
them start from zero is a worse program, not a renamed one. This entry is about
making sure it isn't.

### Changed — the program is now called Rymembra

The name changes everywhere it can be seen and in every place the program files
something under it: the window, the installer and its shortcuts, the
application's folder (`%APPDATA%\io.github.federicobaratti.rymembra`), the log
(`rymembra.log`), the database (`rymembra.db`) and the copies taken before a
migration (`rymembra.db.schema-NNN.bak`), the entries in the system keychain, the
backup and sync files in Drive's application folder, and the code fence the
Studio's chat speaks in (`rymembra-patch`). The environment variable that points
the program at another data folder is `RYMEMBRA_DATI`; the one the previous
version read is still honoured when the new one is not set.

Nothing else is renamed for the sake of it: the screens, the settings and the
way the program behaves are the ones you already know.

### Added — what the previous version left behind carries over by itself

On the first start after installing, Rymembra finds the data of the previous
version and takes them over, without asking anything. It does this before
opening the log or the database, and in this order of caution: **nothing is
overwritten, and nothing is deleted that is not first safe somewhere else.**

- *Library and settings.* The previous data folder is renamed to the new one —
  an atomic rename when the disk allows it, entry by entry when it does not —
  and the database, its write-ahead files, the log files, the copies taken
  before a migration, the skins and the copies of the profile inside it take the
  new names. The database is renamed last: as long as the old name exists, no
  new code has opened it, so a transfer interrupted halfway simply resumes at
  the next start. Cover art and drafts keep their place.
- *Accounts.* The secrets in the keychain — the Google Drive tokens, the
  scrobbling credentials, the keys of the language models — are read from the
  old entry the first time they are needed, written to the new one, and only
  then removed; if the write fails, the old entry stays where it was. Forgetting
  an account removes both, so one you disconnected does not come back.
- *Drive backup and sync.* The library, skins, drafts and device documents
  already in Drive are recognised under their old names and renamed in place at
  the next pass: same file, same content, no new upload. If both a new and an
  old copy exist, the new one wins and the old is removed only when an identical
  one is kept. A device that has not been updated yet does not see the renamed
  documents until it is.
- *Studio conversations.* The ones saved with the previous code fence are still
  read; the model is only taught the new one.
- *If the new folder already holds a library*, it wins and the old one is left
  exactly as it was. *If the previous version is still running*, its database is
  open: Rymembra says so, closes without touching anything, and asks you to close
  the other one — also from the icon next to the clock — and open Rymembra again.
- *A data folder you chose yourself* (through the environment variable) is never
  moved; only the files inside it take the new names.

### Changed — the installer removes the previous version

Installing used to leave the previous version in place next to the new one: two
programs, two entries in *Apps & features*, two sets of shortcuts. The installer
now uninstalls the previous version itself, silently and before it copies a
single file, keeping everything it kept in the data folder. It needs no
administrator rights: it looks for the old program among the current user's
installed programs only. If that program is open, the installer started by the
update check waits ten seconds for it to close, and a graphical one asks you to
close it, in Italian and English; if it stays open, Rymembra is installed anyway
and the old version is left for *Apps & features* to remove. The shortcuts and
the entry in *Apps & features* of the previous version go with it, and
Rymembra's shortcuts take their place — in the Start menu, and on the desktop
where the previous version had one — also when the installer is the one started
by the update check, which otherwise only refreshes shortcuts that already
exist.

### Changed — skins and profiles: `.ryskin` and `.ryprofile`

Skin packages are now `.ryskin` files and profile archives `.ryprofile`, and
that is all the program writes. Files with the extension of the previous version
still import — from the file dialogs and by dragging them onto the window — and
so do profile archives written by it, whose manifest carries the previous name.

### Security

- **rustls 0.23.46.** Four advisories published after 3.0.0
  (RUSTSEC-2026-0346 to 0349) are in the TLS library every connection of the
  program goes through: session secrets in a `Debug` output, data sent to the
  wrong server after a rejected Encrypted Client Hello, a certificate
  decompression that could allocate a gigabyte before authentication, and later
  connections downgraded to classical key exchange by an unauthenticated reply.
  The update is the patch release that fixes them.
- **Three advisories on `zip` that do not apply** (RUSTSEC-2026-0367 to 0369)
  are written in `deny.toml` with the reason. They are all in the extraction of
  a whole archive to disk, which Rymembra never does — skins, profiles and
  account archives are read entry by entry — and which the updater does only to
  a package whose signature it has already verified; the Unix permissions they
  are about do not exist on Windows.

### Database

Migration `031_sorgenti_rymembra` (schema 30 → 31) rewrites the prefix that an
import from an account archive puts in front of the source identifiers it
makes up — in the wish list (`desiderati.source_id`), in imported playlists
(`playlists.source_playlist_id`) and in the import reports
(`import_reports.source_id`) — from the previous version's to `rymembra:`, so
that importing the same archive again recognises the playlist it already made
instead of creating a second one. A row that would collide with one already
written under the new prefix is dropped: the new one wins. The migration is
idempotent.

**Going back costs a copy of the database**, as for every migration: 3.0.0 opens
schema 30 and refuses 31 with `db.versionAhead`. Rymembra takes that copy itself
before migrating — `rymembra.db.schema-030.bak`, beside the database — and
putting it back in place of `rymembra.db` returns to the library as it was on
the day of the update; what was played, rated or added afterwards is not in it.

## [3.0.0] — 2026-10-13

**A leap, not a step.** 3.0 began as the release in which a skin can move — the
third line of `TODO.md` — and that work is one of the sections below. Then the
rest of the program was read again from one end to the other by six audits run
side by side — audio, library and database, skins and Studio, interface,
backend and network, dependencies and CI — looking for what 2.4 did wrong
without anybody noticing. They came back with about a hundred and fifty
findings; the worst were checked by hand before anything was touched, and every
area was then tried on a real build — a library on a real SMB share, a real
loopback recording of what reaches the speakers — not only by the tests.

What came out is grouped by area below, each section opening with the failure
it fixes in the words you would have used. Four things are new rather than
mended: **every track at the same loudness**, measured where the tags say
nothing; **lists without pages**, so fifty thousand tracks scroll like fifty;
**Folders the way foobar2000 shows them**, files and all; and **folders that
watch themselves**, so a copied album enters the library without a scan. Four
old lines of `TODO.md` close here too: the Folders view (#2), metadata that
survive an edit made elsewhere (#5), a library on a NAS or a mapped drive (#9)
and an update check at every start (#10).

### Added — every track at the same loudness

«Normalize volume» in 2.x read `replaygain_track_db` and, when a file had no
such tag, did nothing. In a real library the tags are the exception: whoever
never ran the collection through a dedicated tool had the column empty
everywhere, and the switch sounded the same on and off. A disc remastered in
2010 arrived ten decibels above one from 1975, in the same queue.

Rymembra now **measures** every track the way broadcasters do, with EBU R128: the
integrated loudness in LUFS and the true peak. The measurement runs in a second
pass of the sound analysis that was already decoding every file, on two
threads, only while nothing is playing — two minutes after the window opens,
and after a scan once two quiet minutes have passed — so it never competes
with what you are listening to. Tags still win when they are there: ReplayGain
and R128 tags are read, and the measurement fills the gaps.

- *Track, album or automatic.* Album mode plays a record at the level its
  mastering chose, quiet tracks quiet; the album's loudness is the
  duration-weighted energy mean of its tracks, its peak the highest of them.
  *Automatic* uses the album value while you are listening to an album in
  order, and the track value everywhere else.
- *No clipping.* A track raised to the target is never raised past its own
  peak, and a soft limiter above −1 dBFS catches what is left — a loud track
  made louder no longer turns into square waves.
- *A target you choose*, in Settings → Playback, next to how far the analysis
  has got.
- *The volume slider follows your ears.* Its curve is now perceptual (cubic)
  instead of linear amplitude, so the first half of the slider is no longer
  where everything happens. A volume saved by 2.4 is converted, not reset.

### Added — fifty thousand tracks, no pages

Tracks, Favorites and Search loaded two hundred rows at a time as you
scrolled. The scrollbar grew under your thumb; «Select all» selected what had
arrived, and the commands acted on those two hundred under a bar that said so;
dragging the thumb to the bottom meant waiting for every page in between; and
leaving a view and coming back started it again from the top.

- **The scrollbar is the whole list from the first moment.** A view knows its
  length before its rows arrive, and only the rows on screen are asked for:
  dragging to the bottom of fifty thousand tracks asks for the last page, not
  the ones in between. A row that has not arrived yet is a placeholder of the
  same height, so nothing jumps when it does.
- **Views stay where you left them.** Tracks, Favorites, Albums and Artists
  keep their scroll position, focus and selection when you go elsewhere and
  come back, and while hidden they do no work at all.
- **«Select all» is the whole view**, in the order you see it — and playing a
  track from Tracks, Favorites or Search queues the whole view, not the rows
  that happened to be loaded.
- **Albums and Artists** are windowed grids too, where the arrow keys move in
  two dimensions and Home and End go to the ends. The alphabet index jumps to
  the right place. Covers in the grids are sharp on high-DPI screens — a
  320-pixel version is made on first use, the full image is used at 200% —
  and a cover file that has gone missing shows the placeholder instead of a
  broken-image icon.
- **Faster underneath.** After a scan only the albums and artists it touched
  are rebuilt: on fifty thousand tracks, 415 ms after every scan became
  nothing when nothing changed and 18 ms for one changed track. Smart playlist
  counts are kept until the library changes, instead of recounted at every
  opening of the sidebar; dropped files are looked up by an index; and the
  heavy reads no longer run on the thread that answers the window. Building
  this turned up an old defect in the full rebuild — album keys remapped pair
  by pair could chain and file tracks under the wrong album — now fixed and
  tested.

### Added — Folders, the way foobar2000 shows them

`TODO.md` #2. The Folders view showed folders, and a folder could only be
played whole.

- **Files are leaves of the tree**, after the subfolders, in natural order:
  «2» before «10», «CD 2» before «CD 10». The order a folder plays in follows
  the same rule.
- **A panel beside the tree** lists the tracks of the folder under the cursor,
  with or without its subfolders, with everything the track list has: hearts,
  ratings, the context menu. Below a certain width it moves under the tree.
- **A filter** above the tree searches all of it, not only what is open,
  ignoring case and accents, by file name and by title. It opens the folders
  around what it finds and hides the rest; Esc puts the tree back as it was.
- **Select several folders and files** — Ctrl, Shift and Space, as in the track
  list — and play them, queue them, play them next or add them to a playlist,
  or drag them onto the queue. Double-clicking a file plays its folder,
  starting from that file. «Show in folder» works on folders as well.
- **Keyboard and screen readers.** One Tab stop for the whole tree; the arrows
  open and close; Space now selects (it used to open). Screen readers hear a
  multi-select tree whose files are leaves.

### Added — folders that watch themselves

An album copied into a music folder, renamed there or deleted from it now
enters or leaves the library on its own, a few seconds later, without
pressing «Scan». On local disks Rymembra listens to Windows' change
notifications, waits for two seconds of quiet and rescans only the folders
that changed — with the safety of every automatic scan: if it would remove
too many tracks at once it removes nothing, and the next «Scan» asks. On
network shares and mapped drives, where Windows does not always tell, «Also
network folders» looks at the folders' dates every five minutes; it is off by
default, because it keeps a NAS awake. Both switches are in Settings →
Folders and scanning and take effect without a restart.

The scan after downloads now looks only at the download folder, and when
another scan is running it waits its turn instead of being skipped — 2.4 left
the new tracks out until the next scan. A «Scan» pressed during an automatic
one waits for it instead of answering «busy».

### Added — skins that move: format 2 and Skin Studio 3

The third line of `TODO.md` said
«animate any component», and the format could not do it. A skin could declare
eight animations of up to six keyframes, bind them to five triggers, move them
within a few pixels and never loop; the Studio edited them through a panel that showed the player at
the bottom of a window that had not had a bottom player for two releases. The
honest answer was not a bigger panel. It was a new version of the format, a
window that tells a skin what is happening in it, and a Studio rebuilt around
both. This is that answer, and it is a major because the format changed: see
«The number» below.

**Skin format 2.** What a part can say about itself grew in four directions.

- *When*: ten states instead of five — hover, pressed, selected, current, open,
  checked, playing, paused, focus, disabled, emitted in that order so a later
  one wins — and five triggers that are not states: `enter` and `exit` (a
  panel, a menu, a toast appearing and leaving), `share` (a cover flying from
  the grid to the album page), `inView` (scrolled into view) and `change` (the
  title of the track in the column, the moment it becomes another). The window
  now emits what these need: `data-playing` and `data-paused` on the player,
  the column and the covers of whatever is playing, `data-open` on the open
  navigation and folders, `--indice` on the items of a list so a skin can
  cascade them, `data-cambio` where content changes.
- *How*: a keyframe can translate by up to 400 px, scale up to three times,
  rotate by two full turns, skew, blur, change brightness, saturation and hue,
  change the background, text and border colours and the shadow, and clip to an
  inset, a circle or a polygon.
- *How long*: `iterations: "infinite"` is allowed — on state triggers only, so
  a record can turn while music plays and never while a panel opens. The
  reason 2.3.1 gave for refusing it was that the rules which stop an endless
  animation under «reduced motion» had to be written by hand; the compiler now
  writes them itself for every animation it emits, under the system setting,
  under the application's own and under «none», and a skin cannot opt out.
- *How much*: the fixed caps (eight animations, three triggers per part, ten
  animated parts) are gone. In their place is a cost budget — 10 for a part's
  surfaces, 16 for its motion, 96 for the whole window — where exceeding it is
  a warning in the Studio, and exceeding it **twice over** refuses the
  installation (`skin.overBudget`). Hard ceilings remain only against abuse:
  64 animations, 12 keyframes, 16 iterations.
- *How safely*: an animation that flashes — opacity, brightness, colour,
  background or filter changing with a half-cycle under 333 ms, looping or
  repeated more than three times — is refused, whatever else the skin says.
  It is the WCAG 2.3.1 threshold for seizures, and it is not a style choice.

A part also gained a shadow, a focus ring, a border style, a radius per corner,
a font family, size and line height, a filter stack on the element itself (what
format 1 called `filter` was the backdrop, and is now called that), and a
`before` layer behind its content next to the `after` layer it already had.
A skin can ship **its own fonts and images**, served to the window from the
package through a new `rymembra-skin` protocol; the address is written only by
the compiler, from a name it has already validated, so a manifest cannot point
anywhere else.

**Themes are symmetric.** Format 1 had a dark base and an optional light theme
that could flip tokens and nothing else — which is how a skin written in this
program's own Studio painted the Settings page black on black in the light
theme, as the 2.4.0 entry recounts. A format 2 skin declares its base
`scheme`, dark or light, and a `variant` for the opposite one that may
override tokens, palette, patterns **and parts**.

**Fifty new parts, and no more borrowed ones.** The registry goes from 51 parts
to 101: the window controls, the sidebar and its brand, the column with its
header and cover, the now-playing strip, the queue panel and its rows, the
toast stack, the veils, the EQ panel, menu items, the page content, the search
field, the back button, the cards of the grids and of the Home shelves, the
artists page, the Folders tree, the Explore rows, the badge, the heart, the
stars, the volume, the first-run screen and more. Several surfaces used to
wear somebody else's class: every card in the grids and on Home was a
`list-row`, the queue was a `glass-modal`, the equalizer a `menu-pop`, the
column's cover a `hero-art` — so a skin could not round the cards without
rounding the rows. Each now has its own name.

**Widgets stop painting themselves twice.** A widget's wrapper in the layout
carried its part's class, and so did the component inside it: the player, the
queue, the selection bar, the transport, the scrubber, the navigation and the
header each received the skin's opacity, border and layers twice. The wrapper
no longer carries it. A skin that had compensated for the doubling — halving an
opacity until it looked right — will now look lighter than before, and is
worth a second look.

**Format 1 skins keep working.** A format 1 document is migrated as it is read,
by the core, every time: `capabilities.light` and `themes.light` become
`scheme: "dark"` and `variant.tokens`, a part's `filter` becomes `backdrop`,
`layer` becomes `after`, `states.active` becomes `current`, `animations`
becomes `motion`, `routeTransition` becomes `motion.route`, `layout.player`
and `layout.sidebar` become the shell they describe, `capabilities.mobile` is
dropped. And so that nothing changes on screen, the migration **copies** what
the split classes used to inherit: the style of `list-row` onto the five kinds
of card, `glass-modal` onto `queue-panel`, `menu-pop` onto `eq-panel`,
`hero-art` onto `column-art`. Before the core was touched, the CSS that Plain
and Sala compiled to under format 1, and a set of real drafts, were frozen as
golden files; a test compares what the migrated documents compile to against
them, rule by rule, admitting only the renames and additions listed here.

Installed packages are not rewritten on disk. A draft is: opening a format 1
skin in the Studio writes the draft in format 2, and the text it had before is
kept in a snapshot marked `migrata`.

**Built-in skins.** Plain, migrated. **Vinile**, new: ivory paper, ink and a
red label on a light base with a dark variant for the evening; the record in
the column turns while music plays and stops where it is when you pause, and
the cards come in one after another. **Neon**, new and dark only: cyan and
magenta over a violet night, scanlines, cards that light up in sequence. Sala
is gone — its format 1 source stays among the golden files the migration is
tested against.

**The window moves with the skin.** React is at 19.3, and panels, menus,
dialogs, toasts, the queue, the column, the selection bar, the tour and the
first-run screen enter and leave through `<ViewTransition>` when — and only
when — the skin declares an animation for them. Page changes go through a transition typed as a route,
and the cover you click in a grid can fly to the album page. The hand-written
`view-transition-name` rules in the application's stylesheet are gone. The
Folders page stopped using `aria-selected` for its keyboard cursor — it marked
a position, not a selection, and it would have lit up the new `selected`
state on the wrong row.

**Skin Studio 3.** The editor is rebuilt from the ground up as one workspace,
the way a drawing program is laid out, instead of four separate views:

- *on the left*, the parts grouped by area, marked when repainted or animated,
  with the window's layout tree beneath them — drag to rearrange, prefabs
  editable in place — and, in a second tab, the variables: tokens, palette,
  patterns, easings, fonts, images and ready-made presets;
- *in the middle*, the canvas: the **real pages of the application**, running on
  sample data — never your library — at three window widths, with a bar that
  forces a state (hover, pressed, playing…) on the selected part, a probe that
  names whatever is under the pointer, zoom, and a sample transport so that
  whatever should turn while music plays turns. Clicks, keys and drags on the
  canvas are stopped before they reach anything: a click there never plays a
  track;
- *on the right*, the inspector of the selection in four tabs — style, states,
  motion, code — with typed controls: colours with alpha and an OKLCH picker,
  shadows as sliders, filter stacks, radius per corner, the before and after
  layers, and the cost of the part against its budget;
- *at the bottom*, a dock with a **timeline** — tracks per property turned into
  the format's keyframes, scrubbed and played with the Web Animations API — the
  problems, each with «go» and, when the core has a suggestion, «fix», and the
  code: the whole document in **CodeMirror 6**, with completion driven by the
  format's own registry, errors underlined at the line and column the core
  reports, the compiled CSS and a diff.

Also new: a **palette generator** that builds the eighteen colour tokens from a
colour or from the cover that is playing and corrects every checked pair until
it reaches 4.5:1; **«Try on the app»**, which dresses the real window in the
draft and gives it back with Esc; labelled undo steps («Radius of card: 14px»)
two hundred deep; Ctrl+S saves and takes a snapshot, Ctrl+K finds a part.
Ctrl+Z and Ctrl+Y belong to the document only outside text fields: in a field
they undo what you are typing.

**The chat learned the new format, and got a memory.** The instructions sent to
the model are now built from the registry — every token, part, state, trigger,
keyframe field with its range, ready-made animation and budget — instead of a
list copied by hand that knew nothing about motion. What is selected in the
Studio travels with the question, so «make this rounder» means the part you are
looking at, in the state and theme you are looking at. The document goes out
**light**: the sections the question, the selection and the open errors name,
plus a list of what was left out so the model does not declare it again; older
turns are summarised past a threshold. With «Preview» switched on, each
question also carries a snapshot of the canvas for models that read images —
sample data only, made in the window with no library and no native code. The
conversation is saved next to the draft, shows the tokens each turn cost and
the running total, and the changes a reply made are listed value by value —
`parts.card.radius → "18px"` — each one a link to the thing it names.

**Fixed in the Studio.** «Save and use» dropped the package's `preview.png`
and `assets/`. «Discard draft» deleted the snapshots too, the safety one taken
before a migration included; snapshots now live in `skin/istantanee/<id>/`,
where discarding a draft does not reach. Errors from saving and exporting were
shown behind the Studio, where nobody could see them. The application's
keyboard shortcuts and file drops stayed active while the Studio was open. An
edit made less than a second before closing was lost, and undoing back to the
original left the previous version of the draft on disk. The preview borrowed
any token a skin did not declare from the skin you were wearing, and a skin's
`@keyframes` could collide with the application's. `layers: true` on the
large covers could never have worked: the class sits on an `<img>`, and images
draw no pseudo-elements. In the core, one message said `text` where the field
is `textColor`, the default of `corners` disagreed with itself, and the
parameters of radial and conic gradients left out `at` and `size`.

**And it no longer loses work.** An installed skin that stopped passing
validation — a hand edit, a stricter rule — used to vanish from the list
without a word; it is now listed as «To open in the Studio», and opening it
shows its text and its errors instead of refusing. «Create theme» started from
nothing and failed on any skin with fonts or images; it now starts from the
base draft and copies its assets. Changing a skin's id and saving is one step
that renames it, refused when an installed skin already has that id — before,
the rename and the save were two commands and a failure between them left two
half-skins. Leaving the Studio waits for the save to succeed. Drafts, the
chat, snapshots and packages are written atomically, so a crash mid-save
leaves the previous file and not half of the new one, and the package writer
enforces the same limits as the reader: a skin the Studio exports is a skin
Rymembra accepts. Validating and compiling run off the window's thread with a
cache keyed by the text, and a skin's images and fonts are served from a cache
with an `ETag` instead of being read from the package at every request — the
Studio stays smooth on a large skin. The format 1 migration no longer turns a
`themes.light` block into a light variant when the skin never declared
`capabilities.light`, which is what format 1 itself did with it.

**Under the hood.** The window's TypeScript has tests now — the Studio's store
and history, the patch engine, diffs, the layout tree, colours, keyframes, the
chat's prompt and its saved format — run by `node --test` with no dependency,
inside `npm run verify`; CI moves to Node 24 to run them. `THIRD-PARTY-NOTICES.md`
now lists the npm packages that ship inside the window (React, CodeMirror,
Lezer, Tauri's API) next to the crates, with their license texts.

### Fixed — a library on a NAS or a mapped drive

The ninth line of `TODO.md`: with the music on a network share, Rymembra said
«the database refused the request». It was several failures wearing one
message, and each is now its own.

- **A scan no longer deletes what it could not read.** A subfolder the share
  would not list for a moment — while the root answered — made every track
  under it look gone, and the next scan deleted them, with their ratings,
  hearts, play history and places in playlists. Tracks under a folder that
  failed to list, or files that failed to open, are now *not verified*, never
  *gone*; Settings names the folders that could not be read. A file whose tag
  reader crashes is told apart from one that timed out, so three malformed
  files no longer make a whole folder look unreachable.
- **Removals ask first.** A manual scan now computes its plan before applying
  it, and when it would remove more than a handful of tracks, or a suspicious
  share of the library, it shows them and asks: «Leave them» changes nothing,
  «Remove» does. Automatic scans never remove that many on their own.
- **And what is removed can come back.** Before a track's row is deleted, its
  play count, rating, heart, play history and its place in every playlist are
  set aside under the key of its raw tags for ninety days; when the same file
  returns — the share comes back, the disk is plugged in again — all of it
  returns to the new row, in the same spot of the same playlists.
- **Deleting from disk on a share** has no Recycle Bin behind it: Windows
  deletes for good. 2.4 called it «Move to Recycle Bin» all the same. Rymembra
  now recognises network paths, mapped letters included, and asks for an
  explicit «delete permanently».
- **A letter and its UNC path are the same folder.** Replacing `Z:\Music` with
  `\\nas\music` (or back) offers to move the library over instead of
  re-importing it; nested roots are collapsed; a rename that only changes
  capitals is a rename, not a removal and an addition.
- **Database errors say what they are**: a full disk, a denied permission, a
  track that no longer exists and a duplicate each have their own message,
  and the diary records the extended SQLite code with the detail. «The
  database refused» is left for real defects.
- **The first play after starting, with the NAS still asleep.** Windows
  reconnects a mapped letter lazily, and the first plays on `Z:` failed with
  «network unavailable» while it did. Rymembra now wakes the shares as soon as
  it starts, gives a file on the network fifteen seconds to open instead of
  five, opens one track at a time however many times play is pressed, and
  when the share is still asleep the error bar keeps its «Retry» — which now
  works. Windows' «remembered but not connected» (error 1201) and eight other
  network codes are recognised as the network, not as a missing file.
- **A whole drive is a network folder too.** `Z:\` added as a folder was
  taken for a local disk — `Z:\Music` was not — so it was watched with change
  notifications a share does not send, and the watching thread hung for a
  minute every minute while the NAS slept. Settings now also counts the
  network folders it is not watching, instead of leaving them out.
- **A watch that dies says so.** When Windows drops a watch — the share goes,
  a USB disk is unplugged — Rymembra used to go on calling the folder
  «watched». It now notices within a minute, tries again, falls back to the
  five-minute check when network folders are on, and when the watch is back
  it looks again at what changed in between.
- **Nothing waits on the share with the library locked.** Undoing the
  automatic enrichment re-read the tags of every enriched file, and a restore
  from Drive checked every folder, while holding the library: with the NAS
  asleep, scans, play and every click queued behind them and the window gave
  up after four seconds with «database busy». The files are now read first,
  outside.

All of this was tried on a library served from a real SMB share, both as
`\\server\share` and through a `net use` letter, with a subfolder denied,
two thirds of the files made to disappear and return, case-only renames and
deletion from the share.

### Changed — playback, from the decoder to the speaker

- **Gapless across sample rates.** A 44.1 kHz album on a 48 kHz output had a
  click at every join: each track was resampled on its own, and the
  resampler's delay was neither trimmed at the start nor flushed at the end.
  One resampler now runs across the join, and the residue at the seam on a
  recording of the output went from 0.069 to 0.0016 — under what is already
  in the files.
- **Stereo on a 5.1 or 7.1 system** put the right channel on the centre, the
  LFE and the surrounds. Left and right now go to front left and right and
  the rest is silent; mono goes to both fronts; 5.1 folded to stereo uses the
  ITU coefficients.
- **Seeking is exact** to the sample, not to the packet; chained Ogg streams
  play through; the decoder (symphonia 0.6.1) is faster and handles the
  encoder-delay tags that gapless MP3 needs.
- **Pause, resume and seek fade** over a few milliseconds instead of cutting,
  so they no longer click, and the sleep timer fades out over six seconds
  instead of stopping mid-phrase.
- **Changing the output device keeps the track and the position.** The output
  follows the Windows default device, survives headphones being unplugged,
  and opens 24-bit formats.
- **An output you chose that disappears pauses and waits.** With an output
  chosen in Settings, unplugging it — or Bluetooth headphones dropping —
  moved the music to the default device, that is the speakers, although the
  setting promised the opposite. The music now pauses and the bar says it is
  waiting for that output; when the output comes back the music resumes, if it
  was playing and less than thirty minutes have passed. «Reopen», or pressing play, plays
  wherever it can and says where. With «System default» the music follows
  Windows, as before.
- **Play/Pause with the output lost** did the opposite of what it showed: the
  window said «play» and the media key paused. Play now reopens the output
  and plays, from the window, the media keys and the taskbar alike.
- **«End of this track» switched itself off only by playing.** Stopping left
  it set, and the next day the music stopped again after one track.
- **The sleep timer's fade ended with a blip**: in the milliseconds the stream
  takes to close, the volume rose back towards full. It now stays silent.
- **At startup** the media overlay, the tray and the taskbar buttons knew
  nothing of the restored queue until the first play, and a saved queue that
  could not be read took volume, equalizer, normalization and crossfade with
  it. Both are fixed.
- **After a change of output** the next track, already prepared for the old
  output's sample rate or channels, could play at the wrong speed; it is now
  prepared again.
- **Crossfade and repeat-one**: seeking in the second half of a crossfade no
  longer overwrites the next track, repeat-one counts plays instead of
  comparing ids, and the equalizer forgets its filter memory when it is
  switched back on instead of releasing a thump.
- **The audio thread only does audio.** Saving the queue, writing plays to the
  database, scrobbling and updating Windows' media controls used to happen on
  the thread that feeds the speakers, and a slow disk was a dropout. They now
  run on threads of their own.

### Added — what the file actually is, from the decoder

The line under «Now playing» (`TODO.md` #1) now reports what the **decoder**
is playing — the real codec inside an `.m4a`, the bit depth, the channels, the
average bitrate — and not what the database remembered of the file. A FLAC
from the Internet Archive that streams as MP3 says MP3. Hovering it says when
the output is resampling: «Resampled from 44.1 kHz to 48 kHz».

### Changed — Windows: the PC sleeps, the media overlay knows the track, the taskbar has buttons

- **Rymembra no longer keeps the PC awake.** The audio stream was started once
  and never paused, and Windows treats an open stream as «playing»: with
  Rymembra open, the PC never went to sleep. The stream now sleeps after thirty
  seconds of pause or stop (one second on Bluetooth, see the next point) and
  wakes on the next play.
- **Pausing lets go of Bluetooth headphones.** Multipoint headphones paired
  with the PC and a phone at once (Huawei FreeBuds and the like) stayed with
  the PC for as long as the stream kept running in silence after a pause, so a
  video started on the phone in that time came out of the phone's speaker. On
  a Bluetooth output the stream now sleeps one to two seconds after the pause,
  and the headphones are free to follow the phone. Wired, USB and HDMI outputs
  keep the thirty seconds: an HDMI or optical receiver loses the start of the
  music every time the stream restarts. The log's audio line now says
  `bluetooth=sì|no`, at startup and whenever the output is reopened.
- **Previous, Play/Pause and Next under the taskbar preview**, as in
  foobar2000: hover Rymembra's taskbar icon and the three buttons sit under the
  window's thumbnail. They do what the tray menu does, the middle one turns
  into Pause while music plays, the tooltips are the tray's labels in the
  interface language, and the icons are drawn at the system's scale in the
  colour of the taskbar's light or dark theme. They come back when the window
  returns from the tray or Explorer restarts. This needs talking COM to the
  taskbar, which no maintained dependency does for us, so it is the one place
  in Rymembra with `unsafe` code: a module of its own crate, `rymembra-barra`,
  declared as the single exception next to `unsafe_code = "forbid"` in the
  workspace manifest. No new package enters `Cargo.lock`.
- **Windows' media overlay** (the one the volume keys open) lost the title and
  artist of every track with a cover: the cover's address was handed over in
  a form Windows could not open, and the whole update was dropped with it. It
  now shows title, artist and cover, its buttons work, and it is cleared when
  the queue ends.
- **The tray menu** has Play/Pause and Next, and shows what is playing.

### Changed — streams that wait instead of failing

A stream that stalls now says so: the time stops and reads «Waiting for
data…» instead of running ahead of the sound. Pausing, stopping or seeking
interrupts a read that is waiting on the network instead of waiting for it to
time out. Requests are retried with growing pauses; a server answering
`Content-Range: …/*` no longer has its chunk size taken for the file size;
and read-ahead that failed once is tried again later instead of being off for
the rest of the track.

### Changed — the database looks after itself

Before every migration Rymembra now takes a copy of the database next to it —
`rymembra.db.schema-027.bak` for the one 3.0 migrates from — and keeps the last
two. It checks the file for damage a minute after starting (`quick_check`, a
fifth of a second) and keeps the planner's statistics fresh (`PRAGMA
optimize`). The cover cache can be cleaned from Settings, which now shows its
size, and covers are decoded with limits, so a malformed image cannot take
all the memory.

### Changed — your metadata survive an edit made elsewhere

`TODO.md` #5. When a file is changed by another program, the fields Rymembra
enriched are put back if the raw tag they came from did not change, and the
track goes back into the enrichment queue if it did — 2.4 replaced
everything with what the file said. «Reread all tags» does it for the whole
library. Tags are normalised (NFC), so an «é» written as one character and one
written as two are the same album, and smart playlists compare text the same
way. Lyrics are no longer written as `.lrc` files beside your music unless you
ask for it in Settings: the library is where they live.

### Changed — Google Drive, updates, and the work in the background

- **Updates (`TODO.md` #10).** Rymembra checks once at every start, ten seconds
  after the window is ready, and if there is no network it tries again after
  one, five and fifteen minutes. A download that goes a minute without a byte
  stops and says so, and can be cancelled. The update now runs the same
  shutdown sequence as closing the window, so the queue and the position are
  saved before the installer starts.
- **Drive.** Restoring a backup with a skin between 10 and 20 MB failed as a
  whole — the HTTP client stopped every body at 10 MB; Drive now has its own
  25 MB ceiling, and a package that will not come down is listed as missing
  instead of stopping the restore. Interrupted uploads resume, a full Drive
  says so in its own words, disconnecting forgets the credentials, and two
  devices syncing at once no longer leave duplicates. Builds without a Drive
  client — the ones published here, deliberately — now explain why the button
  says «not configured»: see the README.
- **Sync between devices** could lose a track added to a playlist, or a folder
  added, while a pass was on the network — up to two minutes: the pass
  rewrote them from what it had read before. A pass that finds the library
  changed in the meantime now applies nothing and runs again shortly after.
- **Scrobbling.** If the queue could not be updated after a batch was sent,
  the same batch went out again and again until the service answered «too
  many requests»; the pass now stops. Correcting a typo in the Last.fm key no
  longer throws away the plays queued while offline — only «Disconnect» does.
  The Scrobbling panel's counts follow what the background sends.
- **Big libraries.** «Play all» on more than 32,766 tracks left the queue panel
  empty with a database error, and so did removing that many from the
  library. Enrichment and «Correct» rebuilt every album and artist with the
  library locked, which on a large library outlasted the window's patience:
  hearts, ratings and playlists failed with «database busy». They now rebuild
  only what they touched.
- **A profile from another computer** with a path differing only in capitals
  made a second row for the same file, and the next scan removed it — with
  the imported plays and ratings. It now merges into the row already there.
- **Background threads are watched**: one that crashes is restarted and the
  diary says so, and long jobs — connecting Drive, syncing, listing AI models,
  sorting dropped files — no longer run on the threads that answer the
  window. Connecting Drive can be cancelled.
- **Privacy.** The diary writes `%APPDATA%` instead of your user name in
  paths, structures that hold tokens and keys print without them, and the
  sign-in page that answers the browser no longer takes a reply with the wrong
  `state` for an answer — it turns it away and keeps waiting for the right
  one.

### Changed — dialogs, the keyboard and screen readers

Every dialog in 2.4 handled focus in its own way. «Import from a link» let Tab
walk out into the page behind it; selecting the text of a field by dragging
and letting go over the dark veil closed the dialog and threw away what you
had typed; Ctrl+L opened a second dialog over the first; and a screen reader
could still wander through the whole window under a dialog that looked modal.

- **One way for every dialog.** Focus goes in, Tab and Shift+Tab stay in, Esc
  closes, and focus returns to the button that opened it. The page behind is
  inert for the mouse, the keyboard and screen readers, and the veil closes
  only on a click that starts and ends on it. Under a dialog the only
  shortcuts left are zoom and full screen. Context menus take focus on their
  first item, and Tab closes them.
- **The last dialogs on their own.** The smart playlist editor, Account,
  Restore and the lyrics choice still closed — losing the work — when a
  selection was dragged out onto the veil; they now behave like the rest.
  The equalizer panel keeps focus inside it as a dialog should.
- **After importing a profile** its language and «reduce motion» apply at
  once instead of at the next start, and the skin list marks the right skin
  «in use»; a restore from Drive refreshes the playlists and wears the
  restored skin. Choosing a skin and moving the mouse out of the list at once
  could leave the old skin on screen with the new one marked «in use».
- **Deleting a playlist can be undone.** It goes at once, and a notice with
  «Undo» stays for ten seconds: undo puts it back with its tracks in their
  order. The undo is kept in memory for a minute, so closing Rymembra makes the
  deletion final.
- **«Create» in «Add to playlist» is one step.** It was two: if the second
  failed, an empty playlist was left with the name you had just chosen, and
  that name — now taken — made the next attempt fail with «already exists».
  Now the playlist is born with its tracks or not at all. An error is read out
  inside the dialog; a success is said in the notice bar, including how many
  of the selected tracks were no longer in the library.
- **Long lists by keyboard.** Page Up and Page Down, Home and End, Ctrl+Home
  and Ctrl+End in the track lists, in the Albums and Artists grids — where
  Page Down stays in its column — and in the queue. **Ctrl+A** selects the
  whole view (2.4 had no such shortcut). A list has one Tab stop, and it
  follows the scrolling: scrolled far from the row you were on, Tab lands on a
  row you can see instead of one that is no longer drawn.
- **Any keyboard layout.** Shortcuts are still matched by the letter a key
  types, so Ctrl+Z is the Z wherever your layout puts it; but when the key
  types a letter outside the Latin alphabet, its position is used instead.
  On a Russian or Greek layout Ctrl+F opens the search again, and on a French
  one Ctrl+0 resets the zoom.
- **Numbers and plurals in your language.** Counts are written the way your
  language writes them — 53.002 in Italian, 53,002 in English — everywhere,
  and singular and plural follow the language's own rules instead of a
  hand-written «one or more».
- **Screen readers.** A scan is announced when it starts and when it ends,
  not at every step; titles, artists and albums in right-to-left scripts are
  read and shown in their own direction; covers next to their title no longer
  read the title twice. A skin whose focus ring would be invisible against its
  own surfaces — under 3:1 — is reported by the Studio and asks for
  confirmation before it is worn, like a skin with unreadable text.
- **A damaged database says so, everywhere.** When the check a minute after
  start finds damage, a notice stays at the top of every view, says what to
  do — export the profile, then put back the copy taken before the last
  migration — and leads to the right page of Settings. It comes back after a
  restart until the database is healthy again.
- **A scan survives a reload of the window.** The progress bar of a scan
  started before the window was reloaded used to stay at «in progress»
  forever; the window now asks where the scan has got to and follows it to
  the end.
- **The guided tour** has fourteen steps, three of them new: the context menu
  of a track (with a real menu open), the Folders view, and the keyboard
  shortcuts. It waits for an open dialog to close before starting, skips a
  step whose element has not appeared within a second and a half, and when it
  ends it puts back the view you were in and the queue it borrowed. Everyone
  sees it once more after the update.

### Security

- **A shared skin could blank the window at every start.** A skin's name went
  into a comment of the compiled CSS, and a skin called
  `x */ :root{display:none} /*` closed the comment and hid everything. The
  compiled CSS now carries no free text at all, and a fuzz test puts
  `*/ { } < ; @ \` in every string field of a skin and checks that what comes
  out is still only the rules the compiler means to write.
- **An imported skin asks before you wear it**, showing its cost, its motion
  and anything that deserves a second look; a flashing skin is refused (see
  above).
- **The window can do less.** Five permissions instead of the default set, a
  stricter content security policy (`object-src`, `base-uri`, `form-action`
  and `frame-ancestors` closed), and exports that check where they write and
  with which extension.
- **Network clients.** The AI key is bound to the address it was written for:
  changing the address asks for the key again instead of sending it to the new
  one. The AI, sign-in and scrobbling clients follow no redirects, Drive
  follows two at most and only to Google, and a stream's redirects must lead
  to a catalog Rymembra knows. HTTPS certificates are checked against Windows'
  own store.
- **SQLite 3.53.2**, which closes CVE-2026-11824 in FTS5 — reachable here
  through the database of an older Rymembra opened by the importer. Tauri 2.12,
  lofty 0.25 and zip 8 come with it.
- **Updates are bound to their version.** The signature of an update now
  carries the version it was made for, and 3.0 refuses one whose signature
  does not match what the update server announces — so a tampered manifest
  cannot pair a new version number with the installer of an older release.

### Changed — the release pipeline

The key that signs updates no longer sits beside the build: the installer is
built without it, and signed on a clean machine that compiles nothing. Every
action is pinned to a commit and runs on Node 24; the release job uses no
cache, builds with `--locked`, and runs the full verification on the tag
before building. Every push now also checks licenses and security advisories
of the Rust dependencies (`cargo deny`) and of the npm packages that ship in
the window, and the notes the update notice shows are tested so they can no
longer come out empty.

### Changed — the documentation

The Docs page on the site used to explain the Settings, card by card, in four
languages. It is now a technical reference of the program itself, in English:
fourteen chapters — the design rules, the database and its migrations, the
scan, metadata and lyrics, the audio engine, playback, the catalogs, the
network, the online services, skins and the Studio, the window, the desktop
shell, and the build — each entry naming the source files it describes. The
**?** on every Settings card still opens the page at its own entry, which now
says how that part works in the code; the link no longer carries a language.

`strumenti/docs.js` checks the page on every verification, CI included: every
chapter file is loaded, every link and every anchor the Settings can open
lands on an entry, and every source path an entry names still exists in the
repository.

### The number

A major, and the clearest one this project has shipped: `SKIN_FORMAT_VERSION`
goes from 1 to 2, which is the first of the two points the versioning rules at
the top of this file name. Rymembra 3.0 reads every format 1 skin; Rymembra 2.x
refuses every format 2 skin as a format it does not read. A skin exported from
this Studio, and every draft it has opened, will not open in 2.4.

Everything else in this entry — the loudness, the network shares, the audio
chain, the database care — would have been a patch under those rules, however
large. It is here because the format changed, not because of its size.

### Database

Three migrations, all additive: nothing is rewritten and no table is rebuilt.

- `028_statistiche_orfane` — three tables where a removed track's play count,
  rating, heart, play history and playlist places wait ninety days for the
  same file to return, and the triggers that fill and empty them.
- `029_intensita` — `track_intensita`, the measured loudness, true peak and
  measured duration of each track. The gain is not stored: it is derived when
  read, so changing the target never asks to measure again.
- `030_libreria_leggera` — two indexes on `tracks` (the path ignoring case,
  and the effective artist) and `libreria_stato`, a single row: a random
  number that three triggers on `tracks` change at every write, which tells
  the smart-playlist counts when to recount, and the version of the rule
  albums and artists were last rebuilt with. The first scan after the update
  rebuilds albums and artists in full, once.

**Going back to 2.4.0 costs a copy of the database**, as for every migration:
2.4 opens schema 27 and refuses 30 with `db.versionAhead`. 3.0 takes that copy
itself before migrating — `rymembra.db.schema-027.bak`, beside the database in
`%APPDATA%\io.github.federicobaratti.rymembra` — and putting it back in place of
`rymembra.db` returns to 2.4 with the library as it was on the day of the
update: what was played, rated or added afterwards is not in it. The
loudness measurements cost only time to redo.

What does not go back either is the skins: drafts opened in this Studio are
written in format 2 (their format 1 text is in the `migrata` snapshot, which
2.4 cannot see, because it looks for snapshots inside the draft's folder), and
the conversations with the chat stay in `chat.json` files that 2.4 ignores.
Skins installed before the update are still format 1 on disk and still open in
both.

## [2.4.0] — 2026-09-21

**The release that finishes the other half.** Issue #1 asked for two things.
The first — issue templates in English — was done the day after it was opened.
The second was one sentence: «your exe doesn't do live searches and streaming».

That one was half true in a way that was hard to see from outside. Since 2.2.0
the player has known how to play bytes arriving from the network without
writing them anywhere: `rymembra_play::Sorgente` takes a stream, not a path, and
`FlussoHttp` reads a remote file through a sliding window using HTTP `Range`.
Gapless, crossfade, the equalizer and the spectrum all worked on it. What was
missing was not an engine. It was **a place in the library for a track that is
not a file**, and **a screen to search from** — and without those two, the
streaming branch was reachable in the code and unreachable from the interface.
No code path ever wrote a catalog address into `tracks.path`. Both are here.

**Explore.** A seventh entry in the sidebar: type a phrase, press Enter, and the
Internet Archive and Audius answer. Every result carries its license and a link
to its public page — not out of politeness, but because for some Creative
Commons licenses and for Audius's terms a visible credit is a condition of use.
«Listen» puts the track in the library and plays it; «Add» just keeps it. What
can be kept says so; what can only be streamed says that; what no free catalog
delivers still goes to the shopping list.

The search runs on Enter and not on every keystroke, and that is a decision, not
an omission: the library's search box queries an index that lives on your disk
and costs microseconds, while this one costs between one and five requests to
the Internet Archive and one to Audius. On the other side are public archives
that host us for free.

**Streaming tracks in the library.** Migration `026_brani_di_catalogo` makes
`tracks.path` nullable and puts four columns beside it — `source_service`,
`fonte_url`, `fonte_pagina`, `licenza`, `disponibilita` — with the same names
and the same values `desiderati` has had since migration 10. A track is now
**either** a file **or** a reference to a catalog, never neither and never both,
and that is a `CHECK` constraint rather than a convention written in a comment.
In the library such a track looks like any other — it is searchable, it appears
under its album and its artist, it can be queued, rated, favourited, and its
listening history syncs like everything else — with a «Streaming» pill beside
its title and, where a gesture needs a file, that gesture absent.

As for every migration, going back to 2.3.2 costs a copy of the database taken
before the update. The section below describes what it does and why it is the
only migration so far that rebuilds a table.

**Seeking got faster, and honest.** Measured against archive.org: a range
request costs about two seconds before the first byte arrives, of which nine
hundred milliseconds are the redirect to the node that actually holds the file.
That redirect is now followed once per track instead of once per request, and
the reading window grows from 256 KB up to 2 MB while the decoder reads
forward — which is what it does when it scans an MP3 that has no seek table.
What no amount of engineering removes is the download of the skipped bytes, so
a long seek inside a big MP3 is still a wait; the difference is that the cursor
now says «Finding the spot…» instead of claiming to be playing.

**The Live Music Archive was not there.** The search asked archive.org for
`mediatype:audio`, which is the obvious way to say «the sound files» and at the
Internet Archive means something narrower: concerts recorded with the
performers' permission are not `audio`, they are `etree`, their own mediatype,
for an archive that predates the generic one. Measured against the API,
`mediatype:audio AND collection:etree` returns **four** items in the whole
archive; `collection:etree` alone holds more than two hundred thousand. The
source this project names first was not sparse or badly ordered — it was
absent, and it did not look absent, because cover bands filed under
`audio_music` mention the artist in their description and answered in its
place. Searching «Grateful Dead» found four evenings by groups who play the
Grateful Dead and none by the Grateful Dead.

The query now names both mediatypes, and it sorts by downloads. The sort is not
cosmetic: of the items found only the first few are opened — each one is a
request to a free public service — so **the order is the filter**, and what
does not make the first four does not exist. Downloads are the closest thing to
a judgement the Archive publishes: not which track is the right one, but which
recording people have actually listened to, which on an archive where the same
concert exists on eight different tapes is exactly the question being asked.
The same search now opens with Barton Hall 1977.

**Explore keeps what it found.** Changing screen and coming back used to leave
an empty box and a blank page: the results and the typed phrase lived inside
the component, and the component is unmounted on every navigation. Coming back
meant running the search again — one to five requests to the Internet Archive
and one to Audius — which is the same cost the «search on Enter» rule exists to
respect, paid by the most ordinary gesture there is. The core had never thrown
the candidates away; the window forgot on its own.

**Two gestures that were missing from a result.** «Listen» replaces the queue,
which is right for «play this now» and wrong for «add it to what I am
listening to» — pressing it threw away a queue built by hand, without asking
and without saying. There is now a second button that appends. And the «Can be
kept» pill, which stated a permission that no button exercised, has one: «Keep
a copy» puts the track in the download queue with the exact address that was on
screen, so `procura` skips the search and fetches that file rather than a
similar one chosen by an algorithm. It does not start the pass — that pass
takes every waiting row, and starting three hundred downloads left over from an
import a month ago is not what one button should do.

**A result's title no longer collapses to nothing.** In the results list every
column except the title was non-shrinkable, so at the default window size with
the third column open the fixed columns took 604 pixels out of 639 and the
title — the only flexible element among six rigid ones — was squeezed to
**zero**. Of a result one could read the name of the concert and not the name
of the track. Below 900 pixels of content the row now splits in two: the title
and its buttons on the first line, everything else on the second. No column is
hidden, because here the album is the concert's title and it is the only thing
that tells ten files of the same show apart.

**Bitrate on M4A files was wrong by a factor of thirty.** `lofty` reads it from
the `esds` descriptor, where taggers write whatever they like: in a real
library all forty-four M4A files declared between 0 and 15 kbit/s where the sum
of bytes over seconds gives a hundred and thirty, and the technical line under
the controls said «M4A · 44.1 kHz · Stereo · 4 kbps» to somebody listening to a
perfectly ordinary file. A figure below thirty-two kbit/s is not a quiet file,
it is a wrong field, and the file's overall bitrate is used instead — which on
a file that really is that lean differs by a few percent, so the threshold can
afford to be generous. Migration
`027_bitrate_da_rileggere` asks the scan to read those files again, because
nothing about them changed and without it the wrong number would have stayed
for good.

**The two times over the spectrum.** In the full Now Playing view, with the
scene on, position and duration were dark text with a dark shadow over the dark
band of the scene: the shadow was written for light text on a dark background,
which is the dark theme, and in the light theme the two numbers that say where
one is disappeared. They now carry a small pill of their own — two rounded
rectangles, not the panel that used to box the scene in.

**The Skin Studio spoke half Italian.** Twenty-one group names crossed the IPC
as fixed Italian strings and were printed as they arrived: the tree said
CORNICE, LETTORE, SOVRAPPOSIZIONI above cards explaining the same parts in
English. The core now sends a stable key and the window picks the word, which
is what `Fonte::nome` and `Fonte::etichetta` have done everywhere else from the
start. The built-in skin's own description goes through the catalogue too; an
installed skin's does not, because that text belongs to whoever wrote it.

**And a skin can no longer promise a light theme it cannot keep.** The contrast
table measures tokens, and `themes.light` flips tokens. A part does not flip: a
surface that writes `#030305` into its own gradient paints that black in both
themes, because the format has no `themes.light` for parts. A skin written in
this program's own Studio declared `capabilities.light`, painted `section-card`
almost black, and with the light theme made **the whole Settings page black on
black** — while validation reported «0 errors, 0 warnings». Validation now
measures every surface a skin repaints against the text that goes on it, in
each theme the skin declares, and says which theme fails. It is a warning and
not an error: a dark surface with its own declared text colour is legitimate,
and that case is checked first.

### The number

This is the first minor since 2.3.0, and under the rule as amended in 2.3.1 a
minor has to be earned: something outside Rymembra has to keep up. Something
does. The contrast table now measures every surface a skin repaints, in each
theme the skin declares, and a skin that declared `capabilities.light` and
painted a surface dark passed validation yesterday with «0 errors, 0 warnings»
and does not today. Nothing about it stops working — the Studio still opens it,
the program still compiles it, the skin is still valid — but to get a clean
report back it has to declare the text colour that goes on that surface. That
is the shape the clause describes: a skin that must say something it did not
have to say before, with nothing breaking in the meantime.

`SKIN_FORMAT_VERSION` stays at 1 and the transport protocol is untouched, which
is what keeps this a minor and not a major: no document written for the old
rules is refused, and no device stops understanding another.

Everything else here — Explore, the streaming tracks, the two migrations — is
the application doing things to itself, and under the same amendments would
have been a patch on its own.

### Database

`026_brani_di_catalogo.sql` is the first migration in this tree that rebuilds a
table rather than adding to one, and it is worth saying why, because the
dangerous part is invisible.

SQLite cannot drop a `NOT NULL`: `ALTER TABLE` adds columns and nothing else.
The documented way round it is to build the new table, copy, drop the old one
and rename — and that last-but-one step is the trap. Ten tables reference
`tracks(id)` with `ON DELETE CASCADE`, and with foreign keys enabled `DROP
TABLE` performs an implicit delete that fires every one of those cascades.
Listening history, playlists, ratings and hand-made corrections would have
disappeared in silence, inside a migration that reported success. This was
reproduced before the migration was written, and with two different techniques.

So `Migration` gained a field. An entry can declare `ricostruisce: true`, and
for that entry — and only that entry — the migration runner turns `foreign_keys`
off outside the transaction and, before committing, runs `PRAGMA
foreign_key_check` and fails if anything is left pointing at nothing. Every
other migration behaves exactly as it did.

The migration also adds `idx_tracks_riferimento`, a unique index on
`(source_service, fonte_url)`: what `UNIQUE` on `path` does for files, it does
for references, so the same stream cannot be added twice.

`027_bitrate_da_rileggere.sql` is one statement: it sets `date_modified` to
zero on the rows whose stored bitrate is below thirty-two kbit/s and that have
a file underneath. That is this tree's existing way of saying «this row is to be
read again» — the three metadata corrections in `library.rs` use it — and the
next scan reopens those files and writes what it finds. The right number lives
in the file, and computing it here from `file_size` and `duration_ms` would
have been a measurement invented in the database that tomorrow disagrees with
the one the scan writes. It costs a tag read for the affected files only:
forty-four in a library of fourteen hundred. Going back to 2.3.2 costs, as
always, a copy of the database taken before the update; what this statement
changes is a modification date, the one column the scan rewrites by itself on
the first pass.

`file_size` and `date_modified` become nullable, for the reason a zero would
have been worse: a streamed track occupies nothing and has no modification date,
and a zero meaning «unknown» is the kind of value somebody sums a year later.
Every query that assumes a file now says `path IS NOT NULL` — the scan, the
Folders tree, enrichment, the sound fingerprint, playlist export, the profile's
roots — and in Rust `SchedaSorgente` carries a `Collocazione`, which is an enum
with two cases, so the compiler names every place that has to decide.

## [2.3.2] — 2026-09-17

**The release that finishes the track.** Three faults lived in the last three
seconds of every song — a scrubber that landed on the next track, a short one
that stopped the music for good, a queue that died a breath from its end — and
all three had the same cause, which nothing in the engine had ever written
down: the ring buffer between the decoder and the sound card is sized for
192 kHz across eight channels, so on an ordinary output it holds over three
seconds of music. For the last three seconds of every track, **the track you
hear and the track Rymembra is decoding are not the same track.** Around them,
the queue was fixed to play what it says it plays: «repeat one» repeats,
dragging to reorder works again, and a next track you removed no longer plays
anyway.

Two things that were missing rather than broken arrive with them. A track can
leave the library from its own context menu — «Remove from library», which
keeps the file, and «Delete from disk», which sends it to the Recycle Bin;
until now the only way out was to close Rymembra and delete the file in Explorer.
And lyrics can be chosen by hand from everything the catalogue has for a track,
with what you pick staying picked and what you drop staying dropped.

The rest of the entry is mostly one subject: **work you had already done, kept.**
A correction made by hand survives a watched folder disappearing and coming
back; lyrics follow a track whose name was corrected instead of being orphaned
under the old one; a hand-synced `.lrc` is written to the library first, so a
read-only folder costs you a warning rather than half an hour of tapping; and
an existing sidecar is never overwritten without a `.bak` beside it.

Four migrations — `022_testi_seguono_il_brano`, `023_correzioni_orfane`,
`024_indici_degli_ordinamenti` and `025_testi_scelti_e_scartati` — and, as for
every migration, going back to 2.3.1 costs a copy of the database taken before
the update. Each is described in the section below.

### Database

`022_testi_seguono_il_brano.sql` adds one trigger, `lyrics_segue_track_key`,
and changes no data. `lyrics` is keyed on `track_key`, and `track_key` is
recomputed whenever artist, title or album change — by enrichment, by
confirming an uncertain match, by a re-scan of retagged files. None of those
writers touched `lyrics`, so every correction orphaned the lyrics under the old
key: hand-synced timings, the offset nudged by ear, the catalogue's answer. The
trigger moves the row when no other file still carries the old key, only if
the row holds something (an empty «the catalogue didn't know that name» row
stays behind, because the name was wrong), and never over a row that already
has lyrics.

For the trigger to be right, a key must change once. A re-scan, an enrichment
pass and undoing enrichment used to rewrite a corrected track with its tags'
key and put the corrected one back a moment later, in the same transaction; the
lyrics followed the first move and, when another copy of the track (the
uncorrected MP3 next to the corrected FLAC) still carried the tags' key, stayed
on that copy. Those writers now leave a corrected track's key alone.

`023_correzioni_orfane.sql` adds a `correzioni_orfane` table and two triggers,
and changes no existing row. A track leaves the library when its file does —
and also when the file hasn't gone anywhere: a watched folder removed and added
back, an external disk unplugged during a scan, a share that didn't answer.
`track_overrides` cascades with the row, so the file came back under a new id
and every hand correction on it was gone. Now a correction is set aside under
the track's `content_key` (computed from the raw tags, so the same file brings
the same key back) before its row is deleted, and returns when a row with that
key is inserted; the scan re-applies it. Set-aside corrections expire after 90
days. Enrichment annotations are not kept this way: the enrichment pass
re-derives them, and restoring them without their fields would misdescribe the
row. Tracks scanned before migration 019 had no `content_key` until their file
changed on disk, so their corrections were still deleted with the row; the next
scan re-reads those files once and fills the key in.

`024_indici_degli_ordinamenti.sql` adds four indexes and changes no data. The
Tracks list sorted by shelf (`artist COLLATE NOCASE, album COLLATE NOCASE, …`),
by title, by most played, and the Albums list, fetch 200 rows at a time with
`LIMIT … OFFSET …`; no index had those shapes — `idx_tracks_artist` is not
`NOCASE`, and SQLite won't use it for a case-folded sort — so every page sorted
the whole table in a temporary B-tree. A test now reads SQLite's query plan and
fails if that comes back. The cost is a few hundred kilobytes on disk and a
little more work per write to `tracks`.

`025_testi_scelti_e_scartati.sql` adds two columns to `lyrics`, `scelta` and
`scartati`, and changes no data. Lyrics chosen by hand from «Other lyrics» were
stored like any catalogue answer, so the background pass could replace them
with the entry you had just passed over; lyrics dropped with «None of these»
came back with the next «Search again», or by themselves two weeks later.
`scelta` marks a row you chose, which catalogue answers no longer overwrite;
`scartati` lists the catalogue entries you dropped for that track, which count
as «not found» from then on. Choosing one from the list again takes it off.
Being on the lyrics row, both follow a corrected track through the 022
trigger.

**Going back to 2.3.1 needs a backup**, as for every migration: 2.3.1 refuses a
database at version 22 to 25 rather than guessing at it.

### Added — taking a track out of the library

A track's context menu ends with two new entries: **«Remove from library…»** and
**«Delete from disk…»**. Both work on the whole selection, both ask first.

Until now a track could only leave the library by its file leaving the disk: to
get rid of one you closed Rymembra, deleted the file in Explorer, and came back to
press «Scan». There was no entry for it anywhere, and the only code that removed
a row lived inside the scan, where it means «this file is not on this disk» —
which is a different statement.

Two entries and not one, because they answer two different questions.

«Remove from library» says «I don't want this in the list»: the row goes, the
file stays. It is the right answer for what got in by mistake — one watched
folder too many, an external disk scanned once — and it has a limit that is
stated instead of hidden. The library is an index of the disk, not the disk, and
no index can tell a file not to exist: a file still under a watched folder comes
back at the next scan. So the notice counts them and says so, and the
confirmation points at the other entry for those who want it gone.

«Delete from disk» says «I don't want this any more»: the file goes to the
Recycle Bin, and the row with it. To the Recycle Bin and not deleted, because a
menu entry that destroys without a way back is the wrong menu entry; and for the
same reason the row is removed **afterwards**, and only for the files that
actually got there. A library that claims a file is gone while it is still on
disk is worse than one that claims too much.

Both are confirmed, and the primary button in that window is «Cancel». What goes
away with the row is not just the row: the rating, the like, the play counts and
the place in playlists were built by listening, over years, and there is no undo
to offer for them. Where an undo does exist — the replaced queue — Rymembra offers
the undo and asks nothing.

Three things happen around the row, and none of them is visible:

- **The queue is swept.** It is a JSON list of identifiers in `settings`, not a
  table: no foreign key cleans it, and a stale identifier is a number that opens
  nothing — the engine finds it at the end of the current track, and answers
  with «source unavailable» instead of the next song.
- **The engine lets go of the file first**, when deleting from disk. On Windows
  an open file cannot go to the Recycle Bin, and the audio engine holds its file
  open for the whole track — including the next one, which gapless opens ahead
  of time. Deleting the track you are listening to now stops playback and works.
- **Albums and artists are rebuilt** in the same transaction, so a disc with no
  tracks left and an artist with no discs left go away with them, and an album
  emptied from its own page closes and returns to the grid. The grid, the
  artists, the Home shelves and the number beside each playlist are re-read
  afterwards: the track list takes the rows out by itself, to keep the place of
  whoever had scrolled, but how many tracks an album really has is not something
  a window that holds one page of it can work out.

When a file will not go, the row stays. Deleting stops at the first file that
refuses, takes out the rows of the ones already in the Recycle Bin, and says
why — as far as Windows will say. A file held open by another program makes the
shell give up without giving a reason, so the message names both causes it could
be, the other program or a drive that has no Recycle Bin, instead of picking one
and sending half the people to close a program that has nothing to do with it.

No sync tombstone is written, and that is not an omission: `tombstones.tracks`
travels and merges, but nothing consults it to keep a track from coming back —
both `sincronia` and `backup` say so in as many words. A track row is never
created by a sync; it is created by a scan reading a file that is there. If the
other device has that file, it should keep it.

New dependency: `trash 5`, for the Recycle Bin. A dependency and not four calls
of our own, for the reason already written next to `souvlaki`: talking COM to the
operating system is `unsafe` by definition, and the workspace forbids it. In
`Cargo.lock` it is seven packages (675 → 682) — `trash`, `urlencoding`, and a
fourth `windows` with four satellites.

### Changed — smaller things you would have noticed

- **A track's context menu gains «Go to album», «Go to artist» and «Show in
  folder».** It only had what you do *with* a track, and none of the ways to
  get somewhere *from* it. From search results and playlists they close the
  search or the playlist on the way, and a track with no album says so.
- **Clicking a folder's name opens it**, not only its 14-pixel triangle.
- **Full screen says «Now playing»** instead of «Now playing from the album»,
  which it said whether the queue came from an album, a playlist, a search or
  the Monday mixes. Nothing records where a queue was filled from — and after a
  restart nothing could — so the line said «album» and was wrong more often
  than not. The track's album is right below it, where it always was.
- **The Folders panel updates after a scan** — including the one that runs by
  itself when downloads finish, and after importing a profile. It showed the
  counts and folders from before until the watched folders changed or Rymembra
  restarted. Open folders and the selection stay as they are.
- **«Resume» on Home resumes that track, from where it was.** The position it
  offered belonged to whatever played last — «Resume at 0:29» on a 22-second
  track — and pressing it on a track already started sent it back there.
  Play in the bar after a restart also resumes from the saved position instead
  of 0:00, and a track that played to its end starts over.
- **The right column comes back when the window widens again**, if it was the
  window that closed it; a column closed by hand stays closed.
- **The floating player shows the file's format line** under the scrubber, as
  the column and full screen already did — below 1100 px it was nowhere.
- **Playlists in the collapsed sidebar show their initial** instead of seven
  identical icons.
- **An empty playlist says so**, and how to fill it, instead of showing an
  empty table.
- **Success notices dismiss themselves** after eight seconds; errors still
  stay.
- **Weekly mixes without a majority genre or artist are named after their
  first two artists** instead of «More like this, 2». Tracks with no artist tag
  are left out of that name: one such mix was called «Unknown artist, Led
  Zeppelin».
- Home no longer shows a «–» where a count would be; the Artists subtitle and
  the database line in Settings no longer speak in jargon; two messages that
  were hard-coded in Italian are translated.

### Changed — lists and sliders

- **Dragging the volume no longer re-renders the whole window at every
  pixel.** The slider follows the finger locally and talks to the engine at
  most 20 times a second; the engine answers with a two-field event instead of
  the full player state, which meant a database read per step. A volume
  changed by keyboard or from the tray icon after a drag now moves the slider;
  it stayed where the drag had left it.
- **The queue is virtualised**, like the track list: starting «All tracks» put
  eighteen thousand rows in the always-open right column. It also stopped
  re-fetching every row whenever one track was added, removed or moved; only
  the rows it does not have yet are requested.
- **Scan progress redraws the window at most four times a second** instead of
  every 25 files.
- **Opening an album or playlist no longer shows the previous one's tracks**
  for a moment, and a slow answer for the one you left no longer lands under
  the one you opened.

### Fixed — your own work, kept

- **Saving hand-synced lyrics no longer depends on being able to write next to
  the track.** The row in the library is written first; the `.lrc` beside the
  track follows, and if it can't be written — a read-only folder, a share —
  the editor says «saved in Rymembra, but not next to the track» instead of
  losing the half hour of tapping. A stale `.lrc` older than your sync no
  longer overrides it.
- **An existing `.lrc` or `.a2.lrc` is never overwritten or deleted without a
  copy.** The first time Rymembra replaces or removes one with different content,
  it is moved to `<name>.lrc.bak` (or `.a2.lrc.bak`).
- **The profile carries three more choices**: whether lyrics may be fetched
  online, whether to check for updates, and whether the guided tour was already
  seen. The first two are privacy choices, and losing them on a new computer
  meant requests going out before anyone noticed.
- **A profile brings corrected tracks back whole.** Corrections were looked up
  by the corrected key, which a freshly scanned file on another computer does
  not have yet; and everything filed under that key — favourites, ratings,
  playlists, history, lyrics, covers — was applied before them, so it found no
  track either. A correction now also carries the raw-tag key of its files
  (only when that key names one track on the exporting computer), and
  corrections are applied first. Older profiles still import as before.
- **The lyrics sync editor keeps your taps when the track ends.** It lived on
  «the track now playing»: when that changed, the editor closed with every tap
  in it and reopened, empty, on the next track. It now stays on the track it
  was opened for; while another one plays, taps are held and a notice offers
  to go back — to the same queue position, from just before the last tap. A
  slow save no longer puts one track's lyrics on another's panel.
- **«It's my library: merge anyway».** A profile whose library identity differs
  from this one's brought only settings, with no way round it — which also hit
  someone who exported a profile on the new computer before importing the old
  one. The plan still says the identities differ; the box lets you proceed.
- **Re-syncing lyrics keeps their translation lines.** Saving from the sync
  editor rebuilt every line without the one shown below it.
- **A word-by-word sync survives an `.lrc` that is merely touched.** A sidecar
  copied or moved after the sync was newer on disk, and took over with its
  line-level timings; it now does only when its lines differ.

### Fixed — lyrics

- **The library no longer freezes while a lyrics panel reads a network share.**
  The `.lrc` beside the track and the synced tag inside it were read with the
  library lock held; on a slow share every other command waited. The disk is
  now read between two short lock windows.
- **«Search again» no longer deletes lyrics you had.** A «not found» used to
  write `NULL` over the existing row; now it only records that it asked.
- **Choose the lyrics yourself.** «Other lyrics» lists every entry the
  catalogue has for the track, timed ones first, with the first two lines of
  each; «None of these» drops lyrics that came from the catalogue, and that
  entry does not come back — not with «Search again», not with the background
  pass. What you pick stays picked (see migration 025).
- **Untagged files are searched properly.** «Unknown artist» and «Unknown
  album» are no longer sent to the catalogue: the artist comes from the file
  name when it carries one, otherwise the catalogue is searched by title. A
  third round tries the main artist alone when the tags list several.
- **`.lrc` files in other encodings.** Sidecars in windows-1252, windows-1251,
  Shift-JIS, GBK or UTF-16 used to arrive with a replacement character in
  place of every non-ASCII letter; the encoding is now detected. A file that is
  UTF-8 except for a byte or two — written in UTF-8, then touched up by an
  editor that saves in the Windows codepage — no longer has all its accents
  ruined: the whole file was re-read in that codepage, turning every correct
  «è» into «Ã¨». The good text is kept and the stray bytes are read as
  windows-1252.
- **The timing nudge shows the sign of its buttons.** Two clicks on «−100»
  read «200 ms».
- **With «Ask the catalogue for lyrics» off, «Other lyrics» says so.** It said
  «The catalogue has no entries for this track» — a reply nobody had given, and
  one that sent you looking for the fault in the wrong place.
- **«Fill the library» is enabled by what a pass would actually ask for.** It
  went by the tracks with no lyrics at all, which is a different question: it
  was off on a library full of plain lyrics waiting for timings, and on when
  everything missing had already been asked for in the last fortnight.
- **`[mm:ss:cc]` timestamps** were read as hours, so the lyrics never lit up.
  Bare CR line endings are split. Two lines at the same timestamp — a
  translation under the original — now light up together, with the second
  shown below, instead of the original never lighting at all.
- **The preload of the next track's lyrics only runs while a lyrics panel is
  open**, as `PRIVACY.md` already promised.
- **The background pass no longer stalls on the same tracks.** A track that
  made the catalogue fail was retried at the head of every batch, and five of
  them in a row stopped the pass for good; they are now skipped for the rest of
  the pass and, when the failure is not transient, retried a day later.
- **With `RYMEMBRA_DATI` set**, the lyrics cache was written to the default data
  folder instead of the one in use.

### Changed — the guided tour and the update notice

- **The tour opens with a welcome card** saying what Rymembra does, before
  pointing at where things are.
- **The player steps are no longer skipped on a first run.** Four of the steps
  point at things that only exist while a track is loaded, and on a fresh
  library nothing was, so they were silently skipped. When the tour opens with
  an empty queue, the queue is filled with recent tracks — paused, and only if
  it was empty. That queue no longer counts as yours: the first real «Play»
  replaces it without offering to undo it.
- **«Not now» means not now.** The close button on the update notice used to
  skip that version for good; it now hides the notice for this session — also
  across a visit to the theme Studio — and «Skip this version» is a separate
  button.
- **«Check now» works with automatic checks off**, as the switch's hint says.
- **The notice and Settings agree.** Turning checks off or skipping the version
  in Settings now hides the notice, where «Update» would have failed.
- **«Update» pauses the music when the installer starts**, not before a
  download that can take a minute.
- **The update notice survives a restart.** The version found lived only in
  memory, and the startup check is skipped within 30 minutes of the last one,
  so reopening Rymembra hid it for half an hour. A found version is now
  remembered and forces the startup check.
- **«Check now» says «You have the latest version»** when it finds nothing,
  instead of just re-enabling the button.

### Fixed — network shares and a busy database

- **«The database refused a request» no longer stands in for a network
  fault.** `SQLITE_CANTOPEN`, `SQLITE_PROTOCOL` and `SQLITE_IOERR_LOCK` fell
  into the catch-all, whose message says the fault is almost always Rymembra's;
  they now say network share, disk, or busy. The favourite and rating commands,
  which built that error by hand, go through the same classifier, and a
  correction on a track that no longer exists says so instead of blaming the
  database.
- **More ways a share goes away are recognised**: a mapped drive that is not
  reconnected yet (2250), no network at all (1222), and a share that rejects
  the credentials (1219, 1244, 1326).
- **The window no longer freezes behind a stuck lock.** Synchronous commands
  run on the window's thread; when whoever holds the library is waiting on a
  dead disk they now give up after four seconds with «the database is busy»
  instead of waiting for ever. The player bar no longer disappears when that
  happens — and full screen no longer closes — because a track could not be
  re-read: the last known one is shown.
- **Writing old tags back into files releases the library while it writes**,
  instead of holding it for the whole run over thousands of files.
- **The same folder is watched once**, however it was spelled: `D:\Musica`,
  `d:\musica` and `D:\Musica\` used to be three watched folders.
- The network-share message pointed to a setting that does not exist; it now
  says what is going on and where the path can be read.

### Fixed — the renderer no longer burns a core while you look at a list

Albums and Tracks kept the renderer at 15–20% of a core with nothing moving on
screen. The cause was the «More on the way» sentinel at the bottom of every
paged list: its shimmer animates `background-position`, which the stylesheet
claimed the compositor handles alone. It does not — it repaints every frame,
off screen included. The shimmer now pauses until the sentinel is within
reach of the viewport; measured after the change, the renderer idles near
zero.

### Fixed — keys go to the control that has focus

The arrows on the volume slider moved the track by five seconds instead of
changing the volume, Space on a checkbox or a button played or paused, every
tap in the lyrics sync editor also paused the music, and Escape in a menu
closed the menu *and* what was under it. Global shortcuts now step aside for
sliders, radios, checkboxes, switches, focused buttons and anything inside a
modal, and the components that consume a key stop it where they take it.

### Fixed — replacing the queue can be undone

Enter on a folder replaced a 200-track queue with one track, with no way back.
Replacing a long queue, a queue you built by hand, or pressing «Clear» now
shows a notice with **Undo**, which brings back the tracks, the order, the
position in the track and whether it was playing. Replacing one album with
another stays silent: that is almost always what you meant.

The notice also shows over full screen. It used to be drawn in the page
underneath, which full screen covers and makes `inert`, so the Undo could be
neither seen nor pressed — nor could an error from a track started there.

### Fixed — the queue plays what it says

- **«Repeat one» repeats.** It played the track twice and stopped. The engine
  announced a track only when its id changed, and that announcement is what
  prepares the next one; the same track starting again went unannounced. A
  queue with the same track twice in a row (`A, A, B`) had the same fault from
  the other side: B never played. The engine now announces every *listen*, and a
  seek within one is still not a new one.
- **Dragging to reorder works again**, in the queue, in hand-made playlists
  and in the theme Studio. On Windows the drop never arrived: the window
  accepts files from the system, and with that on, WebView2 keeps HTML5 drops
  for itself. The rows now follow the pointer instead; dropping files on the
  window is unchanged. In the Studio that covers both gestures — reordering the
  layers of a surface, and carrying a widget or a zone from the palette into a
  slot of the shell — and the slot under the pointer is the one that lights up,
  even while the list scrolls itself near the edge.
- **A removed or reordered next track no longer plays.** The engine kept the
  track it had been given as next until a new one was opened, and if that one
  failed to open it kept it for good: remove the next track, and it played
  anyway while the bar showed another. The stale one is now dropped at once,
  and when the new next cannot be opened, the queue stops on it — shown, with
  the error — instead of replaying the track that just ended on «Play».
- **A track that won't open no longer splits the player in three.** Playing a
  missing file moved the queue but kept the old track in the speakers and the
  old queue on screen. Now the queue is the one you asked for, the bar shows
  the track that failed, stopped, and the error says why.
- **Removing the paused track from the queue no longer starts the music.** The
  next one is loaded at its start, still paused.
- **A seek near the end with crossfade on no longer runs the clock past the
  track.** The incoming track was announced halfway through the full
  crossfade even when the outgoing one had less left than that: with the
  12-second crossfade, a seek to the last second played the next track for
  five seconds while the bar showed the previous one at 0:27 of 0:22, and the
  queue moved late. It is now announced halfway through the overlap that
  actually happens.
- Time spent paused after «Undo» on a paused queue no longer counts as
  listening.
- **→ no longer sends a track back to its start** when the database has no
  duration for it. A duration of zero means «not known», and it was taken for
  «ends now», so that track could not be crossed at all.

### Fixed — the last seconds of a track

Three faults, all of them living in the same handful of seconds, and all of
them for the same reason: **the track you hear and the track Rymembra is decoding
are not the same track.** The ring buffer between the decoder and the sound card
is sized for the worst case a device could ask for — 192 kHz across eight
channels — so on an ordinary 48 kHz stereo output the same samples are over
three seconds of music. For the last three seconds of every track, the decoder
has already finished it and moved on to the next.

- **Dragging the scrubber in the last seconds of a track no longer breaks
  playback.** The seek was applied to whatever the decoder had open, which by
  then was the *next* track: you heard that one, from the point you had asked
  for, while the window still showed the title of the one before and the cursor
  ran off the end of the bar — 3.9 seconds into a track that lasts 2. Then that
  track ended with nothing left to play, and nothing happened: no new track, no
  stop, the queue frozen and the button still saying «playing». Only pressing
  something by hand got the music back. The seek now lands on the track you can
  hear — Rymembra keeps its decoder for as long as one of its samples is still
  waiting to be heard — and the one that was queued up goes back to being the
  next one, from its beginning. Where it cannot (two tracks shorter than the
  buffer, one after the other), the seek is dropped rather than misapplied.
- **A short track no longer stops the music.** A track shorter than those three
  seconds is decoded in full before the next one is ready, so the engine reached
  the end of it with nothing to attach, and what arrived a moment later arrived
  into a state nothing could leave. An album with a short intro or an interlude
  died on that track. The track that arrives late is now attached at once —
  which costs no gap, because the buffer is still full of the track that just
  finished.
- **Every track after the first no longer plays twice.** Same cause from the
  other end: the pre-loader is nudged twice at each start, and the second nudge
  handed over a track the engine had already taken, which then sat in the chamber
  behind itself. It now checks what is already loaded before loading it again.
- **The queue ends after a seek.** Every seek left a debt of a few thousand
  frames between what had been pushed towards the speakers and what was counted
  as played: the callback lowered the «buffer emptied» flag before emptying it,
  so the decoding thread started again while the flush was still running and had
  its first samples eaten uncounted. Tracks in the middle of a queue never
  noticed — moving on is the decoder finishing, not a count — but the *end* of a
  queue is that count, so the last track stopped a breath from the end and
  stayed there, playing nothing, for good.

### Fixed — dropping files on the window

Everything that was not a skin was added as a watched folder — including a
`.m3u8` and every MP3. Folders are still added; playlists open the import,
tracks that are already in the library go to the queue, and files the library
does not know get a sentence saying what to do instead of silence.

### Fixed — full screen at the default window size

With lyrics and queue both open, the centre column dropped under 300 px: title
cut mid-word, one word of artist per line, transport under the lyrics panel.
Below a width set in the stylesheet the two side panels now take turns. With
the spectrum on, the controls keep no background of their own — the scene runs
behind them, edge to edge — and what that would have cost in legibility, the
two times beside the scrubber and the unlit stars over bright bars, is paid by
a shadow on the text and the marks instead of by a panel over the scene. Focus
moves into the screen when it opens and back when it closes,
and the page underneath is `inert` so Tab no longer walks an invisible list.

### Fixed — smaller things

- The window buttons kept the startup language after switching it.
- The profile note said «your choices, not your library», which 2.3.1 made
  false.
- **The first click on «Apply» after typing a folder into an imported profile
  is no longer lost.** Leaving the field redrew the plan, which disabled the
  button between the press and the release — so the click landed on a disabled
  button and nothing happened. Redrawing the plan no longer disables «Apply»:
  it only ever changed the numbers on screen, never what gets applied.
- The confirmation before playing a large folder said the queue you are
  listening to «cannot be put back the way it was». It can, with «Undo» in the
  notice, and it now says so.
- The Folders panel is a text file again: it carried a literal NUL byte, which
  made git treat it as binary and hide every change to it.
- The first-run screen closed the moment the folder was written, before the
  scan progress and the «Listen» button it exists to show.
- **The first-run screen says what happened.** It covers the window, and with
  it the notices: a scan error was drawn underneath, and a scan that found
  nothing just turned «Continue» back on. Notices now show inside it, and a
  read with no tracks says so, naming the folders that did not answer. A
  folder dropped on it joins its list, ticked — it used to be added behind it
  and dropped again by «Continue». A long path no longer pushes the list out
  of the card.

## [2.3.1] — 2026-09-10

**The release that stops writing in your files.** Up to 2.3.0 two features
changed what was on your disk: enrichment rewrote tags every half hour, and the
reorganizer moved files into `Artist/Album`. One has been rewritten so that it
touches nothing, and the other has been retired. What Rymembra still writes is
now short enough to list, and it is listed, in [`PRIVACY.md`](PRIVACY.md) § 8.
[`TERMS.md`](TERMS.md) § 5 promised the opposite — «some operations modify your
files» — and has been rewritten to say what is true now instead of being left
to contradict, in the same download, the document beside it.

It is also a long entry carrying a patch number. Both of the clauses that
would have argued with that — «minor for every migration» and «minor for new
features» — have been amended above, in the section where they live, rather
than being quietly ignored down here. Alongside what it stops doing, it adds a
Folders panel, a window zoom, a guided tour, word-level lyric timing,
animations in the skin format and a profile that carries the whole library;
and it fixes the two long-standing faults that were losing your data in
silence — a hand-made correction that a re-scan threw away, and a nudge saved
before the lyrics arrived that locked those lyrics for good.

### Database

They are the reason the clause about migrations moved out of the number. They
are listed below rather than counted here, because a count in a paragraph goes
stale the moment another one is added — which is exactly what happened to this
sentence.

`019_identita_e_metadati.sql` adds a `content_key` column and its index to
`tracks`, repairs the `lyrics` rows that a stray offset had locked, and creates
the `track_meta_arricchita` table. Nothing is dropped and nothing is rewritten
in place.

`020_cronologia_unica.sql` gives `play_history` the unique index on
`(track_id, played_at)` it never had, after collapsing the duplicates already
in it. It exists because from this release a profile carries the library, and
the listening history with it: importing the same archive twice — which is the
ordinary gesture of somebody who is not sure they already did — used to double
the rows, silently, because neither of the two was wrong on its own. The
counts were safe (those come from `sync_ascolti` and merge as a CRDT); the
history, the year graph and «what did I listen to that afternoon» were not.
The rule it encodes is that **two plays of the same track in the same
millisecond are the same play**, and it is written where nobody can forget it
rather than in the one importer that happened to guard against it. Which is
why the deduplication runs before the index: on a library that has already
been doubled, this migration is also the repair.

`021_impronte_illeggibili.sql` deletes the rows of `track_impronta` that hold
no vector and were filed as `illeggibile`. Until this release the engine could
not decode Opus, and the fingerprinter goes through the same decoder: every
Opus in the library had been examined, refused, and recorded as refused, which
is why the affinity and the autoplay walked past those tracks. `illeggibile` is
by construction the retryable verdict — the fingerprinter comes back to it on
its own after a month — so deleting those rows throws nothing away. It only
removes the wait. `muto` and `corto` are left alone: the first is terminal, and
the second does not depend on which codecs we can open.

The extractor version was **not** bumped, and that is the point of doing it this
way. Bumping it invalidates every fingerprint in the library, which is the right
move when the measurement changes; here the measurement did not change, only
the list of files that can be opened. A few hundred rows are re-measured instead
of several thousand.

**Going back to 2.3.0 needs a backup.** Not because of what these migrations
do, but because migrations only go forward: 2.3.0 opens a 2.3.1 database and
refuses it, by design, rather than running queries against a schema it does not
know. Restore a copy of the database from before the update and the old version
opens it unchanged.

### Added — a Folders panel, in the sidebar

The library has always known where every file is; there was no screen that let
you walk it. There is one now, next to Songs, and it is a tree: roots, folders,
the tracks in them, expanded lazily, with the whole keyboard — arrows to move
and to open, Home and End, `*` to open every sibling, type-ahead with an
800 ms memory, Enter to play. Double-click or Enter on a folder plays it in
order: by disc and track number, which is to say in album order, when the
folder *is* an album.

**It is drawn from the database, never from the disk.** That is the whole
design and it is worth one paragraph. Walking the filesystem to draw a
navigation panel means, on a network share, forty seconds of Windows timeout
per expansion, and on a share that is switched off, a panel that never opens.
The rows of `tracks` are already at home, so the tree comes out of them —
about 10-20 ms for a library of eighteen thousand tracks, and no SMB traffic at
all. The price is stated rather than hidden: a folder that exists on disk but
has no indexed track in it does not appear. In a panel whose purpose is to
play things, a node that cannot be played is a node you learn to skip.

Whether the roots are actually *reachable* is a separate question, answered by
a separate command, on the side: the roots draw immediately from the paths
already known, and a probe with its own eight-second deadline marks the dead
ones and offers «Check again». The window never waits for the network, because
nothing it draws came from there.

`ui.folders.open` and `ui.folders.selected` remember where you were. They stay
**out of the profile** on purpose: they are paths on this machine, and on
another computer they would reopen nodes that are not there.

### Added — the window zooms, `Ctrl++` `Ctrl+-` `Ctrl+0`

Seven steps between 90% and 200% — the same seven every browser offers, so
that somebody who has pressed `Ctrl++` elsewhere already knows how many presses
it takes. One step down and five up, and the asymmetry is deliberate: the
smallest text the sheet uses is 10.5 px, which at 0.9 is 9.45 and one step
further down would be 8.4 — and an interface you cannot read is one you cannot
use to fix itself. Upward the failures are visible and `Ctrl+0` undoes them in
a keystroke, so upward there is room.

It is the **WebView's** zoom and not a scale in the stylesheet, and that is not
an implementation detail: two modules in this release measure the DOM — the
virtualised list and the tour's spotlight — and a CSS `zoom` would put them
astride two coordinate systems, where a `getBoundingClientRect` carries the
factor and a `scrollTop` does not. With the WebView's zoom neither notices
anything, because there is nothing to notice: they go on working in CSS pixels,
and the CSS pixels got bigger without changing their name.

No number crosses the IPC boundary. Three gestures go out — one up, one down,
back to true — and the scale of steps lives in one place, `preferenze::SCALA_ZOOM`.
`ui.zoom` is remembered like any other preference and, like `player.output`,
**does not travel in a profile**: it is the correction left over after
Windows' own scaling on *this* monitor, and on another one it describes nothing.

### Added — a guided tour, on the real interface

Ten steps, on first run, once. It is not a carousel of screenshots: each step
finds the actual element in the document, cuts a hole in the veil over it and
puts the bubble beside it — so what you are being shown is the program, at the
size and in the skin you are running it in. A step whose anchor is not on
screen is **skipped**, and that is a designed outcome rather than a failure:
the queue may be closed, nothing may be playing, the library may be empty.

What is remembered is the version of the *script*, not the version of the
application. The difference shows up at the first patch release: with the
application's number, a 2.3.2 that fixes a typo would reopen the tour for
everybody. The question worth asking is not «has the application changed» but
«has the tour got anything new to say», and only whoever writes the tour can
answer it. *Settings → Redo the tour* is the way back, and it is explicit.

### Added — what the file actually is, under «Now playing»

«FLAC · 44.1 kHz · Stereo · 1058 kbps». The four columns have been in the
database since the first version and nothing had ever read them back.

It says the **file**, not the output. If the sound card is resampling to
48 kHz this line still says 44.1, because the question it answers is «how is
this edition made», and the real output does not answer it — that would change
when you changed headphones, while the file stays what it is. The bitrate shows
even on lossless, because it is the true average and on a FLAC it tells you how
dense the transfer is. Missing columns simply drop out: an old library shows
what it has and nothing else, never a « · · ».

`player.fileFormat.visible`, on by default — the opposite default to the
spectrum's, for the opposite reason: this costs one `SELECT` on four columns
once per track, and when it is off the query is not made at all and the field
arrives empty. There is a new skin part, `np-formato`, so a skin can quieten it.

### Added — skins can animate

The skin format has had durations, curves and page transitions since it
existed, and the Studio exposed none of them. It now has a Motion panel, and a
skin can declare **named animations** — up to eight of them, two to six frames
each, with opacity, scale, translation and rotation — and bind them to a part's
`enter`, `hover`, `active`, `focus` or `disabled`. The line that decides what
belongs here, and it is written into the module: *a skin animates states of the
DOM, not events of the application.*

Three rules that are not negotiable, and each is there because of something
that would otherwise break:

- **No `infinite`.** The four endless animations in the application are each
  stopped by hand, one rule at a time, under `prefers-reduced-motion`. A skin
  cannot write those rules, so a skin's endless animation would be the only
  thing in Rymembra that cannot be stopped. A pulse is `direction: alternate`
  with two iterations.
- **Every emitted duration goes through `calc(… * var(--motion-scale))`**, or
  reduced motion is simply routed around. A test asserts that no `animation:`
  or `transition:` the compiler writes contains a duration outside that call —
  which caught two `::view-transition-*` rules that were already writing a bare
  `var(--dur-2)`.
- **A cost budget**, which ships in the same release as the field and not one
  later, so that no skin can ever have been written against its absence.

`SKIN_FORMAT_VERSION` stays 1 and there is no migration: every field is
optional, and a document that has never heard of `animations` was already
valid.

### Added — the profile carries the library, and it is a `.ryprofile`

The profile used to be seventeen lines of JSON: openable in an editor,
readable, and that was a property rather than an accident. It now carries the
listening history, the lyrics, the corrections, the covers and the skin
packages — hundreds of megabytes of binary — and a `.json` that contains three
hundred megabytes of archive is lying about its own name. So: a container of
its own, recognised by its **first bytes** and not by its extension, which
anybody can rename. `PK\x03\x04` is the new one, `{` is the old one, and the
old one is still **read** and no longer written.

Two things it does that a bigger JSON could not:

- **It never holds the archive in memory.** It is written from file to file
  through a buffer and read back one entry at a time straight onto the disk.
  There is no `Vec<u8>` in that module holding more than one entry.
- **Names are a closed list.** An archive comes from outside, and the only
  defence that holds against an entry called `../../.ssh/authorized_keys` is
  not having a path to normalise. A name not on the list does not get skipped,
  it gets the whole archive refused.

Importing still shows you the plan before it does anything, and now the plan
also covers merging the library: it proposes a remapping for every root that
does not exist on this machine, and re-run with those filled in it tells you
how many paths would follow. Migration `020` above is the other half of this
feature: without it, importing the same profile twice doubled your listening
history.

### Added — lyrics can now be timed word by word

The domain has been ready for a long time — `.a2.lrc` was already first in the
list of sidecars Rymembra looks for, the writer already emitted `<mm:ss.xx>` and
the reader already read them back — and the words were being thrown away in
between. *Sync* gains a **fourth step, optional and skippable**: you tap once
per word, and it reuses the same tap/redo/finish that the line step uses.

It comes after the line step and not instead of it, because word times lean on
line times. Saving writes `name.a2.lrc` **and** `name.lrc` without the words,
because no other player knows what an `a2` is: the richer file wins here, the
twin stays for everybody else.

### Added — Opus plays, and `.oga` with it

Rymembra already knew Opus and would not play it. The scan took the files —
`opus` has been in the closed list of audio extensions since this Rust core's
first commit, and was in the TypeScript tree before it, which is why the golden
scan fixture expects one — the library held them, lofty read their tags, and the
technical line under «Now playing» even knew how to write the word «Opus». Then
you pressed play and got `playback.formatUnsupported`.

The refusal was deliberate and it was written down: a `Codec` enum in
`rymembra-play` whose only job was to say which recognised formats the engine
could not decode, with a comment promising that the compiler would point at
every place to touch on the day an Opus decoder turned up. This is that day, and
the promise held — the places were exactly the ones it named.

**The container was never the problem.** Symphonia demuxes Ogg Opus in full: it
recognises the `OpusHead`, reads each packet's table of contents to get its
duration, and with gapless enabled says how much to trim from the head and the
tail. What it does not have is the codec. So there is no new file reader here,
only a
`Decoder` registered in a codec registry of our own, beside the ones symphonia
ships. It also applies the three things symphonia reads and then does not use:
the output gain, which RFC 7845 obliges a player to apply and which is where
R128 normalisation lands when a file is re-gained without being re-encoded; the
channel mapping family; and the pre-skip.

**The pre-skip is the one that looked handled and was not.** Every Opus file
opens with a few milliseconds the encoder produced only to prime its own
filters, and `OpusHead` says how many. Trimming them is the demuxer's job and
symphonia does it — with gapless on it puts a `trim_start` and a `trim_end` on
every packet, and its Vorbis decoder simply obeys. On Opus the `trim_start`
always comes through as zero. Measured: a fixture of exactly three seconds
handed back 144312 frames instead of 144000, the 312 priming frames sitting at
the head of every single track. The cause is that symphonia does not trust the
pre-skip it has just read and tries to *deduce* it from the pages, comparing the
first page's granule position against the duration of the packets in it — a sum
that works out on Vorbis and cannot on Opus, where the Ogg granule position
already counts the pre-skip, so the two numbers agree and the deduction
concludes there is nothing to remove. The tail deduces correctly, which is why
`trim_end` works. So the head is counted here instead, from the `OpusHead`, and
the test asserts the frame count exactly rather than within a tolerance —
because a tolerance wide enough to be comfortable is a tolerance wide enough to
have hidden this.

`.oga` comes with it for free. It is the extension Xiph recommends for audio in
an Ogg container: same container, same demuxer, and Vorbis, FLAC and Opus inside
one all play without a line of decoding of their own. It is the first entry in
`SUPPORTED_EXTENSIONS` that the old TypeScript tree did not have, so the list no
longer says «as in the old tree», and the constant says why.

**Which decoder, and how it was chosen.** Symphonia has none, so this had to
come from outside, and the choice was between binding libopus — the reference
implementation, and cmake plus thirty megabytes of C to build, and four more
cross-builds the day this crate runs on Android — and one of the three Opus
decoders written in Rust. All three were measured against the same fifteen files
cut by libopus, tone and noise, mono and stereo, 16 to 128 kbit/s:

- `opus-decoder` **panics** on five of the fifteen, every one of them at a low
  bitrate, on a shift overflow inside CELT's vector quantisation. In a debug
  build that is a panic; in release, where overflow checks are off, it would
  quietly be the wrong number instead — which is worse. And low bitrates are not
  a laboratory case: they are speech, podcasts, and most of the Opus on the web;
- `rusty-opus` does not panic and returns rubbish: it reports six times the
  samples that exist, and what comes out has a root-mean-square of zero;
- `opus-pure` decodes all fifteen, and the level it recovers matches what
  libopus recovers from the same file.

That is the one that ships. **The price is stated rather than hidden**: it is
Rust rather than C, so there is no cmake and no system library and it
cross-compiles for Android for free, but it is not «no unsafe» — it has some
seventy blocks of it, all for AVX2 and NEON intrinsics. The workspace's
`unsafe_code = "forbid"` governs our own code, not our dependencies, and the
module says so where someone will find it. It also raises the workspace's
minimum Rust to 1.88, which is now the true floor rather than an optimistic one.

The test fixture is three seconds of a 1 kHz tone cut by libopus itself, and
both of those choices are argued in place. A constant level — the trick that
makes the FLAC fixture a hundred and fifty-four bytes — would be useless here,
because Opus carries no DC and a fixed level comes back as near-silence: the
test would be green for the wrong reason. And half a second would fit in a
single Ogg page, where symphonia cannot tell head padding from tail padding and
the gapless trim never runs, so the fixture would exercise a case no real file
hits.

### Changed — a failed query now says which failure it was

Everything the database refused used to arrive as one code, `db.queryFailed`,
whose message suggests restarting Rymembra. Four cases have been pulled out of
it, and none of them is fixed by restarting:

- `db.locked` — somebody else is writing right now, usually the scan.
  Retryable, and it is the only database fault that clears on its own.
- `db.readOnly` — permissions, a read-only folder, write-protected media.
  Waiting achieves nothing until somebody changes something.
- `db.networkPath` — the data folder is on a share, and WAL needs a shared
  memory file that SMB does not provide. The message says to move the data
  folder to a local disk, because that is the fix.
- `db.ioFailed` — the same `SQLITE_IOERR` on a local path, which is the disk
  and not the location. Not retried, deliberately: a disk that misreads does
  not recover by being asked again, and an automatic retry would hide the one
  moment when it is worth making a backup.

None of the 477 call sites changed. The classification happens where the
`rusqlite::Error` is turned into an `AppError`, once.

**And WAL is now probed rather than assumed.** `PRAGMA journal_mode = WAL` on
a network share frequently answers `wal` and leaves the failure for later: the
`-shm` file is needed by the first *transaction*, not by the pragma, and on SMB
that is where it does not get created. Without the probe the fallback was dead
code precisely on the machines it was written for — you would have got the
right message, half an hour later, in the middle of a scan, with nothing done
about it. The probe is an empty `BEGIN IMMEDIATE; COMMIT;`: **5.5 microseconds**
measured on a local disk, against the 22 milliseconds of a full open with
migrations. `SQLITE_BUSY` and `SQLITE_LOCKED` count as **passed**, which is the
part not to get wrong — another writer is exactly what WAL exists to allow, and
treating it as a fault would make a healthy local library fall back to
`TRUNCATE` because two instances started at the same moment. Which journal is
in force is now printed in the startup log.

### Removed — the reorganizer

`Settings → Folders` no longer offers «Tidy this folder…», and the
`piano_riordino` / `esegui_riordino` / `annulla_riordino` commands are gone
along with the screen that drove them and the two modules behind it — about
1,900 lines.

It was removed rather than kept, and the reason is that it had stopped being
worth its weight. What it produced was a tree of `Artist/Album` on disk — and
the library already *is* that tree: the Albums and Artists screens group by
exactly the same key, and from this release the Folders panel walks the real
one. Keeping the feature meant keeping a JSONL journal, an undo, a plan screen
and twenty-six translated strings so that a thousand files could be moved
around to build a view that was already on the screen. It also meant keeping
the one place in Rymembra that moved files across a network share **while
holding the library lock**, which is to say the last thing that could freeze
the window for a minute at a time.

**Your files stay exactly where they are.** Nothing is moved back, nothing is
renamed, nothing is deleted. A library that was tidied by an older version is
still tidy, and a scan finds every one of those files where they are now — that
is what scanning does. The `riordino-*.jsonl` journals in the application's
data folder are kept as well: they are the record of what was moved and where
from, and deleting them would be throwing away the only copy of it.

### Changed — metadata live in the library, not in your files

Enrichment no longer opens your music. What it works out from MusicBrainz goes
into the row in `tracks` and is annotated in `track_meta_arricchita`, with its
source and its confidence; the file on disk is not opened for writing and its
modification date does not move.

That last detail is the whole point, and it removes a defect rather than just a
promise. Writing a tag changed the file's modification date, which meant the
next scan saw a changed file, read it again, and took the tags in it as the
truth — so unless the new date was read back and stored in the same
transaction, every enriched file was re-read in full on every scan, for ever.
There is now nothing to keep in step: `aggiorna_brano` does **not** write
`date_modified` or `file_size`, and writing them would be the bug rather than
the fix.

Three consequences worth naming:

- **Cover art is no longer embedded** into your files. Rymembra stores it in its
  own cache and shows it from there. Cover art that is already inside a file is
  still read and still used — nothing stopped working.
- **Your corrections always win.** The order in which a track's fields are
  resolved is written out once, in `rymembra_app::incerti`: raw tags, then
  `track_meta_arricchita`, then `track_overrides`. A correction made by hand is
  the last word, and — fixed in this release — it survives a re-scan, which it
  did not before.
- **«Forget the enrichment» is now one delete and a re-read.** It empties the
  table and reads the tags back off the files, which are intact. It no longer
  has thousands of files to rewrite in order to undo itself.

**The tags older versions already wrote are treated as yours now.** They are
not reverted on your behalf: rewriting thousands of files is exactly the thing
this release stopped doing, and after months those tags may well have been
approved, synced or edited somewhere else. The way back is still there, behind
a button of its own in *Settings → Metadata* whose label says that it writes
into the files. It appears only while there is something left to undo, and on a
library that has never seen an older version it does not appear at all.

**That button is going away.** `arricchimento_riporta_nei_file` is the only
thing left in Rymembra that opens your music for writing, it is kept for one
release as a way out and not as a feature, and it will be **removed in a future
release** once the records it works from are gone. This line is the notice.

**One thing that will look wrong and is not.** On a library coming from 2.3.0,
«Forget the enrichment» will say **zero** until a new pass has run. Those
tracks were enriched by the old code, so what changed them is in their files
and in the old undo table, not in the new one — there is genuinely nothing for
«forget» to forget. The Settings panel now says so on the spot, next to the
count, for as long as the case exists.

### Fixed — lyrics come up 30 ms later, and your own offsets did not move

The anticipation with which a lyric line lights up went from 150 ms to 120 ms.
It is a single constant in the core now — it used to be written by hand in two
places, once in Rust and once in TypeScript, and only one of them ever got
updated — and the new figure is the old one minus the output latency that this
release started measuring and compensating for.

**The per-track offsets you set by hand are untouched.** They live in
`lyrics.offset_ms`, they are added on top of the anticipation rather than
folded into it, and nothing in this change reads or writes them. A track you
nudged by −300 ms is still nudged by −300 ms.

### Fixed — with crossfade on, the reported position was wrong all the way through

The engine marks the incoming track at the halfway point of the fade, but it
declared that mark as starting from zero — while the incoming track had
already played half a fade's worth of frames. With a six-second crossfade the
position it reported was therefore three seconds behind, and it **stayed**
three seconds behind until the track ended. That is the single largest cause
of «the lyrics are out of step», and it was also wrong for the scrubber, the
time display, the headphone keys and the Windows panel, «resume where you
were», and the taps you make in *Sync* — a position that lies makes every
hand-made `.lrc` come out crooked. The two figures now describe the same
instant, and the comment beside them says that they must.

### Fixed — a nudge saved before the lyrics arrived locked them out for ever

Setting an offset on a track whose lyrics had not been fetched yet created the
row with `source = 'mano'`. From that moment the two functions that store a
fetched text both skip the row — they are written `WHERE source <> 'mano'`, so
as not to overwrite something you typed — and no lyric ever appeared for that
track again. It writes `source = ''` now, and migration `019` above repairs
the rows that are already in this state.

### Fixed — fine-tuning is reachable again

The offset strip in the lyrics view appeared only when the fit was judged
anything but «good», and the comment explaining that said an always-visible
control would be «a control in search of a problem». It was not true, and the
untruth cost a feature. The fit measures one thing: whether the times fall
inside the length of *this* file. It says nothing about where they fall. An
`.lrc` tapped against another edition of the same length, a master with half a
second of silence at the front, an output chain that lags by more than the
engine can measure — all three give a text that is out by a constant amount
**and** a fit of «good», and all three are straightened by those two buttons,
which were unreachable in exactly the commonest case.

The strip now shows whenever there are timed lines. What still depends on the
fit is the *sentence*: saying why the strip is there is worth it when there is
something to report, and when there is not, the strip steps back into a
quieter style instead of disappearing.

### Changed — a surface that covers everything now has to say who takes the pointer

`strumenti/classi.js` already held the stylesheet to two rules it had given
itself: every `z-index` comes from the layer scale, and every duration goes
through `--motion-scale`. A third one joins them. A rule that declares
`inset: 0` on a positioned element covers its whole container, and from there
two behaviours are possible with nothing in the CSS to tell them apart — the
click goes through, or it stops. The check asks the block to say which
(`pointer-events`, any value), or the selector to be listed in
`ATTESE_PUNTATORE` with its one-line reason. There are six exceptions: two are
the screen itself, three are veils — which exist to catch the click that closes
them — and one is a rule shared by two layers that each decide in their own
block.

It is written from a real failure, caught before it shipped. The scrim over the
cover in «Now playing» carried the class `.velo`, which is what a veil is called
here; when veils were given their step in the layer scale, the scrim inherited
it, rose above the header and the body, and swallowed every click on that
screen. Nothing was logged, because nothing ran: an `aria-hidden` element with
no handlers that intercepts everything has nothing to report. The scrim is now
called `np-scrim` and nothing else, and the ambient layer behind it and the
shimmer on the scan bar say `pointer-events: none` out loud.

## [2.3.0] — 2026-09-09

**Minor and not patch, because it is a new feature — but no migration.**
`ui.closeToTray` is one more row in the `settings` table, and the profiles of
the configured models live as JSON in that same table, which is key/value:
coming back from here to 2.2.0 costs nothing, the unread keys stay where they
are. The refinement pass that ships in the same release changes neither the
appearance nor the shape of the data — by the rule above that is a patch — and
rides along with the minor.

**And skins keep loading.** The `canvas.viz.*` block holds eighteen tokens now,
fifteen of them new, and every one of them is non-required: a skin that has
never heard of them declares none, an undeclared token inherits the base value,
and `check_skin` warns only about the required ones — so a skin written for
2.2.x opens unchanged and gets the scene this version ships.
`SKIN_FORMAT_VERSION` stays 1, which by the rule above is the whole reason this
is a minor and not a major. The one thing that did go away is
the part `viz-title`, and it was **retired rather than removed**: there is a
`RITIRATE` list, and both `stile_parte` and the `part` field of a shelf node
accept a retired name and draw nothing. Deleting it outright would have been a
hard error rather than a warning, that is, a third-party skin that styles a
component the application never drew would have stopped opening — which is a
strange way to punish somebody for being thorough.

### Added — the visualiser stopped being a fixed picture

The spectrum in «Now playing» was the last surface in the application that a
skin could not touch. Three variables reached the scene — `--viz-primary`,
`--viz-secondary` and `--accent-glow` — and in a stock skin **all three were the
same colour**: the first two both compiled to `var(--accent)`, and `tinta()`
throws the alpha away, so the third came back as that same RGB. Both `mix()` in
the fragment shader were therefore no-ops, and the whole scene reduced to
«accent times light» — a picture with one colour in it, inside the part of the
program whose entire point is that you choose the colours. A fourth variable,
`--viz-glow`, was declared, compiled into every sheet, checked by a fidelity
test, and **read by nobody**.

There are eighteen `canvas.viz.*` tokens now, and they are not all colours.
Three say what the scene is painted with: `primary` at the top of a bar,
`secondary` at its base — a dark value now, so that the gradient which used to
be a no-op is a gradient — and `tip`, the lit crest, which used to borrow the
accent's glow and is now a colour of its own. Six say what the room is shaped
like: `width`, `depth`, `height`, `fill`, the `lens` in degrees and the height
of the `eye`. Nine say how it behaves: where the `haze` starts, how strong the
`reflection` is, how much `ambient` light there is, how far the camera `sway`s
and how hard the `beat` pushes it, the `attack` and `release` of a bar in
milliseconds, and the `floor` in decibels.

Every numeric one carries bounds, and that is not tidiness. The Studio's slider
falls back to `min ?? 0` and `max ?? 1`, so a `Number` with no limits gets a
0..1 control that silently truncates whatever you drag onto it — which is
exactly why `canvas.viz.glow`, whose value is 20, could not be edited at all
until today. `canvas.scrubber.glow` gains bounds for the same reason, 0..40;
the two skins in this repository hold 6 and 10, so nothing that ships from here
has to move.

**The Studio shows the scene moving while you paint it.** Until now the preview
mounted an empty `<canvas>` with a dashed outline and a comment saying the scene
could not be lit «because there is no audio». That was a reason about the
*source* and not about the renderer, and the doctrine of that file is that where
a component can be mounted it is used and not imitated. So the real one is
mounted, on a synthetic source: a bass drum, a snare, a hi-hat, a bass line and
a pad on a grid of bars, written closed-form in the event number and allocating
nothing — which means two authors on two machines see the same image, and a
screenshot becomes a review document instead of an anecdote. It stops on three
conditions, and the second is not optional: unmount, a hidden window, and the
canvas scrolled out of view. The real scene falls asleep on silence; a synthetic
signal never falls silent, so without that guard the Studio left open behind
another window would burn a GPU indefinitely. With reduced motion it pushes one
row and stops: a still, correct picture of the colours.

**Four ready-made blocks** — «Classic», «Curated», «Flat» and «Deep» — each
applied in a single undo step. The strip that offers them is drawn generically
from the group of the token you have open, so the panel still names no token;
the blocks themselves live in Rust next to the registry, so the existing
validator owns them. One test applies each of them to `plain` and asserts the
result parses and warns about nothing, which catches both a token that has
disappeared and a number that has fallen outside its bounds — the two ways a
table of presets rots.

It is worth saying exactly what «Classic» does and does not do. It writes two
values, putting `canvas.viz.secondary` and `canvas.viz.tip` back onto
`color.accent`, and that is enough: both `mix()` collapse again and the 2.2.x
palette is back. It does not repeat the other sixteen, because they are already
at yesterday's number — the registry's defaults were *measured* off the 2.2.x
renderer rather than chosen, and repeating one here would be a second copy of a
default, the first thing to diverge the day the default moves. What «Classic»
cannot bring back is the reflection. That used to be a flat alpha, identical
from the floor to the top of a bar; it now fades upward, and it changed for
**every** skin, because it is the renderer drawing a reflection differently and
not a value that somebody moved. A knob for «draw it the old way» would be a
token that describes a version instead of describing an image, which is the kind
of knob this registry does not keep.

*Deliberately not done: no enumerated `TokenKind` for the presets.* It was the
obvious shape — a token whose value is one of four names — and it would have
made the presets the first entry in the registry to hold a **choice** rather
than a **value**. Everything downstream of `TOKENS` assumes a value: the
compiler writes it into a sheet, the Studio picks a control from its type, the
validator checks it against limits. A choice would have needed a fifth answer at
each of those points, in exchange for something a bundle of ordinary values
already expresses exactly. The four blocks write ordinary values, and a skin
that has applied one is indistinguishable from a skin whose author typed them.

*Deliberately not tokens, and it is a short list with one rule behind it:* a
number that is a budget, a correctness rule or a guarantee is not an appearance.
The half minute of memory, the number of floors in the cascade, the box budget
and the 33-millisecond step are the module's thesis; the 1.5 cap on device pixel
ratio defends somebody else's fan and battery; the lowest eighth of the bands
that drives the camera is a correctness rule; and the 0.004 minimum bar height
is the guarantee that says «it is there, and right now it is at zero» — a
guarantee with a knob on it is a guarantee somebody can take away.

**One thing came free.** The opening fade was a literal 500 milliseconds. It
reads `motion.dur.3` now, which is 450 by default: fifty milliseconds shorter,
imperceptible, and a skin that declares its long overlays slow gets a spectrum
that arrives slowly to match.

### Added — Settings › Playback: whether the spectrum shows, and what it may cost

The scene still starts off — somebody who opens «Now playing» came to look at
the cover — but the `i-eq` button used to forget the answer at every launch, and
now the choice sticks. `player.spectrum.visible` is a row in `settings` like
every other preference, and it **travels in a profile**, because «I want to see
the spectrum» is a taste of the person listening and stays true on any computer.

Beside it, `player.spectrum.quality`: automatic, high or low, automatic by
default, and the **third key deliberately kept out** of the profile's inclusion
list, after `player.queue` and `player.output`. The reason is `player.output`'s:
it describes this machine's graphics card, and «high» carried from a desktop to
a laptop names hardware that is not there. What makes this one worth arguing
about is that, unlike the other two, the damage would be **invisible**. A queue
naming rows that do not exist shows up immediately; an audio output that is gone
falls back to the system default and you notice. Here the scene simply keeps
drawing — worse, and hotter, on a machine nobody measured. A defect that never
surfaces is a defect that never gets fixed, which is why this omission needed
more argument than the two before it, not less.

There is no `sane()` clamping the value by hand. `Qualita` is
`#[serde(rename_all = "lowercase")]`, an «ultra» simply fails to deserialise,
and `read_json` already declares that malformed counts as absent — so the clamp
falls out of a rule written once instead of being re-implemented here. The
setter takes a `String` and gives back a `Qualita`, and that asymmetry in the
signature **is** the clamp, made visible to whoever calls it.

The card went into **Playback** and not «Appearance», and the line behind that
is worth stating because it is the one that divides this work in two: a skin
says how the scene looks, a setting says how much *this machine* is willing to
spend on it and whether it starts lit. The key's domain is `player.*` like
every other resident of that section, and «Appearance» is where the look lives
— which, by that line, is precisely the half that is not a setting. The card
brings no new CSS with it, and its entry in the settings search carries
symptoms among its synonyms — fan, battery, GPU, power draw — because those are
the words somebody types when they arrive here.

**And a promise nobody was keeping is now kept.** The comment on
`player.spectrum.bands` said the number of bars does not disappear when you
change device, «because preferences travel with the backup and with the sync».
That was not true of this key, and it is not true of nearly any key: the Drive
backup copies **two** rows of `settings` — the watched folders and the active
skin — and the sync copies **three**. The only mechanism that carries a
preference from one computer to another is the profile, and this key was not in
its list. It is now, next to `player.spectrum.visible`, and both comments have
been rewritten to describe what happens rather than what would have been nice.

*Deliberately not done: the bar count did not move into Settings.* The
difference between sixty-four bars and five hundred and twelve is not something
you can imagine from a number on another screen — you choose it while looking at
it, which is the argument already written where the control lives. The card in
Settings says where it is, and leaves it there.

### Added — Settings › Playback: choose the output, and a player that follows the cable

Until now the audio output was not managed at all: `uscita.rs` opened
`default_output_device()` and that was the whole of it. No list, no choice, no
way to send Rymembra to a USB DAC while the system stayed on the speakers —
`output_devices()` was not called anywhere in the workspace. What existed was
only fault *detection*: cpal signalled a dead stream, and a red band offered
**Reopen**, to be pressed by hand.

Three things were wrong with that, and all three are fixed.

**The band was a dead end.** Nothing ever looked to see whether a device had
come *back*: plugging the headphones in again did nothing, and the application
started without a sound card stayed a browsable catalogue until the next
restart. A new thread, `rymembra-dispositivi`, now re-reads the list every two
seconds and reopens by itself. It is a thread of its own and not the clock's:
enumerating WASAPI is a system call that a misbehaving driver can sit on for
hundreds of milliseconds, and the clock moves the scrubber four times a second.

**A changed default was invisible.** Switching output from the Windows settings
does not invalidate the endpoint that is already open: cpal raises no
`StreamError`, the `perso` flag stays down, the position keeps advancing, and
the sound keeps coming out of the previous card with nothing saying so. There
was no fault to see, which is why the comment in `uscita.rs` claiming to cover
«headphones unplugged, card changed» only ever covered the first. The watcher
does not look for faults: it asks `dispositivi::scegli` — **the same function
that decides at open time** — what it would open now, and compares that with
what is open. One line, and all four cases fall out of it.

**And now you can choose.** Settings › Playback grows an *Audio output* card:
system default, or a card by name, saved in `player.output`. The list keeps
itself up to date — there is no «refresh» button, because a refresh button is
the admission that a list can be stale. A device that is chosen and then
unplugged stays in the list, greyed out: removing the row would put the dot back
on «system default», that is, would claim the preference had been forgotten when
it is still written and will hold again as soon as the cable goes back in.

`player.output` deliberately stays **out** of `profilo.rs`'s inclusion list: it
is the name of a sound card, the machine-specific fact par excellence, and a
profile carrying «FiiO K11» to another computer would name nothing there. A test
holds the omission in place, because in an inclusion list a deliberate omission
and a forgotten one look exactly alike.

### Added — a chat inside the Skin Studio: ask for the change instead of writing it

The Studio already knew everything a language model needs in order to work
inside it, and told nobody. The vocabulary of what a skin may repaint is
**closed and declared** — 58 tokens with their type, 52 components, 11 effects
each with a minimal example produced by the real parser, the words allowed in a
shell node. Validation is **complete and never fails**: it answers with
positioned errors, warnings, measured contrasts, and a «did you mean» for every
misspelled name. And the source of truth is **text**, edited by path through six
pure functions with undo already wired to every write.

That is exactly the shape a model works well on: a closed schema to put in the
prompt, a textual format to edit by paths, and a validator that says what is
wrong in words the model can use to correct itself. All that was missing was
somebody to ask.

There are **two modes**, switched in the panel's header, and they are two cuts
of the same gesture — who presses Apply:

- **Agent** (the one it opens on) — the model applies, re-reads the validation
  **of the result**, and fixes what it broke. At most four rounds, with a Stop
  button that interrupts within a beat. Warnings do not restart a round: in the
  Studio a warning does not block an export, and it must not block this either.
  Neither does a round that changed nothing, nor one that produced the same
  document as the round before: a model that has dug its heels in would
  otherwise cost four paid requests for one result.
- **Proposal** — the model proposes, the panel shows the diff between what you
  have and what you would get, and you decide. It is the mode in which you learn
  what a request actually does.

It opens on Agent and not on Proposal, because Agent is the answer to the
question the panel exists for — «change this». Opening on Proposal would put a
step in front of every edit to guard against a gesture that is already reversible
twice over.

Either way the change goes through the same path a dragged slider does, so
**Ctrl+Z takes it back in one go**; in Agent mode a snapshot is taken before the
first round, because four rounds are four edits and undoing them one at a time
would be the wrong punishment for having tried.

The changes travel inside a fenced `rymembra-patch` block rather than through tool
calls, and that is not a shortcut: small local models get tool calling wrong far
more often than they get a fenced code block wrong. Reading that block is done
in Rust, in `rymembra-ia`, because it is the function that receives the least
predictable input in the whole application and `npm run verify` has no
TypeScript tests. Nine well-formed operations and one crooked one are worth
nine: what is rejected is named, not thrown away with the rest.

A step of a path is an object key **or a position in a list**, and that is the
difference between a chat that can repaint a gradient and one that cannot. A
skin manifest is full of lists — `parts.<name>.background` is a stack of layers,
every gradient carries its `stops`, a shell node carries its `children` — so the
most ordinary request there is («warm up the card's gradient») lands on
`["parts","section-card","background","0","stops","0","color"]`. Writing at the
position equal to a list's length appends to it; removing a position shifts the
rest down; a position further out is refused, because a hole in a list is a
`null` in the document. What cannot be honoured is not honoured halfway: the
operation is rejected **by name**, in the same list of reasons the model gets
back in Agent mode.

### Added — Settings › AI Models: four providers, several saved profiles

- **OpenRouter** for remote models — the only one that wants a key.
- **Ollama** (`http://localhost:11434/v1`) and **Bionic / LM Studio**
  (`http://localhost:1234/v1`) for models running on your own machine. Bionic is
  LM Studio's new agent app; it exposes no HTTP API of its own, so what Rymembra
  calls is LM Studio's local server — Developer tab, Start server.
- **Custom**, for any other OpenAI-compatible endpoint.

Several named profiles can coexist and one is active at a time. Each key lives
in the **operating system's keychain**, one entry per profile, never in the
library database and never crossing the IPC boundary: the core reads it an
instant before each request. Deleting a profile deletes the secret first and
stops if it cannot — otherwise the list would lose the only place where the name
of that keychain entry was written.

The «Test» button and the model list are the same request (`GET /models`): a
service that answers it answers everything — right address, process running, key
accepted.

OpenRouter counts tokens while streaming, but only tells whoever asks: Rymembra
asks, so the count under a finished answer is a real number on the one provider
of the four that charges for it.

### Added — models that think out loud, and the panel that shows it

A model that reasons before answering writes in two places. The OpenAI protocol
has `delta.content`; the ones that think add `delta.reasoning` — OpenRouter,
vLLM — or `delta.reasoning_content` — DeepSeek, LM Studio, part of Ollama — and
put **all** the reasoning there, which on a large model runs for a minute before
the first real word arrives in `content`.

Reading only `content` gives a panel that sits silent for that minute: anyone
watching concludes it is broken and presses Stop long before the answer. Mixing
the two gives a block of changes with the model's own discarded attempts inside
it, which does not apply. So the two travel separately all the way to the
window, which draws the reasoning in its own dimmed block — open and showing its
tail while it arrives, closed inside the message once the answer is there — and
never sends it back to the model or through the operation extractor.

### Added — two more ways for a service to be honest about failing

- A service that **ignores `stream: true`** and answers with the whole document
  at once is now read instead of refused. The answer is there and identical; a
  request that worked, and on a paid provider one already paid for, should not
  come back as an error.
- `ia.noAnswer`, for a service that accepts the request and closes without
  saying anything. It used to come out as `ia.badResponse` — «that was not an
  event stream» — which sends you to check the address, the one thing that is
  right. It happens on free models when the provider's queue expires before your
  turn, so it is retryable, and the sentence says to try again or pick a less
  crowded model.

### Added — `PRIVACY.md` § 2-quater

What the chat sends, and to whom. With a local model, nothing leaves the
machine. With OpenRouter or an address of your own, what leaves is **the skin
document you have open and what you type in the chat** — a design file and a
conversation. No track, no album, no playlist, no listening history, no file
name, no identifier of you or of this installation. And the note that choosing a
provider is choosing a privacy policy: Rymembra can tell you what it sends, not
what the other end keeps.

### Added — `rymembra-ia`

A new crate, and it earns its place by what it does **not** know: what a skin
is. It speaks the OpenAI-compatible dialect, decodes the event stream, and
recognizes a block of operations on any JSON document. The instructions that
describe tokens and components are built by the window, where the registry and
the document already are, and arrive as a message like any other.

The two pieces that get things wrong are the two that test without a network:
the stream decoder — because chunk boundaries have nothing to do with event
boundaries, and the resulting defect only shows up on long answers — and the
operation extractor. Both have a test for every way they can fail, one byte at
a time included.

No new dependency: `THIRD-PARTY-NOTICES.md` is unchanged.

### Added — Settings › Closing and background: the X can stop quitting

The window has no decorations, so the three buttons in the corner are React
(`BarraTitolo.tsx`) and the X goes through `finestra_chiudi`, which calls
`close()` and not `exit()` — «the same road as the system button, the event and
whoever listens to it, instead of going around it». That choice was made for
another reason, and it is what made this possible without touching the title bar
at all: something finally listens on that road.

With the switch on, closing **hides** the window and the music keeps playing.
Nothing had to be moved to make that true: the audio has always lived entirely
in the Rust process — `rymembra-play`, threads `rymembra-uscita` and
`rymembra-decodifica` — and the page does not contain a single `<audio>`,
`AudioContext` or `mediaSession`. There is nothing, on the window's side, that
hiding it stops. The OS media card keeps working for the same kind of reason:
SMTC is attached to the window's `HWND`, and `hide()` does not destroy it, which
is also why hiding is right where destroying the window would have orphaned the
session.

An icon appears in the notification area: left click reopens, right click offers
**Show Rymembra** and **Quit**. It is not decoration — a hidden window with no way
back is a lost program — and that is why `vassoio::nasconde` does not ask only
whether the preference is on: it asks whether the icon actually exists. If the
system refused it, or if the labels have not come down from the window yet, the
X goes back to closing. That is the right failure of the two available.

The menu labels travel **from** the window (`vassoio_lingua`), because every
text the user reads lives in `lingue/` where `strumenti/lingue.js` checks that
each language has them all. Written in Rust they would have been the only two
outside that check, and the symptom — a menu half in one language and half in
the other — looks too much like a translation slip for anyone to report it.

The `tray-icon` cargo feature is now on. `tray-icon` and `muda` were already in
`Cargo.lock`'s graph: nothing new is downloaded, something that was there gets
switched on.

Minimize is unchanged, and off is the default. An update that turned this on by
itself would make a program someone believed they had closed vanish into the
tray, with the only evidence being music that will not stop — the same doctrine
as `player.autoplay`, seen from the other side.

### Added — the sheet is checked in both directions now

`strumenti/classi.js` already refused a class in the markup with no rule behind
it; it now also fails on a rule in `stile.css` that no markup and no part of the
registry ever names, with `ATTESE_FOGLIO` as the allowlist for the names that
are composed far from where they are written. It paid for itself at once: it is
what found `.blocco` and `.intestazione.playlist`, and what noticed that
`playlist` in `parti/Navigazione.tsx` had never had a rule of its own — now
declared in `ATTESE_CLASSI`, where a deliberate absence is written down instead
of looking like an oversight.

`verify.yml` runs `strumenti/classi.js`. The `verify` npm script already did and
CI did not, which is the half of the check that catches nobody.

New tests: twelve on `rymembra-skin::document::effetto`, five on `media.rs`, four
on `vassoio.rs` — with `deve_esserci` pulled out so there was something to test
— and three plus three on the predicates of `aggiornamenti.rs` and
`sincronia.rs`.

### Changed — the spectrum costs a fraction of what it cost, and stops when nobody is looking

The drawing loop never idled, and the reason was one line in the wrong place: it
rearmed itself with `requestAnimationFrame` **before** its own early return, so
the branch that existed precisely to stop drawing an empty room during a pause
returned from a frame that had already booked the next one. A full frame at
every refresh, for a scene with nothing in it, for as long as the window stayed
open.

Around that, the loop paid for the same things over and over. `camera()`
returned a fresh `Float32Array(16)` on every call, and it was called once per
frame.
Reduced motion was asked by constructing a new `MediaQueryList` every frame
instead of subscribing once. The canvas size was taken from `clientWidth` and
`clientHeight` inside the loop, which is a layout read. And three tokens were
read off a live `CSSStyleDeclaration` every frame, under a comment claiming that
«costs nothing»: it does not — `getPropertyValue` on a live declaration forces a
style recalculation if the style is dirty, and the scrubber dirties it twenty
times a second.

None of that happens any more. Nothing is allocated per frame: the matrix is
written into a preallocated array, and the camera's direction is three scalars
instead of two arrays. The size arrives from a `ResizeObserver` on the canvas,
computed from `contentBoxSize` without touching layout, with `onScaleChanged`
covering the move to a monitor of a different density. The tokens are read **on
invalidation** and not per frame, and compared one at a time rather than as one
signature — so dragging a slider in the Studio costs one eyedropper and not
eighteen. The flag that asks for a re-read is raised by three narrow
`MutationObserver`s and a half-second safety net, and never by a `subtree`
observer on `document`, which would have fired for every row of every list that
repaints — that is, it would have been the cost this work exists to remove.

**And there is a rest machine, with four states:** alive, dozing, hidden and
lost. Alive goes to dozing on the silence rule that was already there, once the
past has finished leaving the room. Dozing goes back to alive on **any** event
whose maximum is above four, unconditionally and before every other check: that
is the strap that prevents the one failure worse than any waste this entry is
about, a black scene with the music playing. Hidden comes from
`visibilitychange` **or** from a resize to zero area confirmed by
`isMinimized()` — on Tauri
`document.visibilityState` is not reliable enough to be the only signal, and on
Windows a minimised window announces itself as a resize to nothing.

Being hidden **closes the tap**. `ipc.spettro(false)` shuts the emitter thread
and the tap inside the engine: thirty 4096-point transforms a second that stop
happening while nobody is looking at their result. It is the largest single item
of processor time in this release and it costs four lines, with one owner
remembering the tap's state so that unmounting cannot turn it off twice. If
WebGL 2 is missing the tap is never opened at all — until now it stayed open in
a different effect, and the engine transformed audio thirty times a second for a
canvas that drew nothing.

Rust got lighter in two places. `trasformata()` allocated a 4096-element vector
of complex numbers on every call — 32 KB, thirty times a second — while the
comment directly above it claimed to work «in the same space». The bit-reverse
permutation is now composed with the windowing in a single pass into a buffer
allocated at birth, guarded by the test asserting that the transform conserves
energy, which falls over immediately if that composition is wrong. And the ten
octave bands are behind a switch that is off by default: the ten-bar strip under
the cover art that used to draw them is gone, nothing else has ever received
them, and computing them was a scan of every bin and ten logarithms, thirty
times a second, for a number that landed in a field and died there. The function
is not deleted — the reduction is correct and belongs to the equaliser — so the
day a ten-bar strip comes back it gets switched on instead of rewritten.

**A lost context now comes back.** `webglcontextrestored` was not listened for
at all, so a driver restart or a laptop switching cards left a dead canvas until
the screen was closed and reopened. It rebuilds the two resource records and
**reloads the texture from the CPU-side rings**, which survived because they
live in ordinary memory and not on the card: half a minute of history comes back
with the picture.

Two smaller things in the shader belong here because they are behaviour and not
tidying. The `discard` is gone — with blending off and the colour premultiplied,
writing a near-zero `vec4` composites identically, but it also writes depth, and
a `discard` anywhere in a shader disables early-Z for the entire draw call. On a
grid seen edge-on, where overlap is nearly everything, that was the largest win
this shader had to give. And below a reflection strength of 0.004 the first
`drawElementsInstanced` is skipped outright: half the draw calls, free, for any
skin that asked for no reflection at all.

### Changed — reopening now resumes, and 2.3.0 says the opposite of 2.2.0 on purpose

2.2.0 wrote, in `riapri_audio` and in `ipc.ts`, that reopening had to be a
command and never automatic: cpal opened the system default, so unplugged
headphones meant a default back on the speakers, that is music in an office, at
night, in a meeting. It was right for as long as the output could not be chosen.

It can be chosen now, so the reasoning is reversed and the comments that carried
it have been rewritten rather than left to contradict the code. Whoever does not
want the sound to move pins their card, and the preference outranks the system
default; whoever stays on «system default» has asked precisely to follow the
system. What survives is the other half, and it still holds: the position is
restored, and the music restarts **only if it was playing**. Somebody who had
paused and then unplugged the headphones asked for nothing, and `Ripresa` now
carries that bit, read in the instant of the fault — the engine that reopens is
a new engine, and knows nothing of what the old one was doing.

**And the window says where the sound went.** Pressing Reopen used to say by
itself that something had changed; now the sound moves on its own, and without a
line saying so you hear the music come out of the speakers without knowing why.
There are two bands instead of one: `role="alert"` in warning colours for «there
is no audio», which stays and has a button, and `role="status"` in the accent
colour for «the sound moved to X», which leaves by itself after six seconds.
Giving both pieces of news in the same red would teach people to ignore the one
that matters.

The manual button stays. The watcher looks at the *list*, and there are faults a
list does not tell: a driver that wedges leaving the endpoint in place, an
exclusive-mode open stolen by another application. There the device is still
there with the same name, and there is nothing to compare — the button is the
last word.

**Deduplicated on the way past.** The band was written twice, in `App.tsx` and
in `parti/Colonna.tsx`, with the same `tSe` fallback and the same button in two
copies written months apart. Needing a third for the moved-device message meant
three places to update one sentence, so it is now one component,
`parti/AvvisoAudio.tsx`.

### Changed — what a 27B model on this machine taught the reader

Everything below was written against a real local model answering real requests,
not against a guess at what a model does. Five things, and each one was a round
that produced nothing until it was fixed:

- **The output contract is repeated after the document.** In front of it alone
  it lost: between the rules and the answer sit the vocabulary and twenty
  kilobytes of manifest, and the last shape a model sees is the shape it
  imitates — it answered with a ```json block holding a rewritten fragment.
  With eight lines at the end, the same model and the same question produce a
  `rymembra-patch` block.
- **JSON Patch spellings are read, not refused.** A model that has read ten
  thousand JSON Patches writes `path`, `value`, `replace`, `set`. Nothing in
  those is ambiguous inside a list of operations, and refusing them cost a round
  for a word. The protocol is still the Italian one; these are spellings that
  are read, never taught.
- **`add`, `push`, `append`, `insert`, `prepend` are the exception, and are
  refused** — they mean «insert before», which is not what "scrivi" does, and
  accepting them would silently overwrite the layer the model meant to push
  down. So the reason does not only say no: it says how, which in Agent mode is
  all the next round needs.
- **A rejected operation is named by its path**, not only by its number. Told
  «operation 1 was rejected», the model replied that it no longer knew which one
  that was and asked for it again — a correction round spent asking.
- **A round where nothing applied says so**, and asks for the whole change
  again. «Do not repeat what already works» after a round in which nothing
  worked told the model something was worth keeping, and it concluded there was
  nothing left to write.

With those five in, the request «warm the section-card gradient towards the
palette's brass, and add a vignette on top of that stack» comes back in one
round as three well-formed operations, applies, keeps the stack a stack, and
validates.

### Changed — the promise about requests in the clear, rewritten to be true

`PRIVACY.md` § 7 said: «No request in the clear. The HTTP client refuses
`http://` by construction.» Ollama and LM Studio speak plain HTTP on loopback
and cannot do otherwise — they have no certificate and cannot have one.

There were three ways out and two were wrong: dropping `https_only` (throwing
away the protection for everyone to fix one case), or calling those services
from the window with `fetch` (which would break the content policy and make the
window the one place in Rymembra that talks to the network on its own).

The third: a client that accepts `http://` **only towards this machine**, with
the host checked **on every request** and not once when the profile is saved,
and with redirects disabled — otherwise a local server answering «302
`http://elsewhere/`» would carry the request out of the house in the clear,
which is exactly what the host check exists to prevent. `localhost@evil.com` is
not this machine, and the check knows it.

The sentence in § 7 now reads: no request in the clear **leaves this computer**.
It is a weaker promise, and it is written out loud, because a strong promise
quietly worked around is worth less than a weaker one you can check.

### Changed — the settings index has groups, and AI Models moved

Thirteen entries in a column are not an index. The index now carries four
headings — **Preferences** (folders, appearance, AI models, closing),
**Listening**, **Services**, **The program** — and the sections themselves are
unchanged: same cards, same order inside each group.

*AI Models* was first placed after *Scrobbling*, and the comment defending that
was a good one: three cards in a row about a service Rymembra exchanges something
with, and models are the only setting in the whole program that can send
something the **user wrote** off this computer. What that ordering was
protecting, though, was that the question «what leaves, and towards whom» got
read — and an index is not where anyone reads it. It now sits inside the models
card, where the key gets pasted. The comment was rewritten rather than left to
contradict the code.

`ui.closeToTray` travels in `profilo.rs`'s inclusion list: how someone wants the
close button to behave is a habit, not a fact about this machine — the opposite
of `player.output`.

### Changed — the shape of the code, with the behaviour left alone

`apps/desktop/src-tauri/src/riproduzione.rs` was 3803 lines. It is now the
`riproduzione/` folder: `mod.rs` (the player, the state, the basic commands, the
two-locks rule), `flusso.rs` (the track that is not a file), `fili.rs` (the
preparer, the clock, the spectrum, the saves), `uscite.rs` (devices), `suono.rs`
(volume, EQ, normalisation), `riapertura.rs`, `coda.rs`. `main.rs` is untouched:
the commands still arrive through `mod.rs`'s `pub use`, so the split is
invisible from the side that registers them.

The three identical periodic threads — cloud, sync, enrichment — now come from
`stato::avvia_filo_periodico`, next to `Turno` and `aspetta_la_raffica`, where
that kind of timing already lived. `analisi` and `aggiornamenti` deliberately do
not, and the docblock says why rather than leaving the next reader to decide
whether they were forgotten.

«The extension you can get out of a URL» was written three times — the window,
the catalogue fetch, and a fresh copy that had just been born in `rymembra-app`.
Three copies of one rule are three answers waiting to diverge, so it now lives
once, in `rymembra_domain::indirizzo`. In the same spirit `rymembra-app` had nine identical
`db_error` and two «now in milliseconds»; they are `library::db_error` and
`library::now_ms`. In `rymembra-play`, `causa_perdita` and `codice_perdita` are
derived from one table instead of two lists that had to be kept in step by hand.

About forty items in `core/`'s crates became `pub(crate)` — each was used only
inside its own file — and every remaining `#[allow]` in `core/` is now
`#[expect(…, reason)]`, which fails when the thing it excuses goes away. The one
exception lives inside the `catalogo!` macro and is documented there. This does
narrow the public API of `core/`'s crates for anyone consuming them from outside
the repository: nothing in the tree did.

In `App.tsx` the cloud/sync/enrichment cluster is a `useNuvola` hook in
`nuvola.ts`, and `ipc.ts`'s DOM side effects — `applicaSkin`, `applicaAccento`,
`urlCopertina` — are in `aspetto.ts`, which leaves `ipc.ts` about talking to the
core. Four dead exports went with them: `linguaAttiva`, `indirizzoNodo`,
`percorsoNodo`, `NOMI_WIDGET`.

`stile.css` lost 252 lines of rules no markup wore any more — the `.mini*`
family of a miniature player that no longer exists, `.solo-voce`,
`.con-suggerimento`, `.blocco`, `.intestazione.playlist`. 10 557 lines to
10 305.

### Fixed — a fault that was perfectly recorded and perfectly mute

`ia.badResponse` carried the service's own explanation in a field of the error
code, and the fields of an error code do not cross the IPC boundary and are not
written to the diary. The line in the log read `ia.badResponse cause=—`: the one
piece of information that says whether the fault is theirs or ours, collected
and then dropped one step short. It now travels in the cause, where both the
diary and the window can see it.

### Fixed — the cursor dragged to the end said the file was damaged

**Dragging the cursor all the way to the end of a FLAC answered «This file is
damaged and cannot be decoded. If you have another copy, replace it and scan
again.»** On a file with nothing wrong with it, and with no «Retry», because the
catalog declares `playback.decodeFailed` never retryable. Not now and then:
every time.

`Decodificatore::cerca` handed symphonia the millisecond it had been asked for
without ever comparing it to the real length of the stream. symphonia 0.5.5
refuses with `SeekError(OutOfRange)` the moment `ts > n_frames` — FLAC, WAV,
AIFF, Ogg, MP4 — and `codec_params.n_frames` **was read nowhere in this
project**. The fallback translated that refusal into `playback.decodeFailed`.

The two numbers don't agree, and by construction they can't, which is the heart
of it: the duration the window shows comes from the **database** — written by
lofty at scan time, or taken from a remote catalog's metadata for a streamed
track, or rewritten by an import from outside — while the length symphonia
accepts is the container's, which `enable_gapless: true` shortens further still
by dropping the encoder's padding. The cursor dragged to the end sent
**exactly** the database's duration.

Eight routes arrived there with no ceiling over them: the cursor, synced lyrics
(where an `.lrc`'s timings are allowed to overrun the end by **ten seconds** and
stay clickable), the sync editor, the media keys, the keyboard, «resume where
you left off», the network's own «Retry», and the fingerprint pass.

So the ceiling lives in the **decoder**, the one place that holds the format
reader and therefore the only length symphonia will agree with; from there it
covers all eight. A margin of 120 ms, which sits under the granularity that
seeking already has — a FLAC block is 4096 frames, about 93 ms at 44.1 kHz.
Where the ceiling can't reach — MP3 declares no `n_frames` and runs out of bytes
scanning forward, that is `IoError(UnexpectedEof)` — the refusal is taken for
what it is, a track that has ended: the queue moves on instead of stopping with
a warning. **The network is looked at first**, and that needs saying: a share
that dies during a seek arrives as an `IoError` too, and taken for «end of
track» it would vanish in silence, with no «Retry» and no point to come back to
— that is, it would reopen exactly the wound 2.1.0 had closed.

**And the silent damage, which is worth a paragraph of its own.** On the
fingerprint route the same seek became `Misurato::Negata{ILLEGGIBILE}`: a
healthy track with a wrong duration in store was marked **unreadable**,
disappeared from affinity and from autoplay, and left not one line in the diary.
The fingerprint's window is now measured on the real length of the stream when
there is one.

Two callers took a ceiling of their own anyway, because the one at the bottom
would have saved them by changing what the gesture meant. «Forward five seconds»
from the media keys, pressed three seconds from the end, would have become «next
track» instead of «go to the end» — `apps/desktop/src-tauri/src/media.rs`, where
the function's own comment already promised «without leaving the track» and the
code did nothing but `saturating_add`. And the window's cursor now sends the
number it was already *showing* (`apps/desktop/src/parti/Scrubber.tsx`).

### Fixed — a reopened device puts the needle back in the groove

2.1.0 taught the application to say that the sound card had gone and to offer
**Reopen**. What was left was that reopening **lost the position**: the new
engine is born with nothing open, and the track started over — a twenty-minute
song unplugged at the fourteenth minute began again from the top. It was
declared in the tooltip, as a thing given up on.

Now the clock thread, in the exact instant it sees the device disappear, notes
the track and the millisecond with the **same** function the network branch was
already using — a note that lives outside the player's lock precisely so that it
survives the engine being replaced — and «Reopen» opens that track at that
point. **Playing again — but only if it was playing**: the note carries that bit
too, read in the same instant. This paragraph used to say «paused, always», and
the reason was a good one: `cpal` opens the system's *default* device, which
after an unplugged cable may be the laptop's speakers, and hearing the music
start on its own in a meeting is a defect. That reason fell with the output
picker, for the reasons set out under *reopening now resumes* — whoever does not
want the sound to move pins their card. What is left of it is the other half,
and it still holds: somebody who had paused and then unplugged asked for
nothing, and stays paused. `riapertura.rs` records the superseded rule next to
the branch that replaced it, rather than leaving the comment to contradict the
code. The tooltip in `it.json` and `en.json` has been rewritten, because it
promised the opposite.

**And the band no longer speaks two languages.** The cause of the fault was born
as an Italian sentence inside the engine, crossed the IPC boundary, and was
printed raw next to a translated string: with the interface in English it read
**«There is no audio. dispositivo non più disponibile.»** — half a line in one
language and half in the other, in the one panel that opens when something has
already gone wrong. What crosses the boundary now is a code, which gets
translated; the diary goes on writing the Italian sentence, because the diary is
Italian all the way through. It is the rule the same file already wrote for
`motivo_prossimo`: the code and not the sentence.

### Fixed — Rymembra introduced itself as version 0.1

To MusicBrainz, the Cover Art Archive, iTunes, Deezer, LRCLIB and ListenBrainz,
Rymembra said it was **`Rymembra/0.1`**, and had done since the beginning: the string
was written by hand in `core/rymembra-net/src/http.rs`, and
`strumenti/versione.js`, which keeps the other three declarations of the version
in step, never looked at it. Whoever runs MusicBrainz asks for a recognizable
version, and presenting one that doesn't exist is the way to get rate-limited —
that is, to trip exactly the switch that then stops an enrichment pass. The
compiler writes it now.

### Fixed — a prevented close no longer shuts down half the program

`main.rs`'s run loop raised `spegnimento::chiedi()` on *every* `CloseRequested`,
and that flag never comes back down by declared design. Left as it was, hiding
the window would have produced the worst of the two possible failures: music
still playing while the clock, the spectrum, the device watcher, the resume
position, scrobbling and the system media card all stopped for good — a live
program behaving like a dead one. The block is now guarded, and a close that was
prevented is not an exit.

### Fixed — one door for every core event, and dialogs that answer the keyboard

`useAscolto` (`pagine.ts`) carries a docblock that names the bug it exists to
prevent: a bare `listen()` cleaned up with `promessa.then(stop => stop())`
subscribes a second time when the effect restarts before the promise resolves,
and from then on the event arrives twice. Roughly twenty places in the frontend
were still writing exactly that pattern — the description of the mistake and the
mistake itself living in the same tree. All of them go through the hook now. On
`tauri://drag-drop` the second copy was not merely noise: a dropped skin
installed itself twice.

The worst case was `parti/LetturaLink.tsx`, which resubscribed at every open.
Fixing it has a declared side effect: the link bar can now appear already filled
in rather than empty. That is what subscribing once and keeping the subscription
costs, and it is the smaller of the two behaviours.

**Dialogs and menus can be driven from the keyboard.** `Chiedi.tsx` declares
`role="dialog"` and `aria-modal`, traps Tab inside itself, and gives the focus
back on close — when whoever opened it is still mounted and still focusable,
which is the only case in which handing focus back lands anywhere. `Menu.tsx`
walks with the arrows, Home and End, and restores focus too. The equalizer panel
declares `aria-modal`. A dialog that cannot be left without a mouse is a trap,
and these were.

**`import_esterno::salva_rapporto` no longer writes to stderr.** It held the
core's only `eprintln!`, and it announced a policy the code already states
better: the «carry on anyway» is right there in the `let … else`.

### Fixed — a library on a network share no longer freezes the window

Three Windows `Application Hang` events in one morning, the music on an SMB
share over Wi-Fi, and not one line in the diary. A scan held the library's lock
from beginning to end while opening files that, on a share which is slow rather
than broken, never fail — they wait — and every synchronous command waited with
it, the covers the window asks for and the shutdown included. The scan now asks
for the connection one phase at a time and holds nothing at all while it reads
the disk, and every step on the filesystem has a deadline: fifteen seconds of
silence between two files while walking, twenty-five to read one track. A root
that stalls is skipped without deleting anything — files nobody managed to
enumerate are not files that vanished — Cancel is heard during the walk too,
removals match the path as well as the id, and one unreachable root no longer
aborts the roots that still answer.

Around that: covers are read without the lock, a second scan is refused with
`library.scanBusy` instead of queueing, quitting gives the library 400 ms and
then leaves anyway after telling the scan to stop, and the diary finally says
`[stato] lucchetto della libreria non preso in 2 s: filo «…»` when someone
waits. Playback had the same silence in another shape: the decode thread was
spawned and its handle thrown away, so a panic on truncated bytes left the
output feeding zeros with «playing» still on the screen. It is watched now — a
fall raises the same reopen flag with a cause of its own, «the decoder stopped»,
and the engine gets rebuilt instead of staying mute; a replaced engine no longer
announces events, a track that has already brought the thread down is not put
back on, and the sample rate and channel count a file declares are checked
instead of standing in for an invented 44 100.

---

## [2.2.0] — 2026-09-05

**Minor and not patch, because of the database.** This version brings two
migrations, `017_affinita` and `018_settimana`, and by the rule at the top of
this file every migration forces a minor. Migrations only go forward: coming
back from here to 2.1.0 is not uninstalling and reinstalling, it is restoring a
copy of the database made before updating.

### Added — affinity: Rymembra starts to know what your music is made of

When a record ended, Rymembra proposed the next track through a cascade of five
rules — same album, same artist, same genre, an unplayed favorite, any track at
all — which in its own comment declared of itself: «because it isn't a
recommender». That was true. Now it is one, and the cascade has stayed
underneath as a floor: when there is nothing to reorder on, it answers exactly
as it answered before, and there is a test that verifies it.

The score comes from three independent layers, and each one that is missing
takes itself out of the way without breaking the others:

- **the sound** — a background thread decodes thirty seconds from the middle of
  each track, in mono at 22,050 Hz, and derives forty-seven numbers from it:
  means and variances of the mel-cepstral coefficients, centroid, rolloff,
  flatness and spectral flux, dynamics, tempo, and six transposition-invariant
  chroma magnitudes. All local, offline, and **no byte of audio leaves the
  house**. The 22,050 Hz is not a saving: above 11 kHz a 256 kbps MP3 and its
  FLAC diverge, whereas at that frequency they land on the same point — which in
  a mixed library is the difference between an engine that works and one that
  splits in two over the duplicates;
- **the culture** — «people who listen to this also listen to that», from
  ListenBrainz Labs, whose data is CC0. **Only the neighbors already in the
  library** are kept: a track you don't own isn't a recommendation, it's a shop
  window. A new section 2-ter of `PRIVACY.md` says at length what goes out, when,
  and what that request lets someone glimpse;
- **your listening** — `play_history` knows not only what you heard but for how
  long. Fraction completed, a six-month decay, and a penalty for what has just
  been heard.

The blend lives in `rymembra-domain`, with no I/O and no clock, and it
**redistributes the weights** instead of summing them: an absent layer doesn't
lower everyone's score, it takes itself out of the reckoning. With no network,
no MusicBrainz identifiers and no analysis done yet, the result stays defined —
three tests say so.

### Added — Monday: the first thing in Rymembra that changes on its own

The Home had four shelves — Resume, Recent, Added, Neglected — computed in one
query, and the same today as in a month's time if nothing was touched. They were
useful and they were not a reason to reopen the program.

Now at the top there is **Monday**: up to four collections of twenty tracks,
computed locally while the computer is idle, which stay put for seven days and
then become other ones.

- **Fished back** — what you loved and haven't heard for months, with past
  affection multiplied by forgetting, not added to it: a track played forty
  times and untouched for a year beats one played once and untouched for three.
  It is the collection no streaming service can write, because as far as it is
  concerned you own nothing.
- **More like this** — three coherent groups found on the sound fingerprints,
  named after what they actually contain: a genre if one is in the majority, an
  artist as a fallback, and nothing when there is no majority inside — because a
  name that describes two tracks out of ten is worse than no name.

The seed for the grouping is the Monday itself, and nothing else: next week the
collections are different ones without this week's being kept anywhere. What
came out seven days ago doesn't come out again, and after a month the old weeks
throw themselves away.

Two choices are worth declaring. **The collections are written once and not
recomputed**: `Fished back` looks at the last play, which changes precisely by
listening to the collection, and a collection recomputed on every opening would
consume itself while being used. And **the announcement disappears, not the
shelf**: once they have all been opened, Monday stays there like the other
shelves until the following Monday — making it disappear because you looked at
it would mean that opening it is the way to lose it.

No system notifications: `capabilities/default.json` is a closed list, and one
extra permission for a convenience is the wrong direction. Monday lives inside
the program.

The project's third collection — **Outside**, new music from the free catalogs —
isn't there, and the database constraint doesn't even admit its name: the
catalogs Rymembra knows can answer «do you have this exact track?», not «what
resembles this?».

### Added — «Radio from here», and a queue that says why

There was no entry point to a radio, on any screen. Now the right-click menu on
a track or an album opens **Radio from here**: a queue of thirty tracks seeded
from there, chosen by affinity and not by artist.

It is deliberately different from autoplay. Autoplay continues a **session**,
and its first step is the rest of the record — someone who put an album on wants
to hear the album. A radio continues nothing: it is an explicit gesture, the
record gets no precedence, and the pool is the whole library. With a ceiling of
three tracks per artist, because without one, the tracks closest to a track are
almost always the others on the same record — true, and useless. The ceiling
gives way when there is nothing else: better a monotonous radio than a truncated
one.

And the queue **says why**. Next to the track autoplay has just queued, the
reason appears: «continues the record», «sounds like this one», «people who
listen to this also listen to that», «you haven't heard it for months». No
streaming service does this, and none can: it would have to admit when it is
pushing something. Here there is nothing to push.

The three layers are not on the same scale — sonic similarity is worth 0.5
between two unrelated tracks, proximity is worth zero for almost everyone, taste
is worth zero for what has never been heard — so each has its own threshold, and
above that threshold the winner is whichever contributed most to the score. If
none reaches its own threshold, time remains, which is the most verifiable
explanation of them all; and if there isn't even that, the sentence is the step
of the cascade, which is always honest because it is how the pool was chosen.
The sentence is written by `lingue/`: the core sends a code, so «sounds like this
one» stays English for whoever has the interface in English.

### Added — the first launch reaches as far as the first note

Rymembra opened onto an empty room saying «add a folder from the settings», while
`%USERPROFILE%\Music` exists on a hundred per cent of Windows installations and
nobody was looking at it. Now the music folders the system declares are counted
one by one and offered **already ticked**: the gesture becomes «Continue». As
soon as the library has something in it, the big button stops saying «Continue»
and says «Listen» — and it remains the only click between installing and sound.
Anyone whose music is on a switched-off NAS skips and gets back the same empty
states as always, which have not been removed.

### Added — listen-only tracks now play

`FlussoHttp` was written, tested and imported by nobody: an Audius track
appeared in the list and didn't start, which is a broken promise displayed by
the interface itself. It is now wired into `riproduzione.rs`, and what reaches
the engine is indistinguishable from a file — identifier, duration, gain,
declared length, and therefore the cursor in its rightful place.

### Fixed

- `estensione_da_url` read the top-level domain as the extension:
  `https://archive.org` suggested an «org» container to the engine.
- Analysis yields the disk to the thread preparing the next track. An analysis
  that contends for the head produces exactly the gap between two tracks that
  2.1.0 had closed — reintroduced by a feature nobody asked for.

### Fixed — the application no longer dies while being closed

In the logs of people using Rymembra there were eight identical panics, on 2.0.1
and on 2.1.0, always the same: `cannot move state from Destroyed`. It was not a
defect of this version — it was there before — and it was the reason the
application «vanished» instead of closing, leaving behind a four-and-a-half
megabyte `rymembra.db-wal` that was never reabsorbed.

Background threads send events to the window: the clock four times a second, the
spectrum thirty. Sending an event, on Windows, means leaving a message in a
hidden window's queue. If the message was left an instant before the window was
torn down and delivered an instant after, whoever received it had no graceful
way out: it fell over. And since the release profile asked for
`panic = "abort"`, that fall took the whole process with it, without closing the
database.

Now the exit is a fact the program observes — `main` listens to the loop's
events, which it did not do before — and every emission goes through a single
point that goes quiet as soon as the shutdown begins. The system tray detaches
while the window is still there, instead of after. The release profile has moved
to `panic = "unwind"`: any panic, on any thread, no longer takes the process away
without closing the database — and a malformed file that brought the decoder down
no longer takes the application with it.

### Fixed — the window no longer freezes while you use it

Three places where the **thread that draws the window** was doing work that
wasn't its own, and for all that time the window did not respond:

- **the volume and equalizer sliders** opened a transaction on SQLite for every
  pixel — a dozen a second for as long as the slider stays under your finger —
  holding the player's lock and the library's together. The sound still changes
  immediately; the row on disk is written by the clock thread within a quarter of
  a second, and twelve changes become a single write;
- **the Monday collections** regenerated themselves from scratch on every entry
  into the Home. The mark for «already done» was the rows written, and a library
  that hasn't yet got enough to say writes none of them: for those libraries the
  whole computation — up to two hundred thousand vectors, three passes — was
  redone every time. Now what gets recorded is having run, not having written;
- **the tint taken from the cover art** held the library's lock while it opened
  the cover from disk, read the skin file and analyzed it. Now it holds it for
  the two questions that concern the database and lets it go before touching the
  disk.

### Fixed — various

- The automatic choice of the next track stopped with a database error if the
  current track had disappeared from `tracks` while it was playing — which
  happens when a rescan finds the file renamed or removed. Now it moves on to
  the next criterion, which is what the other steps of the cascade already did.
- A skin dragged into the window could install itself **twice**: the drag
  listener rewrote itself on every reload, and the asynchronous cleanup left two
  listeners alive for an instant. The listeners are now opened only once.
- A lyrics sweep that fell over halfway left the progress bar stuck forever: the
  failure channel had nobody listening to it.

### Changed — the README moves from essay to documentation

The document said the right things in the wrong register. It was written in the
second person, it addressed the reader, and it entrusted technical facts to
aphorisms that illustrated them instead of stating them: about forty em dashes in
three hundred lines, and paragraphs built as arguments rather than as manual
entries. On a music player that asks you to install an unsigned executable, that
tone works against the content — which is, for the most part, verifiable legal
reasoning.

Same content, impersonal register: no fact removed, the citations of YouTube's
policies and article 20 of the GDPR in their place, the em dashes down to six.
Plus the three things a README was missing to be consultable: a table of
contents, a **Requirements** subsection at the head of the build instructions,
and a table of **related documents** linking `CHANGELOG`, `PRIVACY`, `TERMS`,
`SECURITY` and `THIRD-PARTY-NOTICES`, until now reachable only by browsing the
repository root.

### Changed — the documentation is in English

The interface has spoken two languages since 1.0.0. The documents spoke one, and
it was not the language a repository on GitHub is read in. Whoever lands on the
README from a search decides in half a minute whether the program does what they
need, and that decision does not get made in a language one does not have.

`README.md`, `PRIVACY.md`, `TERMS.md`, `SECURITY.md`, the whole of this file
from 0.2.0 onwards, the two issue templates and the release notes in
`release.yml` are now in English, as is the header that
`strumenti/licenze.js` writes at the top of `THIRD-PARTY-NOTICES.md` — a file
regenerated for the occasion, 429 crates and 249 distinct license texts.

It is a replacement and not a second copy. Two parallel documents are two
documents that diverge, and the one that diverges is always the one nobody
rereads. The site is the exception and keeps both languages, because there the
choice belongs to the visitor and the texts are short enough to stay aligned.

Nothing of substance moved in the passage: the citations of YouTube's policies
and of article 20 of the GDPR, the retention windows in `PRIVACY.md`, the
sections of `TERMS.md` are the same statements in another language. What did
change is the Studio screenshot, which showed an Italian interface in the middle
of an English document, and now shows the inspector open on a selected part.

What stays in Italian, and deliberately, is the code: its comments, the file
names, the identifiers, the names of the CI jobs, the eight groups of the part
registry that the Studio prints in its tree. That vocabulary is the domain
language of this project — it is what `riproduzione.rs` and `niente-di-vietato`
are called — and translating half of it would leave a codebase speaking two
languages badly instead of one well.

### Removed — the study on streaming leaves the repository

`STUDIO-STREAMING.md` was a design study: an analysis of a list of free
streaming apps, a triage of how they actually get their audio, and a four-phase
road for bringing that experience into Rymembra without breaking the terms. It
described no existing code — it proposed one — and a document that proposes is
read as a promise by whoever finds it in the repository root.

Its first phase is done and is written above; the rest was a plan, and a plan
that is not a commitment does not belong next to `LICENSE` and `PRIVACY.md`.
What still needs saying is said where it is checked: the limit is in the README's
known limits, and the reason `riproduzione.rs` reads `tracks.path` and not a
column of its own is in the comment on the function that reads it.

## [2.1.0] — 2026-09-03

**Minor and not patch, because of the database.** This version brings two
migrations, `015_riconcilia` and `016_metadati`, and by the rule at the top of
this file every migration forces a minor. It isn't an accounting detail:
migrations only go forward, so coming back from here to 2.0.1 is not
uninstalling and reinstalling — it is restoring a copy of the database made
before updating. The number is the only place where that difference is visible
without having read this file.

`SKIN_FORMAT_VERSION` stays 1, as in 2.0.1: a skin written by an updated copy
still opens on one that stayed put.

### Fixed — a network that goes away no longer claims to be a broken file

The previous round closed the three routes by which network failure came in
declaring itself something else. Five stayed open, and three of them reopened
exactly the defect that had just been closed.

**Seeking said «damaged file».** Dragging the cursor while the share was dying
came out as `playback.decodeFailed`, which the catalog declares never
retryable: no «Retry», no noted point to come back to, and the advice to replace
a healthy file. On FLAC it is the most exposed route — `SeekMode::Accurate` goes
to the point and then re-decodes as far as the exact frame, passing through the
seek table too — and it was also the route «Retry» itself takes. Seeking now
goes through the same recognition as reading.

**And opening said «unsupported format».** Worse: symphonia, when container
recognition fails, says «no suitable reader» and **throws away** the system
error that prevented it. From outside, a dead share and a file that isn't music
arrived identical. Now the system's number is kept aside while the stream passes,
and at the end it is looked at: if underneath there was the network, the network
is what gets said.

**Container recognition sat outside the deadline.** The five seconds covered
`File::open` and nothing else, that is, the fast part; all of the header reading
— on FLAC including the embedded cover art, often hundreds of kilobytes —
happened afterwards, on the decoding thread, where there is nowhere to slip a
deadline in. The engine now receives a track **already open**: opening it has
moved to this side of the boundary, inside the deadline.

**The next track was opened on the thread that plays.** The event observer runs
on the decoding thread, and on every track change it asked for the next one to
be prepared: up to five seconds of stall against a ring that at 48 kHz stereo is
worth a little over three seconds, that is, an audible gap at every track change
on a network that answers badly. Now it's a tap on a channel, and the work is
done by a thread of its own. For the same reason `avvia_corrente` no longer
holds the player's lock while it opens: it decides, lets go, opens, takes it back
and checks that the queue hasn't changed in the meantime.

**A half-finished scan deleted tracks.** `walkdir` silently skips branches that
don't answer, and the re-probe that protects dead roots fired **only if the walk
had come back completely empty**. On a large library the share has time to answer
for the first thousand files and to die on the other hundred thousand: those
hundred thousand became «gone», that is, to be deleted, ratings and history
included — and a scan asked for by hand has no anti-massacre guard, deliberately.
Now a walk declares whether it lost branches, and a partial one counts as an
empty one: it re-probes, and if the root no longer answers nothing is removed. In
the same round, a root that dies once reading has started is **abandoned** at the
first failure instead of being questioned file by file: a single long wait
instead of one for each of the remaining files.

**And the tests.** None of them decoded a real FLAC: now there is a
hundred-and-fifty-four-byte sample in `rymembra-play/tests/campioni`, and three
tests that go over it — decoding with resampling, seeking, and a share that dies
halfway through the header. Plus: the root probe, the real one with the deadline,
which the in-memory doubles had always overridden; and a check that every `.sql`
on disk really is in the list of migrations — the direction that was missing, and
the one `016_metadati` had slipped through.

### Fixed — an unplugged network cable no longer takes away either the window or the library

Rymembra opens music files with `std::fs`. On an SMB share that stops answering —
server off, VPN dropped, mapped drive letter with nothing behind it any more —
those calls don't fail: they **wait**, for the forty seconds of Windows'
timeout. For all forty the window was declared «not responding». This round
closes the hole from every side it came in by.

**The library no longer empties itself because of a switched-off NAS.** A scan
that could no longer find the NAS folder concluded that the tracks inside it did
not exist, and deleted them. Now a root that doesn't answer is **skipped**
instead of being considered empty, and a non-automatic scan says so on screen:
which roots didn't answer and how many removals it held back. Scans nobody is
watching — the one that starts by itself after downloads — are moreover
*cautious*: in doubt they delete nothing and leave it written in the log. A
library lost to an unplugged cable costs hours of rebuilding; an extra line in
the log costs nothing.

**The window no longer freezes when opening a track.** Opening the file came out
from under the two locks — library and player — and ran on the main thread:
pressing play on a track from a switched-off NAS froze everything for forty
seconds. Now the database row is read under lock, the file is opened **outside**,
with a five-second deadline, and the commands that can end up on a network path
run on a worker thread: playback, lyrics, tags, cover art, skins, Studio, sync.
Once the deadline passes the network warning appears, and the window has been
responding the whole time.

**A share that dies halfway through a track no longer says the file is broken.**
Windows error 64 (`ERROR_NETNAME_DELETED`) arrived all the way disguised as «this
file is damaged: replace it and rescan» — the worst possible advice, because it
sends a healthy file to the bin. And immediately afterwards the engine moved on
to the next track, which is on the same dead share: another forty seconds,
another warning, and so on **all the way down the queue**. Now network failure is
recognized for what it is, playback **stops** where it was instead of scrolling
on, and the warning carries a «Retry» that picks up from the point where the
music was interrupted — not from the start of the track. A file that really is
broken still costs a crackle and still skips to the next track: the distinction
is made by the error's code, not by there being an error.

**What stays outside, declared:** the forty seconds of silence before the error
arrives, when the share dies **while a track that has already started is being
read**. That reading is inside the decoder, there is no point at which to slip in
a deadline, and interrupting a thread parked in a `ReadFile` is something no
operating system permits. It is written in the code comment too, where somebody
will look for it. Opening, on the other hand, is now covered: see the following
round below.

**The message was missing.** Of the catalog's 107 codes, `fs.networkUnavailable`
was the only one without a translated sentence: whoever met it read Windows'
system text instead of the sentence that says what to do.
`strumenti/lingue.js` now compares the Rust catalog with `it.json` and fails
`verify` if a code is left without a sentence — before, it compared only the
languages with each other, and a key missing from *all* of them was invisible.

### Added — the window leaves a record even when it is the one falling over

The log collected everything that happens in the core and nothing of what
happens in the interface. An uncaught JavaScript error tore down the React tree
and left a **white** window: no message, no button, and in release not even a
console to open.

Now there is a boundary around the application, which in place of the white
window draws what happened and a button to reload, and two global listeners for
the failures the boundary cannot see — those in event handlers and rejected
promises. All three write into the log through the same command.

The boundary sits around the application alone: the chrome and the window's
three buttons stay outside, because a window that loses its close button on
entering a failure screen would be a worse failure than the one it is reporting.
And what ends up in the log is **a single line**, cut on characters: a stack
trace from the front carries the modules' URLs with it, which in development are
paths on the disk of whoever is working, and `PRIVACY.md` promises that paths
don't end up in the log.

### Fixed — cover art that fails to save gets counted again

The scan screen has always had a line for the cover art it did not manage to
save, and for some time that line never appeared: the error was thrown away just
below, and the count reached zero by construction. The route has been put back
together in full, from reading the tag to the number on screen.

In the same round, the `016_metadati` migration — the columns the metadata health
card rests on — was on disk but not in the list of those to be applied: it
existed as a file and had never been run by any library. Now it is there.

### Fixed — thirty-eight faults, found by reading instead of waiting

One pass over the whole tree, crate by crate, with a single rule: no style, only
things that behave differently from how they are written. What follows is
grouped by what it costs the listener, not by file.

**Data loss.** The Drive backup only re-merged files signed by another device:
after the first merge the union carried its *own* signature, and the next time it
was overwritten instead of merged — the other devices' counts vanished on the
second save. Now it always merges, which is an idempotent operation and had never
needed that guard. In the same file, an unreadable remote backup was set aside as
`.corrotto-…` and then overwritten by the next save, which still pointed at its
identifier: the safety copy lasted less than a minute. Now a remote set aside
gives rise to a new file, and the copy stays.

`riconcilia` — the step that puts tracks arriving from the download queue back
into playlists — had no way of knowing which rows it had already relocated: no
filter on state, no presence check. A track removed by hand from a playlist came
back into it at the next reconciliation, forever, and with compacted positions it
came back *twice*. The `015_riconcilia` migration adds `desiderati.placed_at`
(rows already closed are marked on update, so no existing library finds its
tracks all put back at once), and now every row relocates at most once. In the
same round, playlists' `updated_at` is touched only if something really did come
back — before, an empty reconciliation was enough to make the wrong side of the
sync win.

Pruning empty folders after a reorganization walked up from a common root which,
for two tracks on different records, is the **empty** path: `starts_with("")` is
true for everything, and the walk up reached the root of the disk. An empty root
now prunes nothing. And the name of the downloaded file went through
`with_extension`, which treats as an extension everything after the last dot:
«02 - Mr. Brightside» became «02 - Mr.mp3», and the anti-collision branch
generated the same path ninety-eight times.

**The window that freezes.** Fifteen long commands — scanning, reorganizing,
imports, lyrics, sync — were declared without `(async)`, that is, they ran on the
window's main thread. The rule has been written in `nuvola.rs` all along and was
not applied: for the twenty seconds of the first scan the progress events went out
and nobody drew them, and `annulla_scansione` wasn't even received until the scan
had finished on its own.

**Playback saying one thing and doing another.** Removing the current track from
the queue immediately showed the next one's title while the speakers carried on
with the removed one — and when it ended the queue advanced again, skipping the
track just announced. With the queue finished, the engine left the last
`track_id` written: «resume» asked an empty engine to start again, that is, did
nothing, while the button became «pause». The scrubber bounced back to its
starting point on every drag, because commands to the engine are queued and the
state started with the position from *before* the seek. Relative seeks from
headphones went back to the start of the track, because the position the
operating system uses as «from where» was only written by a state change. And the
sleep timer, in the quarter of a second between expiry and its collection, showed
the zero that means «at the end of this track».

**Catalogs and metadata.** On Archive.org, `H:MM:SS` durations weren't read — the
veto on duration didn't apply precisely to the full concerts where it is needed
—, two tracks with the same name from the same item collapsed into one, and the
album was computed and then thrown away: everything coming from the archive ended
up in «Singles». A 503 on one page threw away the candidates already collected
instead of carrying on. Domain recognition was done by suffix, so
`evilarchive.org` passed as `archive.org`. On Audius, the cover art of tracks
resolved from a link was always absent. In enrichment, two sources could «agree»
when one of them was `None`, and the MusicBrainz identifier of the *recording*
also acted as a veto on the release ones: editions never merged.

**The rest.** Legacy playlists were imported without deleting first, creating
hybrid playlists; a POSIX `file://` lost its leading slash and became relative;
the reorganization journal, on a row truncated mid-value, returned an empty string
instead of saying it couldn't be read; thumbnails already present declared
fictitious square dimensions; `create_smart` wrote two statements without a
transaction; a cover art fingerprint got as far as composing a path without being
validated, while the check already existed two files away; and the only thing the
imports screen knew how to say about a queue failure was «it didn't start»,
because it read the payload with field names that record doesn't have.

- **The signing key is checked before building** (`strumenti/firma.js`, a new
  step in `release.yml`). `tauri build` touches it last: at 2.0.1 the secret had
  arrived broken and the run died after thirteen minutes, with a message that
  talked about passwords while the fault was in the key. Now what can be checked
  without building — that it's whole base64 and not wrapped, that inside there's
  a *private* key and not the public one, that the password doesn't carry a
  trailing newline — is checked in a second. It never prints anything that comes
  from the secrets.

### Added — the README shows the program instead of describing it

A music player with zero images in the document that introduces it: whoever
arrived from a search engine had to trust two hundred lines of prose to know
whether it was worth downloading an unsigned `.exe`. Now `immagini/` holds seven
shots taken from a real library — fourteen hundred tracks — and each one carries
next to it the thing the image alone doesn't say: why the home isn't an
alphabetical list, why the spectrum is read after the equalizer and before the
volume, what a skin that isn't a dark theme changes.

Along with them, the section that was missing entirely: **«Installation»**. The
document explained how to build and not where to download, and it said nowhere
that SmartScreen blocks the installer — which is the first screen a person sees,
and without a line that anticipates it, it looks like an antivirus that found
something. The test count, stuck at «about 1,260», has become true again.

## [2.0.1] — 2026-08-27

**The number jumps from 0.2.0, and not because anything incompatible has
changed.** `SKIN_FORMAT_VERSION` and `SKIN_TRANSFER_PROTOCOL` are 0.2.0's, the
database has no new migrations, and a copy that stayed put still understands an
updated one. It is a numbering choice — the old tree's 1.0.0 sits further down in
this same file, and two trees competing for the same line of versions is not
something you explain twice. The rules above apply from here onwards.

It is also the **first release that goes through the updater**: anyone with 0.2.0
installed sees it appear by itself within half an hour, and from that moment the
chain — tag, CI, signature, `latest.json` — is the one that will carry all the
next ones.

### Added — a place to support the work

A **Support** button at the bottom of the navigation bar, above Settings and
below the thin line that separates «where I am» from the things that aren't
pages. It leads to `github.com/sponsors/…` in the system browser.

It opens nothing inside the window, and accordingly it never has the active state
or `aria-current`: announcing it as «current page» to a screen reader would be
saying something false. In the bottom bar — the narrow one, five entries on one
row — the button isn't there: space there is for people going somewhere.

The address isn't written by hand. `Documento::Donazioni` derives it from
`CARGO_PKG_REPOSITORY` (`github.com/OWNER/REPO` → `github.com/sponsors/OWNER`),
that is, from the same line the other public links come from, and if one day that
line no longer had the expected shape the fallback is the repository — not an
invented page, not a 404. Donations sit in the closed list of documents despite
not being a document: what the list really holds isn't the legal texts, it's **the
addresses the window has permission to open**, and a second identical lock next
to the first would have been the same thing fitted twice.

The same thing on the site, said at length: «Free, and staying free», with the
reason — the Live Music Archive has a non-commercial clause, and charging for the
program would violate it. Donations support the work, never the music. In all four
of the site's languages, plus the entry in the footer.

### Fixed — the document buttons opened nothing

The window's crate did not inherit `repository` from the workspace. Cargo doesn't
complain: it defines `CARGO_PKG_REPOSITORY` all the same, **empty**. The result is
that every address built from that line was a path without a root — license,
license notices, privacy, terms and reporting asked the browser to open `/issues`
and the like, and none of those buttons led anywhere.

One manifest line for the fix, and three tests so it doesn't come back: every name
in the list must produce an address beginning with `https://`, a name outside the
list must produce none, and donations must land on the profile with an owner
inside. It's the kind of fault the compiler doesn't see and nobody reports,
because whoever clicks thinks they got it wrong themselves.

## [0.2.0] — 2026-08-27

**The first version that can be given to somebody.**

Three rewrites in a row, on the same working branch. The first
(`rymembra/skin-system-e-core`, from 26 July 2026) redid the core and the skin
system; the second (`rymembra/rust-core`) took everything into Rust behind a Tauri
window; the third took out everything that made Rymembra undistributable —
`yt-dlp` packaged into the installer and the scraping of Spotify's private
endpoints — and put the free catalogs in their place.

Two things stay outside, and they're declared rather than hidden.

**The installer isn't signed.** Windows SmartScreen will show «Windows protected
your PC», and to proceed you need *More info* → *Run anyway*. It isn't a
formality to be waved away: an unsigned installer is an installer whose
provenance cannot be verified, and the only thing that can be offered in exchange
is that the source is here and builds itself. An OV certificate requires identity
validation and an annual cost.

**The mobile side does not exist.** It was in the old tree; here it hasn't been
rewritten, and `bundle.targets` produces only NSIS — that is, Windows.

What is **there** and does hold: 1264 tests that run without a network, a gapless
audio engine with ReplayGain and an equalizer, a library on SQLite that
recognizes moved files, reorganization with preview and undo, enrichment from
MusicBrainz that writes nothing in the face of insufficient evidence, skins with
their editor, backup and sync, scrobbling, lyrics from LRCLIB, updates with
signature verification, and two free catalogs to take music from that can be
taken.

### Added — a remote file that can be read and seeked, and the Jamendo client

Jamendo is **listen only**: their terms expressly forbid caching and offline
access, so `Fonte::puo_consegnare()` is `false` and no downloadable track ever
comes out of there — not «usually», but always, because it is decided by
`Disponibilita::decidi` a step below and the module has no way to step over it.

Listening without keeping means playing something that isn't a file, and Rymembra
didn't know how. Now there is `rymembra_net::FlussoHttp`.

**The audio engine has not been touched.** `rymembra_play::Sorgente` takes a
`Box<dyn Flusso>` — `Read + Seek + Send + Sync` — and not a path; the comment
that says so talked about Android, «there is no path to open there but a grant
from the system», and it holds identically for a listen-only catalog. The seam
was already there, waiting for somebody.

**Seekable, not forward-only.** A decoder does not read from beginning to end: it
looks for the tags at the head, then at the tail — ID3v1 and APE come *after* the
audio — then goes back to the first frame, and when somebody moves the cursor it
jumps into the middle. With a forward-only stream each of those gestures would be
the whole file downloaded to read four kilobytes of it, three times before
hearing a note. Hence a sliding 256 KB window, and `Rete::intervallo`, which asks
for those bytes with `Range` instead of asking for everything.

**No disk, and that isn't an implementation detail.** No temporary file, and there
won't be one: the window's ceiling is the constraint of Jamendo's terms, not an
optimization. A buffer holding everything that had passed would be a copy of the
track in memory, and a copy in memory is a copy. Seeking asks nothing of the
network — the window fills at the first read that needs it — and that's what
makes free the «go to the end and come back» that every tag reader does on
opening.

Seven tests, all without a network: the window's logic is all the module
contains, and testing it against a real service would mean not testing it.

Two things about the Jamendo client are worth saying. It takes `audio` and
**never** `audiodownload`, which is populated for some tracks: reading it would
be discovering whether the server would let us take them, which is a different
question from «are we allowed to». And Jamendo answers `200` even when it refuses
— the verdict is in `headers.status` — so reading only the HTTP code would mean
telling somebody who pasted the key wrong that the catalog doesn't have that
track.

**The `jamendo` feature is born switched off**, and that's the part that matters
most. Their API is free for non-commercial use only and the terms define
commercial use as «any monetary compensation»; Rymembra supports itself with
donations. Whether they count is for Jamendo to say — the question is at
`licensing@jamendo.com`, see `TERMS.md` § 2 — and until they have answered, an
installer that uses that API on unknown conditions is precisely the kind of thing
this program was rewritten to avoid. The code is there and is tested
(`cargo test -p rymembra-catalogo --features jamendo`); on the day of the answer it
turns on with one line.

### Added — Audius, the second catalog

Rymembra had only one. `Cataloghi::cerca` collected the failures in a vector and
failed «only if nobody answered»; the «Why isn't it working?» panel distinguished
«nobody is answering» from «whoever answers works»; the window already mapped the
names of three sources. All written in the plural, for a single catalog.

Now there are two. Audius comes in **without touching the audio engine**, and the
reason is in the domain: `Fonte::puo_consegnare()` says `true` for Audius because
there it is the artist who decides, track by track, whether their piece can be
downloaded or only listened to. When it says yes, the track takes the same road
as an Internet Archive item — `preleva` writes a file, the scan brings it into
the library, and from there it is a track like the others.

**Permissions multiply, they don't add up.** `Disponibilita::decidi` puts
together what the source allows and what the license allows; above the two there
is a third veto the license knows nothing about, and that is **gated** tracks.
Audius allows streaming or downloading to be closed off behind a follow or the
holding of a token: a track with a gate on streaming doesn't even enter the list
— it couldn't be heard, and a playlist of tracks that don't start is worse than a
shorter playlist — and one with a gate on downloading drops to listen-only
whatever its license says. A catalog's permission is not the sum of its yeses: it
is the intersection of its noes.

Audius's license is a **text field** written by the artist, not a code: what
arrives is «Attribution ShareAlike CC BY-SA», and the `by-sa` has to be extracted
from it. A test goes through every entry in their menu, because if one stopped
being recognized, the tracks carrying it would silently become undownloadable.
What isn't recognized counts as `Licenza::Sconosciuta`, which does not permit
copying — the right direction in which to be wrong.

**The node is chosen once.** Audius has no server but a network of discovery
nodes, and `api.audius.co` says which ones are healthy. One is taken and kept for
the session; if it goes quiet it is forgotten and another is taken, once only.
The second silence isn't the catalog's — it's the listener's network — and
insisting on twenty nodes would mean twenty timeouts before being able to say so.

From there came the least obvious thing in the whole module. What ends up in
`desiderati.fonte_url` **is not an address**: it's a path. An address with today's
node inside it, read back in a month by the queue that fetches, would point at a
machine that is no longer there. The node is put back by `prepara`, at the moment
of going to get the bytes, and it will be one that answers now.

Along the same path travels the original file's extension, and that isn't an
affectation either: `Candidato::estensione` doesn't survive the round through the
table — the queue rebuilds the candidate with `..Default::default()` — and
Audius's download point ends in `/download`, with no extension. Without the
hint, an original wav would have ended up on disk called `.mp3`. The hint isn't
sent anywhere: it was for us.

Jamendo stays outside, being listen-only and therefore wanting streaming — that
is, a player that can play something that isn't a file on disk. That's the next
piece.

### Added — a log, so that «it won't open» becomes a diagnosis

In release, Rymembra had **no** way of reporting what had gone wrong. `main.rs`
declares `windows_subsystem = "windows"`, which removes the console; the
thirty-five `eprintln!`s scattered through the application — the thread that
doesn't start, the audio device that disappears, the catalog that refuses — thus
ended up nowhere as soon as you were outside `cargo run`. As long as the window
opens it isn't serious, because almost every failure has a face. The case that
matters is the other one: faced with «it won't open» there were two pieces of
information, «it won't open» and «Windows 11», and neither of the two can be
used.

Now there is `diario/` in the data folder: three text files that rotate at two
megabytes, and the oldest one goes. The `[module] what happened` lines don't
change shape — they're the reason the file can be read diagonally — and `nota!`
has taken `eprintln!`'s place one line at a time.

Two things were added because without them the log would have covered only the
failures that were already visible.

**The panic hook.** The release profile declares `panic = "abort"`: no stack
unwinding, no `catch_unwind`, no `Drop`. The hook is literally the last code of
ours that runs, and it writes thread, position and message. Our own panics stay
forbidden with `deny` across the whole tree — the ones that will arrive here come
from the 429 crates below, which don't respect that rule.

**Every error that crosses the IPC.** `errore.rs` had said for months: «on the
day errors also go into the log, the place to add it is here». The code and the
cause go in there, not the message: `db.openFailed` is the same word in every
language, whereas the message is translated and written for the listener.

The log **is never sent by anyone**, and there is no command that could: a
program that can post its own logs by itself has telemetry, and `PRIVACY.md`
promises there is none here. From the window you can only open the folder, with a
button in *Settings → Updates* — next to «Installed version», which is where
someone about to report something ends up.

And since a file that gets sent to someone must be looked at before promising
anything about it, two converted lines were rewritten: one printed the full path
of the just-downloaded file — which carries the Windows account name inside it
and, given how `riordino` builds the folders, the artist and the album — and now
prints the extension alone, which is what's needed to understand why a tag isn't
being written; the other named the track, and now gives its row number.
`PRIVACY.md` § 8 lists what ends up in there and what doesn't, and now those two
lists are true.

To write the instant in front of every line, milliseconds had to be converted
into a date, something the domain didn't have: `giorni_dall_epoca` existed
without its inverse. `data_dall_epoca` and `istante_iso` sit next to it, and a
test walks a century day by day to verify that the two cancel each other out.

### Fixed — lyrics stayed still on tracks whose timings existed

Certain songs showed the words with the «untimed» label and didn't scroll, while
others from the same record scrolled perfectly. It wasn't a question of language,
format or duration: it was which entry in the catalog answered first.

LRCLIB keeps **several entries for the same track** — one for each edition
somebody has uploaded — and `/api/get`, the exact question, returns only one: the
one whose signature (title, artist, album, duration to the second) matches the
file's. It isn't necessarily the one with the timings. For Caparezza's «The
Auditels Family» the exact signature finds the entry uploaded in 2020, which
carries only the flat text; the other six entries for the same track, same
duration to a tenth of a second, do have the LRC. Rymembra stopped at the first and
never asked for the others.

Now an exact answer **without timings** no longer closes the search: it is kept
aside and the generous question is asked all the same, and if among the entries
that come back there is one with timings that passes the duration and title
vetoes, it wins. With timings, or instrumental, the first answer remains the last
word and the second request isn't spent.

From there came the other three halves of the same defect. A **flat** lyric no
longer counts as «track already done»: neither for the sweep's queue — which thus
stops skipping forever the people who have the words inside their own mp3s' tags,
something the code declared it didn't want to do — nor for the panel, which goes
and asks when what it holds doesn't scroll. An `.lrc` without timings next to the
file no longer covers, and above all no longer overwrites, timings already in the
table. And a migration re-queues the catalog's old answers that had stopped at
the flat one: the lyric you have stays there to be read in the meantime, but the
question is open again.

### Added — a front door, instead of an alphabetical list

Rymembra opened onto the album grid. The library's four destinations — albums,
artists, tracks, favorites — are all four an ordered list, and none of them
answered the question you actually ask yourself when opening a player: *what was
I listening to*. To pick up last night's record you had to remember what it was
called and go and look for it.

The Home has four shelves of twelve tracks: **pick up where you left off**, with
the position inside the track; **recently played**; **recently added**; and
**neglected corners**, that is, records in the library for more than six months
and never touched. The last is the shelf only a local library can have: no
streaming service knows what you own and don't listen to, because as far as it is
concerned you own nothing.

«Pick up where you left off» required a fact that was stored nowhere:
`QueueSnapshot` knew which track you were on, not what point in the track. The
position now lives in a key of its own in `settings` and not inside the queue —
`rymembra_domain::queue` describes which tracks and in what order, and doesn't know
what a millisecond is.

**No new widget and no change to the skin registry**: the page goes through the
`contenuto` slot that already exists, so every skin already written displays it
without being retouched. One migration (`012_home`) for the partial index on
`last_played_at` alone, without which «recently played» was a scan of the whole
table.

Discarded: infinite scrolling. A shelf is looked at, not scrolled — twelve tracks
taken once at opening, and `usePagine` stays for the views that are real lists.

### Added — the keyboard's media keys, and the Windows card

The keyboard's play/pause key did nothing if the window wasn't in the foreground,
and the panel Windows 11 shows in the volume flyout was empty: Rymembra was playing
and the operating system didn't know what.

Now Rymembra registers itself as an SMTC session. The panel shows cover art, title
and artist, its buttons work, and — this is the point — **it is Windows that
routes the media keys**, which therefore arrive even from another full-screen
application.

Discarded: `tauri-plugin-global-shortcut`. Registering the media keys as global
shortcuts would **steal them from every other program**, and anyone opening a
video while Rymembra is open would find the pause key pausing the wrong thing.
Registering a media session is the opposite — it's the system that decides whose
turn it is, as for every other player.

The dependency is `souvlaki`. In the whole tree there isn't a line of `unsafe`
and `Cargo.toml` forbids it with `forbid`, which no `#[allow]` overrides: the
window's `hwnd` is passed to souvlaki without dereferencing it, and the
dereferencing happens over there.

### Added — normalization has three levels, not a switch

The ReplayGain normalization target was already inside the core, but the window
could only switch it on and off: the value stayed at −18 dBFS whatever you
wanted. Someone listening on headphones in the evening and someone listening in
the car don't have the same problem.

Now there are three levels — **low** (−23), **normal** (−18), **high** (−14) —
plus off. A value with a name and not the boolean it was before: an off that
doesn't say what level it would come back to is an off that whoever switches it
on again has to discover by trial.

Found by trying it: the floating-point output — which is the format WASAPI opens
with almost always — **did not clip out-of-range samples**. With normalization
stuck at −18 it wasn't noticeable; at −14 on an already loud track the multiplier
exceeds one, and it would have become the rule instead of the exception. It clips
now, with a test that keeps it clipped.

### Added — a sleep timer, and «at the end of this track»

In the backend and not in the window: a `setTimeout` dies on every UI reload, and
a timer that survives only as long as nobody touches anything is not a timer. It
lives in an atomic integer next to the player, read four times a second by the
clock thread that was already there — outside the lock, because taking it four
times a second to discover almost always that there's nothing to do would mean
contending for the lock with the pause button.

On expiry it **pauses and does not stop**, so the position stays and the next
morning you pick up from there.

«At the end of this track» doesn't go through the clock: it tells the engine not
to prepare the next one, and the music ends where it would have ended anyway
instead of being cut in half.

The timer **does not travel in the exportable profile**, unlike the other
preferences: it's a decision about tonight, and finding it on tomorrow on another
computer would be music switching itself off with nobody remembering having asked
for it.

### Added — the queue that doesn't end, chosen from your library

When the last track ends, Rymembra chooses another one instead of stopping. The
cascade is: the rest of the record, then another album by the same artist, then
something in the same genre not listened to for a month, then an unplayed
favorite, then any track at all.

**The choice asks nothing of anybody**: it comes out of the local library by
reusing the smart-playlist engine, so it also inherits its defense against
injection — columns and operators come out of `match` on closed enums, values
travel as parameters.

The hook isn't the end of the track but the moment the engine prepares the next
one and the queue hasn't got one. Queuing **there** means autoplay inherits
gapless for free — and now the crossfade — and never produces an instant of
silence.

Off by default: an update that switched it on by itself would start music
nobody asked for, perhaps in the middle of the night, in a house where the last
album had ended on purpose. With «repeat all» or «repeat this» it never comes
into play, because the queue already has a next one — and this is said under the
switch instead of being left to be discovered.

### Added — crossfade, up to twelve seconds

A track fades into the next one instead of ending and starting again. From zero
to twelve seconds, and zero is the exact sample-accurate gapless of before — with
a test that says precisely this, namely that at zero duration the block that
comes out stays identical sample by sample.

The curve is **constant-power** (cosine/sine), not two straight lines. On
uncorrelated material — which is the case of two different tracks — the powers
add, so `cos² + sin² = 1` holds the perceived volume still; two linear ramps
would give half the energy at the middle of the fade, that is, an audible hole
precisely at the point the fade exists to prevent one.

The work was possible because the engine already **kept two decoders open at
once** — that's what makes gapless gapless. The mixing lives in the decoder
thread and not in the audio callback: the ring between the two threads is a flat
stream of `f32` with no track boundaries, and doing it over there would have
meant a second ring and a second decoder inside the realtime path, where you can
neither allocate nor take a lock.

Two consequences, both intended:

- **ReplayGain has moved.** It was a single global scalar the callback applied to
  everything coming out of the ring; two overlapping tracks need two different
  gains, so now the correction is applied to each track's samples at the moment
  they are decoded. The price: changing the normalization level takes effect
  after the ring's reserve, a few seconds, instead of instantly. What's left to
  the callback is the volume alone, with the ramp it already had.
- The incoming track is announced **halfway** through the overlap, not at the
  start. Before that it is a background under the old one, and announcing it then
  would mean a window changing title while you can still hear the other — and a
  scrobble attributed to the wrong track.

The first version of the mixing had two defects, both in the decoder thread and
both fixed here.

The first sounded like a rasping. The two decoders deliver blocks of different
lengths — an MP3 packet is 1152 frames, a FLAC one can be 4096, and a track that
needs resampling whatever the resampler decides — and the overlap mixed one
against the other, throwing away what was left over of the incoming track. As
much as three quarters of its samples in the bin on every block: not a fade, but
the new track pushed forward in jerks. Now the decoded samples sit in a queue and
the mixing takes exactly as many as it needs, keeping the rest for the next
block.

The second skipped a track. Halfway through the overlap the engine announces the
incoming track — see above — and whoever sits above answers that announcement by
preparing the track **after that one**: as long as «prepared» and «incoming» were
the same slot, that preparation snatched the track away halfway through the
curve. The second half of the fade brought in the wrong track and at the end of
the crossing the engine latched onto that one, so the listener found themselves a
track further down the queue. Now the incoming track has a slot of its own for
the whole overlap, and «the next one» goes back to being what it says it is. It
also follows that a fade survives the knob: the duration freezes when it begins,
because changing the denominator halfway through the curve would shift the gain
abruptly.

A third case wasn't a fault but a limit, and it is covered now. The overlap
begins when what remains of the track is as long as the fade, and «how much
remains» is known from the duration **declared** by the database — which for a
variable-bitrate MP3 with no Xing header is an estimate, and the estimate can be
long. When it is, the outgoing track's decoder finishes halfway through the curve
and the incoming one is left alone at half amplitude: it jumped abruptly to full
amplitude, that is, a click on the track you then listen to in full. Now its rise
resumes from the exact point at which the curve was interrupted — the gain is
given by the same function to whoever mixes and to whoever resumes, because two
formulas written in two places would be two steps — and completes in forty
milliseconds, the same as the volume ramp. Not the rest of the curve: that was
calibrated on a duration that has just been discovered false, and continuing it
would mean a track that starts at half voice and takes seconds to come up on its
own, which is more audible than the click it was meant to remove.

Three new tests keep them closed, and they are the first that run the decoding
thread in full: WAVs built in memory, real decoders, no audio device. The first
checks that the incoming track is heard **on its own** — if the one after came in
instead there wouldn't be a single sample at its level; the second that two
one-second tracks overlapped by four tenths last one point six seconds, not one
point two; the third has a file declare a thousand milliseconds and contain eight
hundred, and watches the incoming track resume from where it was instead of
jumping.

Off by default, and said on the card: while it is on, the sample-exact crossing
is gone, including the tracks of a record written to run together.

### Changed — the Studio shows the application, not an imitation of it

The Skin Studio's preview had a single list, of nine scenes, and it mixed two
things that in the application are independent: **which page** you are looking at
and **what is on top of it**. The «modal» scene *was* the queue open plus two
selected tracks; the «alerts» scene was a menu, a notification and a tooltip put
in a row inside the content, that is, in a place where they never appear in the
app. Whoever was repainting the selection bar could only see it over the library;
whoever was repainting the notification could never see it over Settings, which
is the only place the scan notification actually appears.

Now there are two axes, as in the app. A **page** is chosen from nine — the
library grid, an album, Settings, Imports, the account, «Now playing» full
screen, the three big panels, the empty state, the loading state — and on top of
it six **overlays** are switched on at will: third column, queue, selection bar,
context menu, notification, dialog. Every combination the application can produce
can be looked at.

**And none it cannot produce.** A switch that would have no effect here — the
queue in full screen, the third column with no track playing — switches itself
off and says why in the tooltip, instead of switching on and making nothing
happen. The reasons are written against the `visibile` predicates of
`Impaginazione.tsx`, that is, against the code that actually decides, not against
an idea of how it ought to behave.

The overlays are drawn **next to** the shell and not inside the content's hole,
which is where they used to be: they are `position: fixed` and refer to the
window, and in the preview frame they refer to the frame because `.anteprima`
already carries `contain: layout paint`. Their scrims, which in the app take the
click to close, don't take the pointer here: had they stayed targets, the probe
would have read `.velo` everywhere, and the surface underneath — the one being
repainted — would have become unreachable.

**Three new pages, and they are the three that were missing.** «Now playing» full
screen wasn't there at all: `np-screen`, `np-scrim` and the full cover art live
only there, and the «take me where it's visible» table sent you looking for them
in the third column, where they have never been. Imports carries the second form
of `list-row` — dense, without cover art, with a bar inside — and a skin tuned on
the library list would then discover that the row there is half as tall. The
account carries `stat-number` in a row, the switch with its track, a text field
and an empty state inside a card instead of in place of a page.

### Changed — the scenes copy the real markup instead of resembling it

The rule for the preview's fragments was «write the registry's classes, never a
geometry the app doesn't have», and it wasn't enough: the registry's classes were
right and everything else was invented. An album's cover art was
`scheda section-card` where the application writes `scheda list-row` — whoever
repainted `list-row` didn't see the library change, whoever repainted
`section-card` saw it change here and not in the window. A card's title was
`.titolo-scheda` where the app says `.titolo`. In Settings there were a crossfade
slider and a field for the library folder that don't exist in Settings.

Now the rule is tighter: **copy the real markup**, class by class, from the
component that draws that screen. Where the component can be mounted —
`Interruttore`, `Segmentato`, `Copertina`, `Trasporto`, `Scrubber`, `Giudizio`,
`Stelle` — it isn't copied at all, it's used. Twenty `stile.css` rules that drew
the imitation have gone: what remains is drawn by the application's rules, which
are the same ones.

The page header receives `query` and `ordinamento` where the app passes them, and
it's the only place `field-input` and one of the `btn-ghost` live: without it the
frame showed a header without a search, that is, without the text field a skin
must be able to repaint.

### Fixed — «it isn't visible» had two answers and there are three cases

When choosing a part that doesn't appear in the open scene, the Studio answered
either «it's over there, let me take you» or «it's in the chrome, it will appear
when the tree mounts it». Whoever chose `tour-tooltip` — which the registry
declares and **no** screen draws — got the second, that is, a wait that never
ends.

The answers are now three, and the third says the truth: five parts of the
registry are drawn by nobody yet, and each carries its own why.
`strumenti/classi.js` checks that the Studio's list and its own — `ATTESE`, the
one that runs in CI — stay the same thing: they are the same information told to
two recipients, and by diverging the Studio would go back to giving the wrong
answer.

### Fixed — two registry parts almost nobody emitted

`glass-modal` is declared as «the modal window» and one surface alone carried it:
the queue panel. The eleven real dialogs — the account, a smart playlist's rules,
the restore, the reorganization, the confirmation — were `.finestrella` and
nothing else, that is, not repaintable. Now they all carry it, and the part means
what the registry says it means.

`field-input` is «the text field» and sat on one alone: the search field in the
header. The other fifteen — the scrobbling token, a new playlist's name, an
equalizer preset's name — were `.campo` and nothing else. They are the same thing
and now they say so.

Neither of the two is an aesthetic choice: they were two promises of the registry
the application did not keep, and they were discovered by writing a skin — that
is, afterwards.

### Added — `F11`, the window's fifth gesture

Full screen was already there, but it was the application's: «Now playing» with
`F` fills the **window** with the track, and the window stays as it was, inside
its desktop. The other one was missing — the one that gets the rest of the
desktop out of the way — that is, the key every program that opens in a window
has.

It sits in the shortcuts table (`tastiera.ts`) like all the others: it can be
reassigned, it is read in the settings next to the other seven, and if someone
puts an already-taken key on it the conflict is visible instead of just
happening. By default it is `F11`, which isn't a letter and therefore takes
nothing away from anyone.

**Function keys pass through even while typing.** The rule was that a key
bare key doesn't arrive if the focus is in a field — someone searching for «space
oddity» doesn't want to pause halfway through a word — and without an exception
full screen would have been the only window command to switch itself off while
you look for a record. `F1`…`F12` don't end up inside any word, and now they have
the exemption `Ctrl` and `Alt` already had.

The command is ours — `finestra_schermo_intero` — and not the `core:window`
permission: opening that list for one key would also give the page
`set_position`, `set_size` and `set_always_on_top`, and it's the same reason the
window's other four gestures go through commands of ours. What is refused is the
bundle, not full screen.

The middle button of the band, in full screen, **steps out**: its icon there says
«restore down», and maximizing a window that already fills the screen would be a
click that does nothing while the icon promises the opposite. It is also the way
out for anyone who finds themselves in full screen and doesn't remember which key
they pressed.

### Changed — the band at the top is no longer Windows'

The window is born without decorations. The gray strip the operating system drew
above the application — the icon, the name repeated to someone who had just
opened Rymembra, the three squares — belonged to another program: it brought its
colors inside a window that has a skin, it stayed light while everything else was
dark, and it took thirty-two pixels across the whole width.

The short road was to redraw an identical one with the right colors. It would have
cost thirty-two pixels again for three buttons, and it would have put the mark
twice: the navigation already has it at the top.

**The application had the top line of its own.** The mark's center is 32 pixels
from the edge, the head of the third column at 30, the header's eyebrow at 29:
it's the same line, and the three buttons sit there instead of opening one of
their own. Whatever comes under that corner — the column, the page header when
the column is closed, the full-screen header and the Studio's — gives way in
**width**: giving way in height would have meant lowering every screen by sixty
pixels, that is, the old band, transparent.

Each button's target reaches the corner, its drawing doesn't. Closing a window is
done by slamming the pointer into the screen's corner without looking, and it's
the only gesture in the interface you can perform with your eyes shut; what you
see, however, is a thirty-two-tall frame with the application's corners, because
three filled rectangles sixty tall would be Windows' band, repainted.

Dragging doesn't go through a transparent frame over everything else: that would
have eaten every click in the first sixty pixels — the button that closes the
navigation, the column's two, the search when it wraps. There is instead a
listener that looks at where the `mousedown` fell: at the top and not on
something clickable, the window drags. The page title can also be grabbed, and
looking at it, it is exactly the title bar.

Resizing from the edges isn't lost: `tao` does it by itself in `WM_NCHITTEST` for
every undecorated window that is resizable. `Alt`+`Space` still opens the system
menu, and `Alt`+`F4` still closes.

The three commands go through commands of ours — `finestra_trascina`,
`finestra_riduci`, `finestra_ingrandisci`, `finestra_chiudi` — and not through
the `core:window:*` permissions: `capabilities/default.json` is a closed list,
and opening it to `core:window` would also give the page `set_position`,
`set_size`, `set_always_on_top` and `set_fullscreen`, that is, four ways of making
a window disappear from under the fingers of whoever is looking at it, in
exchange for three buttons. For the same reason they don't go through the skins'
shell: a skin that could hide the close button arrives in a file.

### Security — the release chain no longer trusts a label

A pass with a scanner over the branch: of twenty-five findings, twelve were
fixed, ten didn't survive verification, and three concern a generated file that
isn't born in this repository.

The twelve all sit in `.github/`, and all twelve pass next to the same thing:
`TAURI_SIGNING_PRIVATE_KEY`, the key that signs updates and that — it's written
in `release.yml`'s preamble — is neither recoverable nor replaceable.

**The CI's eleven actions are pinned to a hash.** `actions/checkout@v4` doesn't
name a version: it names a **label**, and whoever owns that repository can move it
onto another commit without a line changing here. It isn't a textbook fear — in
March 2025 the labels of `tj-actions/changed-files` were rewritten, and
twenty-three thousand repositories ran new code believing they were running the
old. The bill for that day, inside `release.yml`, would not be a dirty build: it
would be the updater's private key in somebody else's hands, that is, every
installed copy of Rymembra never updating again. The version stays readable in the
comment next to the hash. The price is that the actions no longer update
themselves, and that comment is the only place where it's visible that they're
old.

**The tag no longer enters the script.** It was
`tag="${GITHUB_REF_NAME:-${{ inputs.tag }}}"`, and that `${{ }}` inside a `run:`
is not a variable: it's a text substitution that happens **before** bash sees the
line, so a tag containing `$(…)` stopped being a tag. Now it goes through the
environment, where it stays data whatever is written in it. It wasn't a way in —
launching a workflow by hand already requires write permissions on the repository
— but it was a way that passed next to that key, and for a key that cannot be
replaced, that's all it takes.

Fixing it brought out that **the manual release has never worked**: on
`workflow_dispatch`, `GITHUB_REF_NAME` is there anyway, and it's the branch you
launch from. The fallback value therefore never fell through to the input, and a
release launched from `main` compared the three files' version against the word
«main» and stopped there. Now the tag is decided by `github.ref_type`, and the
same text goes into `tag_name:` and into the release title — which were reading
the ref too, and on a manual release would have published «Rymembra main».

The three remaining findings are `site/support.js`'s `postMessage` calls, which
declare `"*"` as the origin and don't check the writer's. The file begins with
«GENERATED — do not edit» and its source isn't here: a fix by hand would vanish at
the first regeneration, and the right origin to write isn't even fixed. What
passes through there are component names towards the frame containing the page,
and only if a frame is there; if one day it matters, the answer is a
`frame-ancestors` on the site's header, not a patch to the bundle.

The other ten are worth writing down, if only because the scanner will say them
again: the «hardcoded» OAuth token is `ya29.finto` inside a `#[cfg(test)]`; the
two path traversals compose paths with names coming from `readdirSync`, which
doesn't return a separator; the missing SRI is on a `data:` favicon, where there
is no request to verify; the four «format strings» are concatenations passed to
`console.error`. The last two said *prototype pollution*, and they are the entry
below: what they found is real, but it isn't that.

### Fixed — a color named `__proto__` vanished as you typed it

It is not the global prototype pollution the name makes you fear.
`Object.prototype` is never touched: the object the Studio rewrites is always
born from `JSON.parse` or from a `patch.ts` spread, and the prototype that
changes is that of a copy thrown away an instant later. It's a defect of another
species, and it can be seen instead of being theoretical.

`__proto__` is the only name a skin author can type into a text field — the name
of a palette color, of a pattern, a rename — for which `object[name] = value`
**does not write a key**. `Object.prototype` exposes an accessor with that name
and the assignment calls it; `JSON.stringify` then prints nothing. The color
vanished from the document with nothing saying so, and the editor showed a file
that didn't contain what had just been written.

The defect had an asymmetric face, and that's how it was spotted:
`rinominaChiave` goes through `Object.fromEntries`, which really does create an
own property. Renaming a color to `__proto__` worked; changing its value an
instant later deleted it.

The three functions that walk a path — `valoreIn`, `scriviIn`, `togliDa` — now
write with `defineProperty` and read behind a `hasOwnProperty`. The first is
exactly what `JSON.parse` does when it meets `"__proto__"` inside an object, so
the document's two directions coincide again. The second also closes the reading
case: a path that went through `__proto__` returned `Object.prototype`, and the
Studio's controls started drawing that object's properties instead of the
document's.

### Added — lyrics, and the button that was disabled

In `InRiproduzione` the «lyrics» button was drawn and disabled, with the reason
written next to it: «the core doesn't read lyrics yet». Now it does, and the
panel scrolls.

The sources are consulted in this order, and the first that answers wins: an
`.lrc` (or `.a2.lrc`) next to the track, the row already taken for the same
`track_key`, the tag inside the file, LRCLIB, and finally the tap editor. **No
downloaded source ever overwrites a hand-made synchronization** — the condition
lives in the `UPSERT`'s `WHERE`, that is, in the database, not in an `if` the
next call site might forget.

What can be said and what cannot:

- **there is no free source that has the lyrics of every song.** Anyone
  promising that is either scraping pages or holds a publishing license, and
  neither of the two is something this program does. What there is instead is
  that every track ends up in one of four **declared** states — synced, flat,
  instrumental, to be synced — and never in a blank screen. The four numbers are
  visible in Settings › Folders, instead of being a hope;
- the last state is closed by hand, and the tap editor is built to cost three
  minutes: you press Space on each line while the track plays, each tap is
  snapped to the nearest real onset within the `[-250 ms, +120 ms]` window —
  asymmetric, because the hand is always late — and the **median** of the offsets
  on the snapped lines corrects the ones that didn't find an onset. It is that
  person's reaction latency at that moment, measured instead of guessed. The
  onsets come out of the spectral flux computed with the FFT `rymembra-play`
  already had for the spectrum: no new dependency, no binary to package.

The LRC is read by **the core**, in `rymembra_domain::testo`: the window receives
lines already in order and already in milliseconds, and doesn't know what a
`[mm:ss.xx]` is. A second reader written in TypeScript would have diverged from
the first on everything the format doesn't say — and a 1998 format says almost
nothing.

The light that crosses the lit line is a CSS variable written on a `ref`, outside
React: making it a state would mean rebuilding the tree twenty times a second to
move a gradient by one pixel. Where the words' timings are there — the extended
`.a2.lrc` — the front leaves the line and moves to the words, and it's the only
case in which that light says something true instead of being a kind lie.

### Fixed — the lit line lit up and vanished

`--color-accent` did not exist. The accent token in this program is called
`--accent`, and the stylesheet called it by the other name in nine places — two
of which were the gradient that lights the lyric line currently playing.

A CSS variable that doesn't exist doesn't leave its property uncovered: it makes
the **whole** declaration invalid. So `background-image` fell back to `none`, and
since that line entrusts its color to the gradient and sets
`color: transparent`, the result was that the lit line — and on an `.a2.lrc`
every word of the lit line — became perfectly invisible. All of the lyric could
be read except the line being listened to: it lit up, and vanished.

The other seven uses degraded silently, which is why nobody had noticed: invalid
`color` and `border-color` inherit or fall back to `currentColor`, so the tap
list and the shortcut key only lost their accent. Two `border-radius` values, on
the other hand, fell to zero, and the two controls carrying them were square in
an interface that doesn't have a single sharp corner.

All fifteen uses of the stylesheet's four dead variables were fixed
(`--color-accent`, `--color-border`, `--color-warning`, `--radius-control`). In
the lit line's gradient the right name brings a nested fallback with it,
`var(--accent, var(--color-text-1))`: it's the only place where a missing
variable means not «without accent» but «without text», and a defect that erases
what you're reading must not be able to come back through a rename.

### Fixed — on a wrapping line the front split in two

With the lit line put back on its feet, the defect underneath became visible. On

    Guardo nel retrovisore, dietro me si sta
    scuencendo l'autostrada

a quarter of the way through, «Guardo nel» **and** «scuencendo» were both lit:
two detached fragments, and the line below lighting up in parallel with the one
above instead of after it. In a narrow column every second line wraps, so the
front said the wrong thing almost always.

The cause: the gradient sat on the **block**, and a block that wraps stays a
single one wide. The same horizontal cut fell on all its visual lines in the same
instant.

Now the lighting lives on an **inline** element inside the line. On an inline
that wraps, `box-decoration-break: slice` applies: the background is painted as
if the fragments were one after another, and only then sliced line by line — that
is, exactly the order needed. It costs one element and no extra writes per frame;
the alternative, one element per word as in the extended LRC, would have been `N`
writes every fiftieth of a second for the same result.

The extended LRC didn't have this defect and never had, for the same reason the
other one doesn't have it now: there every word is already an inline element with
its own gradient.

### Fixed — the lyrics panel, which didn't follow and couldn't be read

The same screenshot said three other things, each small enough not to be noticed
on its own: the panel was stuck at the top after half a minute of a track, and
all of the lyric sat at 46% white over the spectrum's purple bars.

- **Automatic scrolling switched itself off.** The pause the panel takes when you
  scroll it by hand was hung on the `scroll` event — which is also emitted by the
  scrolling the panel itself asks for. That is: it followed the line once, that
  following put it on pause, and during the pause all the subsequent lines went
  by. Now the pause is hung on the **gesture** — the wheel, the finger, the keys
  that scroll — which is the only thing a person does and the browser doesn't.
- **`padding-block: 40%` was not «half a panel».** A percentage in padding
  resolves against the container's width, vertically too: on a three-hundred-and-
  sixty-pixel column that was a hundred and thirty instead of six hundred, and
  the lit line couldn't rise to its place until the song was halfway through. The
  breathing room is now provided by two spacers, where the same percentage is
  measured against the height — and they appear only for a lyric that scrolls,
  instead of pushing untimed lyrics down too.
- **The panel was transparent over a canvas that redraws itself.** A 45% scrim is
  the right recipe over blurred cover art and the wrong one over the spectrum,
  which leaves the bars full precisely in the lower half — where almost all of
  the lyric is. It is now 82%, and the not-yet-sung lines move from
  `--color-text-3` to `--color-text-2`: over the worst case they sit at 6.6:1
  instead of 4.4:1.

And three things that were missing:

- the **last line** of each track stayed white and still, because progress is
  measured up to the following line and there was no following line. The bottom
  is now given by the file's duration, which the domain doesn't know and the
  window does;
- in the **intro and the breaks** between two verses nothing was lit, and a
  motionless panel looks broken precisely when it's working. In their place there
  are three dots that fill up, driven by the same `--avanzamento` as everything
  else: no new mechanism, the same variable read by three elements. Below three
  seconds they don't appear, because they'd be a flicker;
- **you click a line to jump to it**. The offsets are undone instead of being
  applied — the lines' timings are never touched, that's the rule of the whole
  module — and only one line at a time is in the tab order, because two hundred
  stops inside a panel you read is not accessibility.

Around that: the lyric column has become fluid (`clamp(340px, 26vw, 460px)`)
because at a fixed three hundred and sixty pixels almost every line wrapped while
eighteen hundred pixels of nearly empty scene were left in the middle of the
screen; the lines fade at the edges instead of being sheared off by the panel's
corner; and «back to the track» says that following is paused, which is what lets
the pause last six seconds instead of three without losing anybody.

### Added — giving back to LRCLIB, and why it's a button and not a checkbox

After syncing a lyric by hand you can send it to LRCLIB. It's worth being
explicit about how, because here the form **is** the substance:

- it's a gesture, one track at a time, and it's pressed after seeing what is
  being sent. Never in bulk, never automatic, never attached to saving — because
  saving always happens, and everything attached to saving is automatic by
  definition;
- **the lyric that was inside a file's tag is never published**, nor is what has
  just arrived from the catalog. The rule lives in `testi::da_restituire`, not in
  the window: it holds even if one day the button were somewhere else;
- the untimed text accompanying the submission is **derived** from the LRC being
  sent, never taken from elsewhere: that way it is by construction the same text,
  and there's no way to send two versions saying different things;
- with the lyrics switch off, the button doesn't appear.

`PRIVACY.md` § 2-bis now lists line by line what goes out when it is pressed, and
`TERMS.md` § 3-bis says the thing usually left unsaid: what you're sharing are the
timings, the words stay the rights holder's, and sending them to a public catalog
is your decision and not one the program takes for you.

Publishing takes a few seconds, and not because of the network: LRCLIB asks for
an SHA-256 proof of work on every submission. It's an honest defense — it doesn't
touch someone sending one lyric at a time and makes sending a hundred thousand
impractical — and the window says so **before** you press, not after.

Musixmatch, Genius, AZLyrics, LyricFind and the Chinese catalogs stay out, and
now CI verifies it on every change: the «No forbidden lyrics source» step in the
`niente-di-vietato` job, next to the one that keeps the downloader tools out. The
decision lives in CI, not in the memory of whoever is reviewing.

### Added — the updater, and the request that wasn't there

Whoever installed 0.1.0 stayed on 0.1.0. Now, two minutes after startup and then
every half hour, a background thread asks GitHub whether a newer version has come
out, and when there is one it says so with a band above the content — version,
release notes, «Update» and «Not now».

**It is a network request that starts on its own, and this changelog is the place
to say so.** Until yesterday `PRIVACY.md` § 6 said «no request at startup: there
is no update check», and that sentence became false with this commit — so it was
rewritten in the same commit, and the check now has a numbered section of its
own. Nothing goes into the request: no identifier, no counter, not even the
installed version. It's a GET to a public three-hundred-byte file, and the
comparison between the two numbers happens here. It switches off in *Settings →
Updates*, and switched off nothing goes out.

It doesn't install by itself. Installing means closing the application, and doing
it while somebody is listening — or while they're reorganizing thirty thousand
files on disk — is the kind of thing that is forgiven once only. The thread finds
and waits; downloading starts from a button, and before the installer is run its
minisign signature is verified against a public key compiled into the executable.
A «not now» applies to that version alone and is written to the database, not to
memory: a warning that comes back on every restart is a warning people learn to
dismiss without reading.

The thing that could have gone wrong in silence is something else, and it's why
`strumenti/manifesto.js` exists: if the private key CI signs with isn't the half
of the one the already-installed executables know, the `latest.json` is perfect,
the installer downloads, verification fails and **nobody updates** — and nobody
notices, because the failure happens on other people's computers. The script
compares the eight identifier bytes minisign puts both in the key and in the
signature, and fails the release if they don't match.

The release is born as a draft, and `/releases/latest` skips drafts: publishing it
**is** the gesture that sends the update to everyone. Automating that is two
lines; it isn't done, because it's the only point in the chain where a person
looks at the thing before it goes out.

A shared MEGA folder wasn't used, which was the first idea. A
`mega.nz/folder/<id>#<key>` link isn't a downloadable file: the key sits in the
`#` fragment, which by definition never reaches the server; the real URL is
obtained with a POST to the API and is temporary and tied to a rotating node; the
bytes that come back are AES-128-CTR encrypted with a meta-MAC to verify; and
anonymous downloads are counted per IP address, so behind a shared NAT users
would burn each other's quota. `tauri-plugin-updater` has no point at which to
substitute its own downloader: MEGA would have meant giving up the plugin and
rewriting the signature verification by hand too, that is, the one part that must
not be got wrong.

### Added — Italian and English, and German costs one file

The interface was written in Italian and nothing else: the strings were inside
the JSX, `«1 brano» / «2 brani»` was stitched into `formato.ts`,
`<html lang="it">` was fixed in `index.html`, and `toLocaleString("it")` appeared
by hand in forty-five places across seventeen files — plus three times without an
argument, that is, three numbers following the operating system while all the
others followed Italian.

Now it speaks two languages, and — this is the part that matters — adding a third
costs **one file**: you drop `de.json` into `apps/desktop/src/lingue/` and the
program finds it. No registry to update, no `switch` to lengthen, no import to
write. The pivot is Vite's `import.meta.glob`: the list of available languages
**is** the folder's contents, and the native name the language appears under in
the selector travels inside the file itself, under the reserved `_nome` key.
Tested: copied `en.json` to `de.json`, changed `_nome` to «Deutsch», translated
three keys — German appears without a single `.ts` having been touched, and the
untranslated keys show in English.

No `i18next`: the project has four runtime dependencies in total, and a
two-hundred-and-sixty-line module does this job better than forty kilobytes of
generic library. No `<ProviderLingua>` either: the repo doesn't use Contexts —
`grep` for `createContext` across all of `src` gives zero results — and the
language follows the same shape as playback, a module with
`useSyncExternalStore`. It was needed in practice too: `Impostazioni` already
receives sixty-one props, and passing `t` down by prop drilling through seventy
files wasn't sustainable.

The choices, in brief:

- **The language at startup** is detected from the system, with `de-DE` reduced
  to `de`; if there's no file for that language, **English** — even though the
  development language is Italian. They are two distinct roles and the code keeps
  them separate: `"en"` for someone arriving with a Swedish system, and again
  `"en"` for the keys missing inside an incomplete `de.json`.
- **The choice lives in the core's preferences** (`ui.language`), next to the
  theme, so it ends up by itself in the Drive backup and in the exportable
  profile — `profilo.rs` is an inclusion list, and forgetting it there would have
  given a profile that restores everything except one thing. No migration:
  `settings` is a key/value table.
- **No flash of the wrong language**: the window is born invisible
  (`"visible": false`) and the frontend shows it with the `pronto` command, which
  now also waits for `Avvio.lingua`. The system language is applied before the
  first paint, the saved one before the window is seen.

The `i18nKey` field was already there and nobody read it: `ErroreIpc` has carried
it from the core all along, generated in `errors/catalog.rs` as
`concat!("errors.", <code>)`, and the frontend instead used a hand-written table
of twenty-five Italian messages keyed by code — twenty-five entries against a
hundred and four codes. Now the key is decided by the core and the text by the
language catalog, where all one hundred and four are: the **eight orphans** the
user saw with the backend's raw message are closed.

Also translated: the two hundred and twenty-nine `aria-label`, `title` and
`placeholder` attributes — looking only at the nodes' text would have left
accessibility monolingual. And the seventeen `const` tables with labels inside
have become functions, because a module constant freezes the language at the
first import.

Two things deliberately stay in the language they are born in, and it isn't an
oversight: the core's «Unknown album» and «Unknown artist» placeholders — which
`library.rs` writes **into the database rows** and `organize.rs` uses for **folder
names on disk** — and the attribution line `prelievo.rs` writes **into the tags of
a downloaded file**. Translating them where they are born would give different
album keys between two startups in different languages, folders in two languages
side by side, and an attribution that changes language depending on the month.
They are values, not labels: the frontend recognizes the two placeholders and
substitutes them at drawing time, and paths already written are not touched.

Out of scope, and worth saying: `tauri.conf.json` (`title`, `shortDescription`,
`longDescription`) stays Italian. The window title and the installer's texts
can't be localized without `bundle.windows.nsis.languages`, which isn't there.

**A guard in CI.** `strumenti/lingue.js` compares the keys of every
`lingue/*.json` with `it.json` and fails listing the missing ones — and also the
leftover ones, which are keys renamed elsewhere and not here, that is, text
nobody will ever draw. Without it, the second `de.json` is discovered incomplete
when somebody uses it: the engine falls back to English and draws all the same,
and that is precisely what makes a half-finished translation invisible.
`node strumenti/lingue.js --scrivi` lines up the missing keys with the Italian
text, so they're left to be translated instead of to be found.

### Removed — YouTube, Spotify scraping, and the packaged binary

The biggest thing in this round is a subtraction, and it's worth writing down
why.

**`rymembra-yt` — deleted in full.** Five thousand five hundred lines that invoked
`yt-dlp.exe` to take the videos' bytes, plus YouTube Music's internal API. The
*YouTube API Developer Policies* § III.E.1.a forbid it in terms that leave no
margin: «You must not… download, import, backup, cache, or store copies of
YouTube audiovisual content». There was no configuration that made it lawful.

Nor was there a corrected version of the module. The same policies forbid
separating audio from video (§ III.I.7) and playing it from a player that isn't
visible (§ III.I.9), and limit metadata retention to thirty days (§ III.E.4). A
music player that keeps a library is exactly the thing those three rules rule
out: YouTube wasn't fixed, it was removed.

**`rymembra-spotify` — deleted in full.** It talked to private endpoints: the
internal GraphQL with the persisted queries' hashes, anonymous tokens
reconstructed with HMAC-SHA1, the anonymous handshake, and **Spotify's web
player client id** — not ours — with a forged Chrome User-Agent. It was
unauthorized access to the service, and it was the violation nobody had declared.

The **lawful** half went with it: OAuth consent to the Web API. That one worked,
but the *Spotify Developer Policy* (III.5, III.9) limits what can be done with
the data it returns, and a library that keeps it for years doesn't fit inside
those limits. What remains is the GDPR archive, which is the user's by right
(art. 20) and carries the **complete** history instead of the last fifty listens.

**`resources/bin/yt-dlp.exe`** — eighteen megabytes, and the `bundle.resources`
line that packaged them. The installer now contains **no third-party
executable**.

Visible consequences: importing from a Spotify or YouTube link disappears, and
the selector between the two services disappears. What remains is the GDPR
archive and the playlist files, and the free catalogs arrive.

### Added — the free catalogs

**`rymembra-catalogo`**, a new crate that talks only to `rymembra-net`: no child
process, no binary to package, HTTP requests you can read in the code. In the
first round there is the **Internet Archive** — Live Music Archive, netlabels,
public domain — with search, item reading and file fetching.

The concept that carries the weight is `Disponibilita`, and it didn't exist
before: the structured answer to the question «can I take this track?», in place
of the earlier implicit assumption («YouTube has everything»). Next to it sits
`Licenza`, and in both cases **the restrictive value is the default**: a license
that isn't known counts as «no copying», and `preleva` refuses before making any
request at all.

**«To buy»**, a new section in the imports page. The queue's `Introvabile` state
changes meaning — no longer «it isn't on YouTube» but «no lawful source has it» —
and becomes a shopping list with links to Bandcamp, Qobuz and Discogs. It is the
honest substitute for a download that cannot be done: saying **where** to get that
track, in places where the people who made it get paid.

**The nature of the recording**, said on screen. The free catalogs don't have the
commercial catalog's studio versions: they have concerts, reissues, reworkings —
the Live Music Archive is made **only** of concerts. Rymembra accepts them, and puts
a pill next to the track saying which one it took. Anyone rebuilding a precise
record can switch that behavior off (`catalogo.alternative` in the settings).

**Each track's license**, written into `desiderati` (migration 10) and shown in
the queue. A file that enters the library without anyone saying on what
conditions it did is a file nobody will know in a year whether they can share.

### Added — what it takes to distribute

- **`LICENSE`** at the root: the MIT text that fourteen manifests declared and
  that existed nowhere.
- **`THIRD-PARTY-NOTICES.md`**, generated by `strumenti/licenze.js`: it covers
  the eighteen **MPL-2.0** crates (the whole symphonia family, plus cssparser and
  selectors), `cpal` and `tao` which are **Apache-2.0 with no alternative**,
  `ring`, and the thirteen `Unicode-3.0` crates.
- **`apps/desktop/src/font/OFL.txt`**: Geist and Bricolage Grotesque were
  packaged bare, and the SIL OFL requires the license to be distributed with
  them.
- **`publish = false`** in all thirteen manifests: none of these crates goes to
  crates.io, and until yesterday an absent-minded `cargo publish` would have put
  them there.
- **`README.md`**, **`PRIVACY.md`**, **`TERMS.md`**: they didn't exist. The terms
  carry the Live Music Archive's non-commercial constraint, which is a condition
  of use and not a footnote.
- **Two CI workflows** (`.github/workflows/`). The first tests everything; the
  second, from a tag, produces the installer. The first has a separate job that
  fails if somebody puts a binary back in `resources/bin` or reintroduces an
  unlawful downloader tool: the rule holds if something enforces it.
- **`strumenti/versione.js`** and **`strumenti/licenze.js`**, with the npm
  scripts `check:version`, `version:set`, `licenze` and `verify` — which the
  CHANGELOG had been assuming existed for months without their existing.
- **The site's email module has been removed.** It asked for an address, promised
  «an email when your wave opens» and **sent it nowhere**: no backend, no privacy
  notice, and the button turned green all the same. Collecting an address and
  throwing it away is worse than not asking for it. With it, the site's three
  false claims were corrected: «Nothing here is fetched from a network», «macOS ·
  Windows · Linux» when the only target is NSIS, and «no stream».

### Changed — the application identifier

`dev.rymembra.desktop` → **`io.github.federicobaratti.rymembra`**.

The first is a reverse-DNS on `rymembra.dev`, a domain that isn't mine. On
something that gets published that isn't a subtlety, and changing it **before**
the first release costs one person; changing it afterwards costs everyone.

**If you already had a trial library**, the data folder and the keychain service
name move too. In practice:

- the library is in `%APPDATA%\dev.rymembra.desktop` and Rymembra now looks for it in
  `%APPDATA%\io.github.federicobaratti.rymembra`: renaming the folder finds it
  again, or you launch with `RYMEMBRA_DATI=...` pointed at the old one;
- the connections to Google Drive and to the scrobbling services have to be
  redone: the tokens sit in Credential Manager under the old service name, and
  looking for them under the new one gives «not connected».

### Added — the core in Rust

A workspace of five crates plus the desktop application:

- **`rymembra-domain`** — pure, with neither clock nor disk: track and playlist
  keys, text normalization, album grouping, queue with shuffle and repeat, scan
  plan with move detection, reorganization plan, statistics merging, listening
  rules, error catalog. Tested with golden files and parity tests.
- **`rymembra-play`** — the audio engine, one only: `cpal` plus `symphonia`, three
  threads and a lock-free ring between the decoder and the audio callback.
  Gapless, ReplayGain, volume. In the old tree playback was written twice —
  Howler in the webview, ExoPlayer in Kotlin — and diverged with every change.
- **`rymembra-app`** — the orchestration: database and migrations, filesystem,
  metadata, cover art, scanning and FTS5 search, playlists, executing the
  reorganization with a journal and an undo, importing from the old database,
  persistence of the queue and the volume.
- **`rymembra-skin`** — the token registry, parametric effects with a declared
  cost, the parts registry, the compiler, the `.ryskin` format with the guards
  for an untrusted archive.
- **`rymembra-cloud`** — the Google Drive backup: OAuth 2.0 with PKCE, an ephemeral
  loopback server for consent, Drive REST v3 restricted to the application's
  private folder, the system keychain for the token. It never receives a database
  connection, and that is how «no library lock stays held during a network
  request» becomes a property the compiler verifies instead of a comment.

### Added — the Google Drive backup

What a scan **cannot** rebuild — play counts, ratings, favorites, playlists,
watched folders, installed skins and Studio drafts — existed in one place only,
and a reinstall carried it away.

- **Automatic backup, manual restore.** A pass every quarter of an hour and after
  every change, with debouncing: ten hearts in a row are one save, not ten. The
  local database is never rewritten without somebody pressing «Restore».
- **Three kinds of file, not one archive.** The metadata is seventy kilobytes
  compressed and changes continuously; a skin reaches twenty megabytes and almost
  never changes. A single archive would have re-sent twenty megabytes for every
  rating given.
- **«Nothing has changed» in a single request.** Every file carries its blake3
  fingerprint in `appProperties`: on a library at rest, a pass is one
  `files.list` and nothing else.
- **The remote file never regresses.** Before overwriting, it looks at who wrote
  it: if it was another computer, that one is downloaded, merged in memory with
  `merge_stats` and the union is uploaded.
- **The restore is a plan you look at first.** «1,384 unchanged, 17 to update»,
  each one's delta, the playlists with «22 of 30 tracks present here», the folders
  that no longer exist. Applying it is idempotent: doing it again proposes an
  empty plan.
- **It doesn't destroy.** Counts go up and not down, watched folders are united
  and not replaced, an installed skin isn't overwritten, a Studio draft isn't
  touched. Tracks in the backup without a file on this disk are **listed** and not
  recreated: a row with no file doesn't open, and the next scan would remove it.
- **The scope is `drive.appdata` and nothing else.** The folder is private per
  application and per account, invisible in Drive, and disappears when the user
  removes the app's data. It is a non-sensitive scope: no verification from
  Google. Consent is given in the system browser, never in the webview; the
  refresh token lives in the operating system's keychain and never in the
  `settings` table.

### Added — the desktop application

A Tauri 2 window over the core, with no logic of its own:

- **Library**: watched folders, scanning with progress, the album grid, the track
  list with four sort orders, full-text search, favorites and ratings.
- **Playback**: a floating bar with a slider, volume, shuffle and three-state
  repeat; a queue panel with drag reordering; «play next» and «add to queue» from
  the context menu. The position is interpolated between the core's 250 ms ticks,
  which sends four events a second and not sixty.
- **Playlists**: creation, renaming, deletion with a sync tombstone, adding and
  reordering. Identity is the normalized name, the same key the importer uses.
  Imported automatic playlists can be seen but not edited by hand: their
  membership is decided by the rules, and a recomputation would wipe out any
  manual addition.
- **Library reorganization**: a preview of every single move before touching a
  file, execution with a journal written row by row, an undo.
- **Import from the old database**: preview and then execution, with an explicit
  list of the tracks not found again.
- **Drive backup**: a section in the Settings with the automatic switch, the
  connected account, the time of the last pass, «Save now» and «Restore…». The
  restore is a dialog with the same shape as the reorganization: you see the list
  of what would come back before it comes back. The thread that saves runs in the
  background and takes the library lock in two short windows only, so a pass
  doesn't stall either playback or a scan.
- **Installed skins**: `.ryskin` files read from the data folder, a selector, a
  persistent choice. An unreadable skin disappears from the list instead of
  breaking it.

### Added — the interface redesign

The design document is in `disegno-ux.md`: the five principles with their reasons,
the map of the 47 tokens, that of the 51 parts — **which ones the markup emits and
which it doesn't, with the why** —, the scales, the motion, the keyboard, and the
contrasts measured in both themes.

- **Icon system**: 38 symbols in an SVG sprite mounted once only, `currentColor`
  at 1.6 stroke. Before they were Unicode glyphs (`⏮ ⏸ ⏭ ♥ 🔇`): every system
  draws them its own way and two of them draw them in color.
- **Inter Variable packaged** in `apps/desktop/src/font/`. `--font-sans: 'Inter
  Variable'` was a declaration with no file behind it. Self-hosted: the CSP
  doesn't declare `font-src`, so `default-src 'self'` applies and no request
  leaves the window.
- **Three columns — I navigate, I look, I listen** (240px · the rest · 348px). The
  sidebar goes back to being navigation only: the configuration had been mixed
  into it in five blocks. The third column takes the bottom bar's place; below
  1100px it closes and the floating player goes back to exactly what it was.
- **Settings** is a page, with six sections: folders and scanning, appearance,
  playback, motion and access, from the previous version, library and data. The
  folders and the `.ryskin` files dropped onto the window land there too —
  `dragDropEnabled` was on and had no handler at all.
- **Light, dark or system theme**, with no new command: the compiler already
  emits the `[data-theme='light']` selector.
- **Artists**: a new view, with `list_artists` in `rymembra-app` and `sort_name` in
  `rymembra-domain` (The Cure under C). The portrait is a 2×2 mosaic of the real
  cover art: there's no network, and an artist image will never exist.
- **Now playing**: a two-column screen where the navigation **stays** — covering
  everything would force you to close it to change view. Three doors to open it,
  `Esc` to leave. The lyrics and equalizer buttons are there **disabled, with the
  reason written**: the core exposes neither lyrics nor bands, and a fake spectrum
  would be the interface's only lie.
- **Cancellable scan**: `Scan::run` asks the caller whether to continue after
  every batch. Cancelling skips the block of unclaimed disappearances — those rows
  are candidates for moves that the later batches would have paired up, and
  deleting them halfway would lose ratings and favorites. What remains is a
  correct and incomplete library, as after any interruption. Progress follows
  whoever leaves the section, as a notification at the bottom right.
- **Multiple selection**, with a bar that appears in the player's place, and the
  **keyboard map in one place**: `Space`, `/`, `←→`, `↑↓`, `F`, `Esc`, and
  `Alt+↑↓` to reorder the queue — HTML5 dragging isn't reachable from the
  keyboard, and that was the queue panel's defect.
- **Skin Studio**, three views. *Inspect*: a probe that, passing over the live
  preview, says **what the thing you're looking at is called** — it walks up from
  the target comparing the classes with the registry, and what isn't a part
  doesn't light up. *Document*: the JSON, the compiled CSS and the comparison with
  Plain, with the errors carrying `nearest_parts()`'s suggestion as a button; an
  error does **not** switch off the preview, which stays at the last valid state
  and declares it. *Palette*: usage count per color, dynamic sources per
  individual token (the text never follows the cover art), capabilities, and the
  checklist before export — blocked by the errors, not by the warnings.
- **«Create theme»**, in Settings › Appearance. The Studio only knew how to **open
  a skin that already existed**: `studio_documento` answers `skin.notFound` to an
  identifier it doesn't know, and the «Derive…» button on the stock skin passed
  `plain`, so the draft ended up in `bozze/plain/` and the manifest went on saying
  `"id": "plain"` — that is, it produced a package `skin_installa` deliberately
  refuses. Now a dialog asks for name, author, description and which skin to start
  from; the identifier is **derived from the name** and shown as you type it,
  obeying the format's strict rule (2 to 48 of lowercase letters, digits and
  hyphens, beginning with a letter) rather than the looser guard on paths. The
  theme is born **installed and active**, not as a draft: without that, the live
  preview wouldn't be the application — which is the second of the three rules the
  Studio is built on.
- **`skin_installa_sorgente`** and the **«Save and use»** button in the Studio: a
  manifest gets installed without going through a file on disk. Before, the only
  road was exporting a `.ryskin` into some folder and reinstalling it from the
  Settings' dialog — two path choices for a file nobody wanted. The package is
  **read back** before being put down, that is, it goes through the same guards as
  a skin that arrived over the network. «Export .ryskin» stays, and serves what it
  really served: **giving** a theme to somebody else.
- **Three new parts** in the registry, from 48 to 51: `list-row`, `segmented`,
  `selection-bar`. And the markup now names them: **it emits 42 of them**, where
  before it emitted zero — that is, there was a skin system no skin could use
  beyond the tokens.
- **`meta.preview`**: the three colors on a skin's card are chosen by its author.
  Before, the interface guessed them by taking `surface.0`, `surface.2` and the
  accent, which for two skins out of three worked by accident.
- **Contrast warning** in `check_skin`: every text/surface pair below 4.5:1, in
  **both** themes. `contrast_ratio` existed and only the tests called it.
  `cargo run -p rymembra-skin --example contrasti` prints the table, and that's
  where the document's numbers come from.
- **`SkinIpc` carries layout and motion**: `layout` and `motion.intensity` were
  compiled and nobody read them. The interface now honors them, with the system's
  `prefers-reduced-motion` always beating the skin.

### Added — the graphic finishing

The redesign had finished the **system**; this pass does the **material**. Up to
here the stylesheet contained not one `color-mix`, not one blur and not one
keyframe animation: every surface was a flat tint laid on another flat tint.

- **The cover art was all the 160-pixel thumbnail.** `Copertina` always asked for
  the `.t` file, even for the «Now playing» cover, which is three hundred and
  sixty wide and on a 150% screen is five hundred and forty real pixels: a 160
  JPEG enlarged three and a half times. Now the original arrives in the three
  places where the cover art **is** the subject — full screen, third column, an
  album's header — and the grid stays on the thumbnail, where it's the right
  choice. An album's header, which had had no image at all since the redesign, has
  one again.
- **The ambience is the cover art.** Behind the big cover and behind the third
  column there is the image itself, enlarged and blurred by sixty-four pixels,
  with the earlier `--hero-rgb` gradient underneath for when there is no cover.
  Better than an extracted tint, because a red record with a yellow band gives a
  red **and** yellow ambience. The `np-scrim` veil stays neutral and stays on top:
  it's the line that guarantees the title's contrast.
- **A model of light.** Five new properties in `stile.css` — `--spigolo`,
  `--incavo`, `--alzata`, and the two already-composed forms `--luce` and `--filo`
  — written with `color-mix()` inside `light-dark()`, so with not a single literal
  color and with the direction inverting itself between the two themes. Every
  raised surface has a bright thread on the top edge and a gradient that runs out
  going down; every groove — tracks, fields, bars — has its own recess.
- **Shadows go from one layer to two**: a short contact and a wide ambient. A
  single layer cannot say at once where an object touches and how high it sits.
  The test isn't a fixed value but the property, in
  `le_ombre_hanno_un_contatto_e_un_ambiente`.
- **The radii come from the tokens.** Six fixed numbers — 4, 5, 6, 8, 10 — sat
  inside containers that used `--radius-card`: a skin that squared everything off
  left six rounded corners. They are derived now, and zero stays zero.
- **The view transitions, which the skin had been writing all along.**
  `motion.routeTransition` was declared in `plain.json`, compiled into two
  `@keyframes` and two `::view-transition-*`, and never executed: the call to
  `startViewTransition` was missing. The application's stylesheet contains no
  duration
  or curve for that crossing — they belong to the skin. Whatever doesn't take
  part carries a `view-transition-name` of its own.
- **A single global focus ring**, where before there were seven local ones and
  everything else fell back to the engine's default outline.
- **The loading placeholders**: `skeleton` was a part registered and emitted only
  by the Studio's preview. `caricaVista` waited and then substituted, so during
  the request the previous view's content stayed standing.
- **The page header wraps.** With the third column open on a 1280 window the
  content is six hundred pixels wide, and the title — the only `flex: 1` — shrank
  to a single letter while the search field stayed as wide as on a full screen.
- **The full-screen title is fluid and sits on two lines**, measured against the
  right container: «Solar Sailer - Remixed by Pretty Lights» read «Solar Sailer -
  …», that is, without the part that distinguishes one version from another.
- **The display typeface arrives where the title is the page**: an album's
  header, the statistics numbers, the mark, the empty states, the third column's
  title. And `tabular-nums` where a number in sans changes in place.
- **«Sala», the second skin.** The listening room: warm blacks, brass, the red of
  a label at the heart, monospace as the display face. A single light source — the
  `lampada` pattern — and nine cost points out of ten. It's the proof that the
  parts registry earns its place: Plain repaints none of them, Sala seven.

### Added — the equalizer

Ten octave bands — 31, 62, 125, 250, 500 Hz, 1, 2, 4, 8, 16 kHz — adjustable by
±12 dB, with stock presets and savable presets. It's in two places: a panel from
the button next to the volume in the player bar, and a card in Settings ›
Playback. One component, in two sizes, like the transport.

- **`rymembra-play::equalizzatore`**: a cascade of ten *peaking* biquads from the
  RBJ cookbook, in transposed direct form II with the state in `f64`. The form and
  the precision aren't pedantry: the 31 Hz band on a 48 kHz output has its poles a
  thousandth from the unit circle, and in `f32` in direct form I that filter
  doesn't sound wrong — it hisses. No `mul_add`, which without FMA enabled becomes
  a call to libm's `fma()` inside the audio callback.
- **The filters live in the callback, not before the ring.** Filtering in the
  decoding thread would have been much simpler and would have made every slider
  respond two hundred milliseconds after the finger — the ring's reserve. The cost
  of doing it in the right place is a **second lock-free ring**, the coefficients'
  one: fifty floating-point numbers can't be published with atomics without
  somebody being able to read half of one curve and half of another.
- **Automatic pre-amplification, measured instead of guessed.** The obvious
  shortcut — attenuating by the most-boosted band — is off by a lot: ten bells an
  octave wide overlap, and raising them all by 12 dB produces about twenty in the
  middle of the spectrum. The curve is evaluated on a grid of 89 frequencies
  **anchored to the bands' centers**, and attenuated by the real peak. With a
  sparser grid the measurement was off by over a decibel and the output clipped
  anyway: the two tests that prove it are in the file.
- **A curve change is interpolated in ten steps** in the decoding thread, on the
  decibels and not on the coefficients — the road between two stable biquads
  passes through biquads that aren't. It's the volume's `RAMPA` carried to where
  the ramp didn't reach: without it, loading a preset with the music on makes a
  crack.
- **The filters' state is cleared along with the ring**, on the same flush that
  follows a seek: it's a remnant of the earlier point exactly like the samples
  still in flight.
- The curve and the presets live in `settings` next to the queue and the volume
  (`player.eq`, `player.eq.presets`), so no migration. A curve of the wrong length
  is normalized instead of being thrown away, and the values are clamped on
  reading: that file can be opened and corrected by hand.
- **`equalizzatore` is the only playback command that doesn't send
  `riproduzione:stato`**, and that isn't an oversight: composing that state
  requires reading the current track from the database, and the command goes out
  about fifteen times a second for as long as a slider is under a finger. It sends
  `riproduzione:eq`, which is two fields and no query.

### Fixed — what could only be seen by using it

Two big defects no document listed, because they aren't found by reading: one is
found by counting the rows of a real library, the other by looking at the window
while it plays.

- **Track two hundred and one was unreachable from any view.** The list asked for
  a page of two hundred and asked for no more: no button, no scrolling, no message
  — it simply ended. On the library of the person who works on it, two hundred and
  fifty-eight tracks, fifty-eight were missing. Likewise beyond the four hundredth
  album, and favorites were fetched by asking for **two thousand** tracks and
  filtering them in the window: the whole library read at every visit, and whoever
  has more didn't see the ones beyond.
  Now there is `usePagine`, with a sentinel at the end of the list watched by an
  `IntersectionObserver`. Three new queries in the core: `list_liked` (ordered by
  when the heart was given), `albums_by_artist` — an artist's page **filtered** in
  the window the albums already downloaded, so an artist beyond the four hundredth
  gave an empty grid under a title saying «three albums» — and `search_count`,
  because «N results» stated the length of the first page: «60 results» for a
  search that had three hundred.
- **The window redrew itself twenty times a second while playing.** The
  interpolated position was a `useState` inside `App`: every 50 ms tick redid the
  header, the body with all the list's rows, and the `contesto` object — whose
  `useMemo` had `posizioneMs` among its dependencies, so it was doing nothing. The
  keyboard listener was removed and put back on every tick too. It contradicted
  `disegno-ux.md §9`, which declares that no component must ask for anything at
  that rate.
  The position now lives in an external store read with `useSyncExternalStore`,
  and **one leaf alone** reads it: `Scrubber`. Measured with a temporary counter in
  `RigaBrano`, eight seconds of music: from about forty-one thousand row draws to
  **zero**.
- **The `#` column said something meaningless outside an album.** It showed the
  track number inside **its** album, so in a flat list it read `1, 39, 8, 1, 5, 1,
  9…`. Now it's the track number only inside an album, where it serves to find the
  piece on the sleeve, and the list position elsewhere.
- **Reordering tracks in a playlist was in the IPC and unreachable.**
  `playlist_riordina` had existed since day one and nobody called it: the queue had
  both dragging and `Alt+↑↓`, a playlist's list had neither. Now it has both — and
  both finally have a **drop indicator**, which the queue lacked too: you dragged
  without knowing where the row would end up.
- **The three numbers on a statistics card lost their baseline** when an eyebrow
  wrapped: «NO MATCH» over two lines dropped its number fifteen pixels below the
  other two.

### Added — the spectrum, and it isn't fake

The button was there, disabled, and the tooltip told the truth: «the audio engine
exposes neither samples nor bands, and drawing a fake one would be the interface's
only lie». Now it exposes them, so the reason it was disabled is gone. The rule
hasn't changed: what is drawn comes from the sound that comes out.

- **`rymembra-play::spettro`**: the samples are taken in the audio callback — the
  only place that sees what actually comes out — and pass through a **third
  lock-free ring**, after the two the crate already had. A `push` that fails loses
  the sample, and that's the right hierarchy: the alternative would be making the
  callback wait, that is, the one thing realtime forbids.
- **After the equalizer and before the volume.** After, because a curve that
  raises the bass must be visible; before, because a spectrum that drops when you
  turn the knob down describes the knob and not the music.
- **A hand-written 4096-point radix-2 transform.** The repo's rule is that a
  dependency has to be argued for, and for a real transform of fixed length the
  argument doesn't hold. Four thousand points and not one thousand: at 48 kHz
  that's 11.7 Hz per bin, and the 31 Hz band occupies two bins — with a thousand it
  would have occupied half of one, and the first bar would have shown DC instead of
  the bass. Five tests plus Parseval.
- **DC is removed before windowing.** Multiplying a fixed value by a Hann window
  gives the window, whose spectrum spills onto the neighboring bins — which at 48
  kHz fall inside the 31 Hz band. Without it, any offset in the chain would show up
  as an enormous bass that isn't there.
- **The octave's energy is summed, not averaged.** Octave bands have proportional
  width: two bins for 31 Hz, nine hundred for 16 kHz. Averaging, the highs stayed
  at zero even on a piece full of them. It was found by looking at it.
- **The bands are the equalizer's ten**, so `eq-bars` and `eq-slider` — two parts
  the registry puts side by side — describe the same thing: the bar above the 250
  Hz slider says how much energy there is at 250 Hz.
- **Thirty events a second, and only while the screen is open.** It isn't a
  contradiction with the position's four: the window knows how to interpolate that
  one, the bands it doesn't. Switched off, the callback doesn't write and the
  thread doesn't send.
- **`prefers-reduced-motion` doesn't switch it off: it slows it.** The bars stay
  true and are redrawn four times a second.

### Added — three holes in the skin format

- **`blurBehind` can be hooked to a part.** `PartAppearance` now has `filter` next
  to `clip`, read with `EffectTarget::Filter` — which already existed, already knew
  it ended up in `backdrop-filter`, and had no field referring to it: a skin that
  tried received a correct error on a road that didn't exist. And the **cost
  enters the budget**: `effects()` summed the backgrounds alone, so a ten-point
  blur — the whole budget — would have gone through in silence.
- **The dark frame at startup with a light skin is closed.** The window is born
  with `"visible": false` and the `pronto` command shows it, two frames after skin
  and theme are on the document. A safety net in Rust shows it anyway after two
  seconds: an invisible application would be a worse failure than the defect being
  removed.
- **The accent follows the cover art, and OKLCH decides the contrast.**
  `capabilities.dynamicAccent` was declared, `dynamic_tokens` compiled, and nobody
  extracted a color from it — because `--accent` is also a **text** color and a
  record's vivid tint doesn't guarantee 4.5:1. Now the tint is extracted in Rust
  from the thumbnail already on disk (`rymembra-app::tinta`: ten-degree buckets on
  hue, circular mean, black, white and grays discarded) and `rymembra-skin::dinamico`
  carries it into OKLCH, slides it **in lightness** in both directions starting
  from the cover's, and takes the first that holds the threshold on all the theme's
  surfaces *and* for the text that goes on top of it. Hue and chroma stay the
  record's; if no lightness passes, the answer is `null` and the skin's accent
  wins. Three things that matter more than the mechanics:
  - **The threshold is the same as `check_skin`'s** — same surfaces, same
    `CONTRASTO_MINIMO`. An accent written by the cover art passes exactly the tests
    of one written by hand: there aren't two definitions of «legible accent» in the
    same program.
  - **No canvas.** Reading the pixels in the window would have imposed an
    `Access-Control-Allow-Origin` on the `rymembra-cover` protocol, that is,
    widening for a decoration a contract kept narrow on purpose, and putting
    twenty-five thousand pixels on the interface thread at every track change.
  - **Only the family's four tokens are written**, with the alpha the skin had
    already declared, and only if the skin declares `dynamicAccent: true`. The text
    never follows the cover art, and a black-and-white record changes nothing. The
    switch in the Settings stops being disabled; on a skin that says no it stays
    blocked, with that reason on screen.

### Fixed — in this rewrite

- Reordering a playlist violated the `PRIMARY KEY (playlist_id, position)`
  constraint when the move went backwards, because SQLite checks the constraint on
  every statement and the order in which it touches the rows isn't documented. Now
  the order is rewritten in full instead of being moved in place.
- The missing-cover placeholder had no dimensions in the list rows or in the
  album header: the CSS pointed at a class (`.segnaposto`) no component emitted.
- The stock skin's `color.text.3` was `rgba(255,255,255,.38)` on `#09090d`,
  that is **3.47:1**, below the 4.5:1 threshold the crate itself declares. It's
  now `.46`, which gives 4.71:1. It's the color of durations and secondary
  metadata — almost every number in the list.
- Choosing a skin and previewing one with the mouse are **two asynchronous calls
  with no ordering between them** that end up in the same place: the text of a
  single `<style>`. When the pointer leaves a card, the preview that puts back the
  skin *active at that moment* goes out, and if that answer arrives after a choice
  just made, it rewrites the sheet with the previous skin — the list would say «in
  use» on the new one and the window would stay the old color. Now there's a round
  counter, and the last request sent wins: even when it's a preview, otherwise
  moving the mouse over the cards straight after choosing would show nothing at
  all. Found by reading, not on screen: the two roads cross only with a real
  pointer, and the autopilot the rest was tested with can't produce a
  `mouseenter`.
- Previewing a skin removed the cover art's accent and didn't put it back.
  `applicaSkin` clears it on purpose — an accent tailored to another skin's
  contrast is worth nothing — but previewing a skin with the mouse changes neither
  the track nor the theme nor the chosen skin, that is, none of the dependencies of
  the effect that writes it: passing over a card and leaving kept the skin's accent
  until the next track. Now the preview's **revocation** puts it back; during the
  preview it stays removed, because the core tailors the accent to the chosen
  skin's surfaces and what's on screen is the previewed one. Same road as the
  other, and the same note: verified by reading.
- The light theme declared in `capabilities` did not exist: `themes.light`
  overrode eight entries — the sidebar, the hairline and the six semantics — and
  left surfaces and text dark. Whoever chose it got a dark theme with the wrong
  semantics. It now declares all the tokens it must, and a test proves it by
  reading the contrasts instead of counting the keys.

### Fixed — the navigation, by trying it

Seven defects found by **using** the window, not by reading it. Three were
commands that lit up without doing anything; the others could only be seen on
screen.

- **`selection-bar` and `queue` weren't in the stock tree.** They were in the
  widget registry, in the parts registry and in the renderer, and `default_shell`
  didn't mount them: the bar's «Queue» button lit up and opened nothing, and
  choosing rows made the player **vanish** — it hides on purpose to make room for a
  bar nobody had mounted — with nothing in its place. A test now covers all nine
  variants of the tree.
- **The header and the body decided in two different orders which page you're
  looking at.** Opening an album from an artist's page showed its tracks under the
  artist's title — with no cover art and no «Play» — and the «‹ Artists» button led
  *forward*, into the album's page. The two case lists now have the same order, the
  button goes back where you came in and says so, and `Escape` closes one level at
  a time instead of two.
- **«Now playing» full screen left the third column open**: cover art, title,
  transport, rating and queue drawn twice side by side, with the full screen
  squashed into half a window. And its cover art was measured in `vh` — the whole
  window — instead of against the space it actually has, so on an 820-pixel window
  the title was cut off on the second line.
- **A click on a playlist from Settings did nothing**: the playlist lit up in the
  bar and the page stayed the settings one.
- **The «Accent follows the cover art» switch was local state nobody read.** The
  compiler listed the tokens that would follow the cover art (`dynamic_tokens`) and
  nobody, neither in the window nor in Rust, extracted a color from it. The
  function now really exists, and the switch commands it: see «three holes in the
  skin format» above.
- **The button that removes a row from a playlist wrapped**: `.riga` declared
  seven columns and relied on `grid-auto-columns` for the eighth, which is the
  property of implicit *column* tracks — with row flow the eighth child goes onto a
  new row, and the × appeared under its row.
- **The selection bar ended up under the third column**, «Close» included: the
  notification already had the rule that stops it earlier, this one didn't.

### Added — the whole Spotify account, by two roads

Up to here Spotify was imported **one link at a time**. What was missing was the
big gesture: bringing in all the playlists, saved tracks, albums, followed
artists and listening history without pasting thirty addresses by hand.

There are two roads because they're complementary, not alternative, and neither
of the two is enough:

- **OAuth consent** (`rymembra-spotify::account`) gives the ISRC — matching's step
  zero, which the keyless reader no longer receives — and can be repeated whenever
  you like. But since February 2026 an application in Development Mode requires the
  owner to have **Premium active**: if it lapses, it stops working and Spotify
  warns nobody. The screen says so **before** connecting.
- **The ZIP archive** Spotify sends on request (`rymembra-archivio`) asks nothing of
  anyone and carries **years** of history, where the API gives fifty rows. In
  exchange it arrives in two pieces weeks apart, and only one of them may be
  opened: what's missing stays empty and the preview says which half.

The pivot is that both produce the **same domain value** (`AccountSnapshot`), so
from there on the code is one: one plan, one confirmation, one transaction. The
window has a single screen, and doesn't know where what it's showing came from.

What follows from that:

- **`rymembra-oauth`**, extracted: PKCE, the loopback server and the keychain sat
  inside `rymembra-cloud` and knew about Google. Now they serve two masters and name
  neither.
- **The scopes are all read-only**, with a test forbidding their widening. Rymembra
  must not be able to touch anybody's account.
- **`play_history.source`** distinguishes imported listens from real ones, and it's
  what makes the import **undoable**: «forget the imported listens» is a targeted
  `DELETE` plus a recomputation, instead of a restore from backup — that is,
  instead of also losing everything done in the meantime.
- **`playlists.spotify_playlist_id`**: without it, renaming a playlist on Spotify
  would create a second one here at the next sync, because `PlaylistKey` is born
  from the name.
- The missing tracks end up in `spotify_wanted` and the yt-dlp queue starts by
  itself, as it already did for a single link.

Three defects only running it revealed:

- **The duration the archive never writes.** `SpotifyTrack.duration_ms` is always
  `None` in there — none of the four formats has a field for the duration — and
  `counts_as_play` without a duration falls back to the four-minute threshold: it
  would have discarded **every listen of every song shorter than four minutes**, in
  silence and under the label «too short». Now matching comes before the threshold,
  and the duration is given by the library. No unit test would have caught it: the
  hand-written snapshots all had it.
- **The declared total counts podcasts too, the tracks don't.** A playlist of fifty
  songs plus a podcast came out as «50 of 51» on every read, and `prepara_playlist`
  **refuses to replace** a playlist that arrived incomplete: that playlist would
  have become impossible to reimport, forever, because of a podcast.
- **Since March 2026 the response bodies too** have renamed `tracks` to `items` and
  `track` to `item`, and the guide declares it for playlists while staying silent
  about the other lists. Both names are read: getting the right one wrong imports
  zero tracks from a full account, **with no error at all**.

### Added — the controls that existed only as an explanation

Five things the core was already doing that couldn't be seen or changed from the
window. They weren't missing features: they were features **present and
unreachable**, which is worse, because the code that does them keeps running and
nobody can correct it if it's wrong.

- **The downloads folder can be chosen.** `download.folder` was read in
  `scarica.rs` and nobody wrote it: the yt-dlp queue always ended up in the first
  watched folder, and which one that was depended on the order they had been added
  in. The card shows where the tracks actually end up — the choice or the fallback,
  distinctly — and **warns** when the chosen folder sits outside the watched ones:
  files arrive there and don't appear in the library, which to the person looking
  is indistinguishable from a failed download.
- **ReplayGain can be switched off.** The engine has always applied it with the
  −18 LUFS reference; the switch was drawn disabled with its reason next to it. Now
  there is `player.replaygain`, and the default value is **on** — not out of
  preference but out of continuity: switching it off quietly in an update would
  change the volume for people who have the tags with nothing explaining it.
- **The listening history can be read.** `play_history` had been written since day
  one and the tab next to «Queue» was disabled. It was a small defect as long as
  that table contained only the listens made in here; after importing a Spotify
  account it contains years, and a screen that doesn't show them is the difference
  between having imported and not having done so. Every row also says **where it
  comes from**, which is the other half of `source`.
- **The return journey is visible.** `scarico:riconciliato` went out and nobody
  listened to it. It wasn't just a missing piece of news: that pass **closes** rows
  of `spotify_wanted` without going through the queue, so the panel went on showing
  tracks «waiting» that no longer existed.
- **A save to Drive has a bar.** `nuvola:avanzamento` was listened to only by the
  restore dialog: a «Save now» from the settings showed «Saving…» and nothing else,
  for tens of seconds.

### Added — `RYMEMBRA_DATI`, to try things without risking them

The environment variable replaces the application's data folder. It exists
because almost everything irreversible Rymembra does — reorganizing the files on
disk, importing a whole account, restoring a backup — can be read in a unit test
and can only be **judged** by watching it happen in a real window, on a library
that resembles somebody's. Without it, those two things are the same library: the
only one, the user's. With it, you copy the database into some folder and break
everything as well.

It's read in one place, at startup; the rest of the program sees a path and
nothing else, as before.

### Fixed — an absence written as an empty string

`nuvola.email`, `nuvola.file_id`, `nuvola.impronta` and `nuvola.client_id` were
«deleted» by writing `""` into them. An empty string and an absent row are two
different states, and every reader had to remember a
`.filter(|e| !e.is_empty())` so as not to show a nameless account in place of no
account. Now there is `settings::forget`, which removes the row — and there's the
reason that would be enough on its own: an identity the user asked to forget
shouldn't stay written in a file the backup copies away.

### Fixed — a lost audio device now says so, and can be reopened

It was the known defect of the previous phase: playback stopped and the window
went on saying it was playing. `Motore::dispositivo_perso()` and `causa_perdita()`
had existed since day one and **nobody read them**, so a vanished sound card — a
virtual device switching off, a USB headset unplugged — was indistinguishable from
a track that doesn't start.

Now the clock notices it on the edge, the window shows a band with the cause, and
there's a **Reopen** button that opens the new engine **before** throwing away the
old one, restoring volume, equalizer and normalization. It works in the case where
the engine never opened at all too: an application started with no sound card now
declares it instead of staying mute, and `riproduzione_stato` answers with a
stopped state and the reason instead of failing.

### Added — playlists from files, and playlists that write themselves

- **M3U, M3U8, PLS and XSPF**, reading and writing (`playlist_file.rs`, pure).
  BOM, CRLF, relative and absolute paths, `file://` with `%NN` sequences. The
  import matches first by path — exact, then by file name — and then falls back on
  the **same four-step ladder** as the Spotify import, so a playlist exported from
  another program finds its tracks even if the files have been moved. What it
  doesn't find it **lists**, with the path that was written there.
- **Smart playlists.** The `is_smart` and `rules` columns had been in the schema
  since day one and nobody wrote them. Now a set of rules on eleven fields —
  artist, album, genre, year, rating, favorite, plays, duration, added, last
  played, format — becomes **parameterized SQL**: never a string concatenation, and
  a test puts `'; DROP TABLE tracks; --` inside it to prove it. The preview is live
  while you write: you watch the count fall from 1421 to 5 as you type.

Three defects found by running things, not by reading the code:

- **`<trackList>` begins with `<track`.** Searching for the bare substring made
  the list's opening be taken for a track, whose block ended at the first real
  `</track>`: **the first track of every XSPF disappeared**, always, on perfectly
  valid files.
- Smart playlists said «0 tracks» in the sidebar: the count came from
  `playlist_tracks`, where there is no row for them.
- A condition just added was declared «doesn't hold up» before anything had been
  written into it. Incomplete rules are now neither sent nor saved.

### Added — scrobbling: ListenBrainz and Last.fm

Sending out what you listen to, with the **same rule** that counts everything
else: half the track or four minutes, whichever comes first, never under thirty
seconds. It isn't a convenience of reusing a function — it's that `play_count`,
the history and the scrobble must count the **same thing**, and a second measure
written here would be the defect `listen.rs` exists to correct, back in through
the service door.

- **`rymembra-scrobble`**, a new crate, doesn't see `rusqlite`. It isn't hygiene:
  the queue empties a thousand listens at a time, and if this crate could touch
  the connection the natural thing to write would be «read a row, send it, delete
  it» — that is, holding the library lock for the whole duration of the network,
  with playback stopped behind it.
- **A queue on disk** (`scrobble_queue`, migration 6). What doesn't go out
  because there's no network isn't lost and restarts by itself, even after a
  shutdown. The rows carry **the tags as they were then**, not a `track_id`:
  between the listen and the sending the track may have been deleted, moved or
  retagged, and what has to be sent is what was listened to then.
- **The two orphaned error codes find their callers.**
  `settings.lastfmNotConfigured` and `settings.lastfmNoPendingToken` sat in the
  catalog without a single caller: the second is precisely Last.fm's consent
  requested when the first leg was never done — because that consent is in two
  legs and in between there's a person coming back from the browser.
- **The history imported from Spotify can be sent to ListenBrainz in bulk**, and
  it's the circle closing: years of listening become your own history on a service
  that belongs to no platform. Only there, and it isn't a preference — Last.fm
  refuses old dates and has a daily ceiling.

Two things worth more than the sum of the lines they cost:

- **A rejected block is split instead of being thrown away.** ListenBrainz
  evaluates the whole document: a single listen with an impossible date makes it
  answer `400` to all thousand. Marking the block as failed would throw away nine
  hundred and ninety-nine good listens because of one, in silence and according to
  the rules. It halves until the culprit is left alone.
- **An ignored listen is a delivered listen.** If Last.fm answers «3 accepted, 2
  ignored», those two will never come back accepted — the date is what it is.
  Putting them back in the queue would mean resending them forever.

`rymembra-net` has learned a second header: ListenBrainz doesn't send `Retry-After`
but `X-RateLimit-Reset-In`, and without reading it a `429` would wait blindly for
thirty seconds when two were enough — multiplied by every block of a queue that
empties.

### Added — the settings can be searched, and taken away

Nine sections are past the point at which a thing is found by scrolling.

- **A search across the sections.** The index is written by hand and not derived
  from the page's text, because the page's text is that of the **open** section: an
  engine seeing a ninth of what is there would say «it isn't there» about things
  that are. Half the index is synonyms — nobody searches for «normalization», you
  search for «volume» or «replaygain».
- **The settings profile**: a JSON file with your own choices, to be reopened on
  another computer or after a reinstall. With the **plan** before applying, like
  every other irreversible thing here: `profilo_piano` is `profilo_importa` in a
  transaction that gets abandoned, so the list you read isn't a prediction, it's
  the result.
- **The shortcuts can be reassigned.** `tastiera.ts` was a `switch`: changing one
  meant recompiling, and showing them on screen meant rewriting them by hand in a
  second list that sooner or later drifts. Now the table the listener consults is
  the one the card draws. You press the key instead of writing its name, and `Esc`
  can't be assigned: it's the way out of every field and every dialog.
- **The theme has come back into the core.** It was in `localStorage` for a reason
  that was good when it was written — it's a window preference, not library data.
  In the meantime two readers of *all* the preferences have been born, the Drive
  backup and the profile, and a preference in `localStorage` ends up in neither:
  whoever restored a backup got the right skin and the wrong theme. It's now
  `ui.theme`, and the first opening after the update recovers the old choice and
  rewrites it inside.

Three decisions that are visible only if something goes wrong:

- **The profile carries a list of inclusions, not of exclusions.**
  `nuvola.dispositivo` must not travel: two computers with the same identifier
  ruin each other's backup, and you notice months later. Nor must `player.queue`,
  which contains identifiers of `tracks` rows — on another library they name
  different songs. The flip side of an inclusion list is that forgetting a key is
  silent, so the export **declares** which keys it left behind.
- **A profile from a future version is refused instead of being half read.**
  Reading the keys it recognizes seems generous and produces a half-configured
  machine, without saying which half.
- **A key assigned to two commands is declared, not refused.** The moment it
  happens is halfway through a move — for an instant both have it — and refusing
  the second assignment would force you to take the steps in the right order
  without saying so. In the meantime the first in the list wins, so there is no
  instant of unpredictable behavior.

### Known defects

- **Spotify's OAuth consent has never been tested against real Spotify.** It
  requires a registered client id and a person's hands on the consent screen, so it
  remains the only part of the account import that hasn't been through a real
  network. The other road — the ZIP archive — has, on a whole account.
- **The same goes for the two scrobbling services.** The document that gets sent,
  Last.fm's signature, the reading of the responses and the fate of every row in
  the queue are tested; the first `200` from `api.listenbrainz.org` requires
  somebody's token.
- **An imported profile is only half visible immediately.** Theme, skin and
  shortcuts change while you watch; volume, equalizer and normalization are read by
  the audio engine when it opens, and stay as they were until a restart. The card
  writes this down instead of leaving it to be discovered.
- One thing the core can do and the IPC doesn't expose: the lyrics in
  `tracks.lyrics`. Its control is drawn **disabled, with the reason on screen**,
  instead of being omitted or — worse — faked. The spectrum's bands, volume
  normalization and the listening history were the other three entries in this list
  and are no longer.
- **The dynamic accent moves the tokens, not the colors rewritten in full.** The
  family's four entries and everything the compiler turned into `var(--accent)`
  follow the cover art; a skin that had repeated the same color **literally**
  somewhere else — a border, a shadow — would be left behind, and the window would
  be half one color and half the other. There's no way of noticing it on your own:
  two identical colors in the document don't declare themselves to be the same
  color. The two stock skins don't do it.
- **A queue started from a paginated list is as long as the pages downloaded.**
  «The queue is the list you're looking at» remains the rule, but that list now
  grows as you scroll: starting from the first track of a two-hundred-and-fifty
  library queues two hundred, and after scrolling to the end, all of them. It hides
  nothing that could have been seen — the ceiling used to be two hundred and that
  was that — but it's a difference worth stating.

### Added — in the previous rewrite (TypeScript/Electron)

What follows belongs to the old tree. It stays here because the Rust core
inherits its decisions, not its code.

- **Error core**: an `AppError` as a serializable record, with a single catalog of
  domain, severity, retryability and i18n key. It crosses the IPC and the network
  without loss, in place of the ten subclasses that in the old tree died at the
  first hop.
- **Typed IPC contract**, structured logger, supervisor, and a resilience layer
  (retry, timeout, circuit breaker, rate limiter).
- **Database layer**: an abstract driver, a migration chain unified from the two
  divergent ones, opening with diagnosis, parity proved rather than agreed.
- **Playback**: explicit state, engine errors translated into codes, recovery.
- **`.ryskin` skin format**: a skin is data, not CSS. Token registry, parametric
  effects with a declared cost, parts registry, compiler, and a package format
  with the guards for an untrusted archive (path traversal, zip bomb, lied-about
  type).
- **Library of installed skins**, with an injected filesystem so it runs both on
  `node:fs` and on Android's Storage Access Framework.
- **Skin transport**: routes, execution of an alignment plan, and the two ends over
  HTTP. Tested on a real port, with two libraries aligning in both directions.
- **Skin Studio logic**: draft and contrast check.
- **Release infrastructure**: electron-builder configuration, CI and release
  workflows, a guard on version alignment.
- **Complete scanning**: from disk to a queryable library. Writing in batches, each
  in its own transaction — an interrupted scan leaves a correct and incomplete
  library, which the next pass finishes, instead of leaving nothing. Aggregates
  rebuilt from the tracks, FTS5 search with the operators quoted. Measured on the
  real library: 1421 tracks in 19.5 s the first time, 0.1 s the second.
- **A track that moves is not a new track**: disappearances are paired with new
  files by track key, and the row is updated instead of being deleted and
  recreated. Without that, reorganizing the library — the feature added shortly
  before — would zero the play counts, favorites and ratings of every track, and
  remove them from every playlist.
- **Statistics merging** (`rymembra-domain::merge`): commutative and idempotent, with
  every rule chosen in the direction that doesn't destroy — a count goes up and not
  down, a zero doesn't erase a rating, a favorite removed isn't put back by the
  other device. The importer needs it and device-to-device sync will need it
  identically.
- **Importer from the old database**: it brings play counts, ratings, favorites,
  history, playlists and tombstones — the only things a scan cannot rebuild. The
  old database is opened read-only and isn't touched. On the real library: 261
  tracks found again out of 297, 409 listens, 82 history rows, the automatic
  playlist with its rules.

### Fixed

Defects found in the old tree and not carried into the new one:

- `classifyDownloadFailure` had opposite defaults on desktop (`permanent`) and
  mobile (`transient`) for the same failure.
- Eight orphaned i18n keys, from an error table duplicated in three places.
- ExoPlayer's error code was discarded; Howler showed «2» in the UI.
- `AppError.from` looked for the errno only at the top of the value it received:
  `fetch` reports a connection refusal as `TypeError: fetch failed` with
  `ECONNREFUSED` one link below, and the LAN transport's commonest case lost its
  domain and its retryability.

## [1.0.0] — 2026-07-17

Published from the old tree, which remains in `legacy/Aeter/` as a read-only
reference; the installer is `legacy/Aeter/release/Rymembra Setup 1.0.0.exe`. The
changes before this line have not been reconstructed: the history is in the old
tree's git log.
