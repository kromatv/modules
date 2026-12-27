# KROMA modules

The official modules of [KROMA](https://github.com/kromatv/kroma), the media
server you host yourself. KROMA alone plays and organises your library. Each
module adds one thing to it: downloads, a VPN, an import from Plex, trailers.

To use them, open **Admin** > **Modules** in KROMA, or look at
[modules.kroma.tv](https://modules.kroma.tv). There is nothing to download here.

> The modules move here with KROMA 0.1.41. Until it is out, they are still
> released from [kromatv/kroma](https://github.com/kromatv/kroma/tree/main/modules),
> and a pull request for one goes there.

## The modules

| Module | What it does |
|---|---|
| [Acquisition](modules/tv.kroma.acquisition) | Finds the films and series people ask for, downloads them and adds them to the library |
| [Downloads](modules/tv.kroma.torrents) | The download queue, with its own torrent client |
| [Indexers](modules/tv.kroma.indexer), [Torznab indexers](modules/tv.kroma.torznab) | Search trackers, or the services that already do |
| [qBittorrent](modules/tv.kroma.engine.qbittorrent), [Transmission](modules/tv.kroma.engine.transmission), [SABnzbd](modules/tv.kroma.engine.sabnzbd), [NZBGet](modules/tv.kroma.engine.nzbget) | Download with the client you already run |
| [Release parser](modules/tv.kroma.scene) | Reads release names and scores them for the modules above |
| [VPN](modules/tv.kroma.vpn) | Sends the torrent traffic through WireGuard |
| [Remote access](modules/tv.kroma.remote) | One public address for the server |
| [Plex](modules/tv.kroma.import.plex), [Jellyfin](modules/tv.kroma.import.jellyfin), [Emby](modules/tv.kroma.import.emby) import | Bring a household over, with what each person watched |
| [Cleanup](modules/tv.kroma.cleanup) | Lists what everyone has finished watching |
| [Embeddings](modules/tv.kroma.vector) | Suggestions to your taste, and search by description |
| [Whisper transcription](modules/tv.kroma.whisper) | Writes subtitles from the soundtrack |
| [Trailers](modules/tv.kroma.trailers) | Plays trailers in the KROMA player |
| [Lights](modules/tv.kroma.lights) | Dims the lights of the room when something plays |
| [Roku](modules/tv.kroma.roku), [mDNS discovery](modules/tv.kroma.mdns) | Devices on the home network |

## Work on a module

You need [Bun](https://bun.sh) and [Rust](https://rustup.rs). Everything else
comes from one package, [`@kromatv/sdk`](https://www.npmjs.com/package/@kromatv/sdk).

```bash
git clone https://github.com/kromatv/modules && cd modules
bun install
bun run dev modules/tv.kroma.vpn
```

`dev` starts a KROMA server of its own when none is running, installs the module
on it, and builds it again each time you save. [CONTRIBUTING.md](CONTRIBUTING.md)
says how to test a change and send it.

Write your own module in a repository of your own: see
[Write your first module](https://github.com/kromatv/kroma/blob/main/docs/modules/first-module.md).

## License

[AGPL-3.0-or-later](LICENSE)
