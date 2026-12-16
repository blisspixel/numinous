# Radio assets

Music is core to Numinous. The source tree ships the programmatic engine and the
recorded station soundtrack. Nick Seal made the music specifically for Numinous,
and it is part of the game experience.

## Pack contents

The repository contains 42 high-quality V0 MP3 recordings across three stations:

- 14 `trance` tracks for NUMINA FM;
- 14 `chill` tracks for THE ATTRACTOR;
- 14 `arcade` tracks for EIGHT BIT SUNRISE.

The compressed recordings total 268,973,810 bytes and 151.4 minutes. Filenames match the
station identifiers in `crates/core/src/radio.rs` and the cache discovery rules
in `faces/app/src/radio_cache.rs`.

## License

The recordings are made available under the
[Creative Commons CC0 1.0 Universal public-domain dedication](https://creativecommons.org/publicdomain/zero/1.0/).
To the fullest extent permitted by law, the project rights holder waives
copyright and related rights in these recordings worldwide. No attribution is
required.

## Playback and offline local import

By default (when `NUMINOUS_RADIO` is unset), the app discovers both the bundled
`assets/radio` (or `<bin>/radio`) soundtrack and the local user import folder
(`~/.numinous-radio`). Imported WAV tracks join their station's rotation right
beside the 42 bundled CC0 MP3 tracks without hiding or replacing the bundled
soundtrack (for example, `chill-001.wav` in `~/.numinous-radio` plays alongside
`chill-001.mp3` through `chill-014.mp3` on THE ATTRACTOR). In the app, press Y
to tune through the stations.

Setting `NUMINOUS_RADIO` acts as an explicit single-directory override,
restricting discovery to only that directory for isolated custom packs or tests.

To render a local track offline and add any cleared 16-bit integer PCM WAV
without ElevenLabs or any network access:

```text
numinous tune --seed 42 --bars 4 --out seed42.wav
numinous radio import <station> <path.wav> [--dir <radio-dir>]
```

The import command validates the regular non-symlink file against the shared
core bounds (`<= 64 MiB`, mono or stereo 16-bit PCM, `<= 480 s`, `<= 384 kHz`),
prints its SHA-256 digest, and publishes it atomically as the next numbered
station WAV in `--dir`, `NUMINOUS_RADIO`, or `~/.numinous-radio`. When imported
into the default `~/.numinous-radio` directory with `NUMINOUS_RADIO` unset, the
track joins the station rotation automatically on the next open of
`numinous-app`. Run `numinous radio` to view both bundled and imported track
counts per station. See [MUSIC.md](MUSIC.md) for the offline soundtrack proof
and two-cycle no-Pro trial classification.
