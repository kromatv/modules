<div align="center">

<br/>

<picture>
<source media="(prefers-color-scheme: dark)" srcset="docs/readme/kroma-lockup-ivory.svg">
<img src="docs/readme/kroma-lockup-ink.svg" alt="KROMA" width="300">
</picture>

<h3>Modules: add only what you need</h3>

<p>
KROMA alone plays your films and series and keeps them in order. Each module adds one
thing to it: subtitles, a VPN, an import from Plex. You add it in one click, and
remove it just as easily.
</p>

<p>
<a href="https://modules.kroma.tv">Catalog</a> ·
<a href="#every-module">Every module</a> ·
<a href="#work-on-a-module">Work on a module</a> ·
<a href="CONTRIBUTING.md">Contributing</a> ·
<a href="https://github.com/kromatv/kroma">KROMA</a>
</p>

<img src="docs/readme/wall.webp" alt="The icons of the KROMA modules on a wall of light. One place is empty, and a Kromie brings the missing module on its head while four others cheer" width="100%">

<br/>
<br/>

[![License: AGPL-3.0](https://img.shields.io/badge/License-AGPL--3.0-F4B642.svg?style=flat-square&labelColor=0A0A0C)](LICENSE) [![SDK](https://img.shields.io/npm/v/@kromatv/sdk?style=flat-square&label=SDK&color=F4B642&labelColor=0A0A0C)](https://www.npmjs.com/package/@kromatv/sdk)

</div>

> [!NOTE]
> The modules move here with KROMA 0.1.41. Until it is out, they are still
> released from [kromatv/kroma](https://github.com/kromatv/kroma/tree/main/modules),
> and a pull request for one goes there.

There is nothing to download from this page. In KROMA, open **Admin** > **Modules**,
and choose.

## What they change at home

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/readme/find.webp" alt="Film posters slide along a thread of light into a NAS, between two Kromies" width="100%">
<br/>
<b>Ask for a film, and it arrives</b><br/>
Someone requests a title. Acquisition searches your indexers, picks the best release and gives it to Downloads. When it is done, the film is in the library.
</td>
<td width="50%" valign="top">
<img src="docs/readme/tunnel.webp" alt="Two Kromies in dark glasses walk through a tunnel of coloured rings, one with a torrent on its head" width="100%">
<br/>
<b>Torrents go through a VPN</b><br/>
Your torrent traffic takes a WireGuard tunnel, from the provider you like. The module checks live that nothing leaks outside it.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/readme/boxes.webp" alt="Three Kromies look out of three moving boxes, marked Plex, Jellyfin and Emby" width="100%">
<br/>
<b>Move in from another server</b><br/>
Your libraries, your people and what each of them watched come over from Plex, Jellyfin or Emby. The old server is only read, so it stays as it was.
</td>
<td valign="top">
<img src="docs/readme/captions.webp" alt="A Kromie with headphones next to a television. A sound wave runs under the film, and its words are written on the picture" width="100%">
<br/>
<b>Subtitles for a film that has none</b><br/>
Whisper listens to the soundtrack and writes what is said. It runs on your server, so nothing is sent anywhere.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/readme/taste.webp" alt="A Kromie with a crown under film posters, tied to each other by threads of light" width="100%">
<br/>
<b>Suggestions to your taste</b><br/>
Embeddings works out what each title is about. It suggests what suits each person, and finds a film from a description of its story.
</td>
<td valign="top">
<img src="docs/readme/lamps.webp" alt="Two Kromies before a film on television, between two lamps turned low" width="100%">
<br/>
<b>The room follows the film</b><br/>
Lights dims the Philips Hue lamps of the room when a title starts, and tells Home Assistant when it pauses, reaches its credits or ends.
</td>
</tr>
</table>

## Every module

### Find and download

| Module | What it does |
| --- | --- |
| <img src="docs/readme/icons/acquisition.webp" alt="" width="44" align="absmiddle"> [Acquisition](modules/tv.kroma.acquisition) | Finds what people ask for, downloads it and adds it to the library |
| <img src="docs/readme/icons/torrents.webp" alt="" width="44" align="absmiddle"> [Downloads](modules/tv.kroma.torrents) | The download queue, with its own torrent client |
| <img src="docs/readme/icons/indexer.webp" alt="" width="44" align="absmiddle"> [Indexers](modules/tv.kroma.indexer) | Searches trackers, from a catalog the community keeps up to date |
| <img src="docs/readme/icons/torznab.webp" alt="" width="44" align="absmiddle"> [Torznab&nbsp;indexers](modules/tv.kroma.torznab) | Searches through the Jackett, Prowlarr or other Torznab service you run |
| <img src="docs/readme/icons/engine.qbittorrent.webp" alt="" width="44" align="absmiddle"> [qBittorrent](modules/tv.kroma.engine.qbittorrent) | Downloads torrents with your qBittorrent |
| <img src="docs/readme/icons/engine.transmission.webp" alt="" width="44" align="absmiddle"> [Transmission](modules/tv.kroma.engine.transmission) | Downloads torrents with your Transmission |
| <img src="docs/readme/icons/engine.sabnzbd.webp" alt="" width="44" align="absmiddle"> [SABnzbd](modules/tv.kroma.engine.sabnzbd) | Downloads from Usenet with your SABnzbd |
| <img src="docs/readme/icons/engine.nzbget.webp" alt="" width="44" align="absmiddle"> [NZBGet](modules/tv.kroma.engine.nzbget) | Downloads from Usenet with your NZBGet |
| <img src="docs/readme/icons/scene.webp" alt="" width="44" align="absmiddle"> [Release&nbsp;parser](modules/tv.kroma.scene) | Reads release names and scores them for the modules above |
| <img src="docs/readme/icons/vpn.webp" alt="" width="44" align="absmiddle"> [VPN](modules/tv.kroma.vpn) | Sends the torrent traffic through WireGuard |

### Bring your household over

| Module | What it does |
| --- | --- |
| <img src="docs/readme/icons/import.plex.webp" alt="" width="44" align="absmiddle"> [Plex&nbsp;import](modules/tv.kroma.import.plex) | Brings libraries, users, what each person watched and where they stopped |
| <img src="docs/readme/icons/import.jellyfin.webp" alt="" width="44" align="absmiddle"> [Jellyfin&nbsp;import](modules/tv.kroma.import.jellyfin) | The same, from a Jellyfin server |
| <img src="docs/readme/icons/import.emby.webp" alt="" width="44" align="absmiddle"> [Emby&nbsp;import](modules/tv.kroma.import.emby) | The same, from an Emby server |

### Watch

| Module | What it does |
| --- | --- |
| <img src="docs/readme/icons/whisper.webp" alt="" width="44" align="absmiddle"> [Whisper&nbsp;transcription](modules/tv.kroma.whisper) | Writes subtitles from the soundtrack |
| <img src="docs/readme/icons/vector.webp" alt="" width="44" align="absmiddle"> [Embeddings](modules/tv.kroma.vector) | Suggestions to your taste, and search by description |
| <img src="docs/readme/icons/trailers.webp" alt="" width="44" align="absmiddle"> [Trailers](modules/tv.kroma.trailers) | Plays trailers in the KROMA player |
| <img src="docs/readme/icons/lights.webp" alt="" width="44" align="absmiddle"> [Lights](modules/tv.kroma.lights) | Dims the lights of the room when something plays |
| <img src="docs/readme/icons/cleanup.webp" alt="" width="44" align="absmiddle"> [Cleanup](modules/tv.kroma.cleanup) | Lists what everyone has finished watching, for you to remove |

### At home and away

| Module | What it does |
| --- | --- |
| <img src="docs/readme/icons/remote.webp" alt="" width="44" align="absmiddle"> [Remote&nbsp;access](modules/tv.kroma.remote) | One public address for the server |
| <img src="docs/readme/icons/roku.webp" alt="" width="44" align="absmiddle"> [Roku](modules/tv.kroma.roku) | Puts the KROMA channel on the Roku devices of your network |
| <img src="docs/readme/icons/mdns.webp" alt="" width="44" align="absmiddle"> [mDNS&nbsp;discovery](modules/tv.kroma.mdns) | Televisions, phones and computers at home find the server on their own |

## A module only gets what it asks for

Each one runs inside the server as a WebAssembly component. Its `module.json` lists
what it needs, such as a network address, a folder or a setting. KROMA shows you that
list before you install, and refuses the module anything else.
[Module security](https://github.com/kromatv/kroma/blob/main/docs/module-security.md)
explains how.

## Work on a module

<p><img src="docs/readme/own.webp" alt="A laptop with the code of the Trailers module, and its icon taken apart in three layers, with three Kromies around them" width="100%"></p>

You need [Bun](https://bun.sh) and [Rust](https://rustup.rs). Everything else
comes from one package, [`@kromatv/sdk`](https://www.npmjs.com/package/@kromatv/sdk).

```bash
git clone https://github.com/kromatv/modules && cd modules
bun install
bun run dev modules/tv.kroma.vpn
```

`dev` starts a KROMA server of its own when none is running, installs the module
on it, and builds it again each time you save.

| To do | Guide |
| --- | --- |
| Change a module of this repository | [CONTRIBUTING.md](CONTRIBUTING.md) |
| Write your own, in a repository of your own | [Write your first module](https://github.com/kromatv/kroma/blob/main/docs/modules/first-module.md) |
| Let other people install yours | [A Git repository as a registry](https://github.com/kromatv/kroma/blob/main/docs/setup/git-registry.md) |
| Report a security problem | [SECURITY.md](SECURITY.md) |

## Credits

The films in these pictures are open films by
[Blender Studio](https://studio.blender.org/films/), shared under
[Creative Commons Attribution](https://creativecommons.org/licenses/by/4.0/):
Big Buck Bunny, Charge, Cosmos Laundromat, Sintel, Spring, Sprite Fright, Tears of
Steel and Wing It! The pictures are rendered in Blender too. The characters are the
Kromies, and [this is how we made them](https://kroma.tv/blog/how-we-made-the-kromies).

## License

<div align="center">

[AGPL-3.0-or-later](LICENSE) © 2026 [KROMA](https://github.com/kromatv)

</div>
