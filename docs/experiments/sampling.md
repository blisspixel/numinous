# Sampling

Two curves can share a sample list. `sin(x)` and `sin(9*x)` over one full
turn agree at nine equally spaced points, and they disagree between those
points. There is no score or required order.

From a packaged install, open a capsule by id: `same-song`.
`plot_expression` with `list_experiments` true and `family` `sampling`
lists it. `open_creation` accepts that id.

Sing the capsule, which keeps this window. Nine notes share every pitch.
The ordinary melody is 32 notes, and that count already separates the
curves. Seventeen notes put the fourth note between two of the nine ticks.

```text
numinous open-studio same-song
numinous sing same-song --notes 9 --out same-nine.wav
numinous sing same-song --notes 17 --out same-seventeen.wav
```

WAV mixes both graphs, so a shared note is one pitch and the probe is two.
MIDI keeps the first curve. The note list on `sing_expression` is the same
mapping with the sound left unread.

| Creation | Try this |
| --- | --- |
| [Same song twice](same-song.num) | Sing nine notes: both curves share every one. Then sing seventeen. Which curve is the fourth note? |

The trial does not gate play. Type `sin(x) & sin(9*x)` over `[0, 2*pi]`
to make your own.

<details>
<summary>The mathematics</summary>

The nine points are `k*pi/4` for `k` from 0 through 8. At each of them
`sin(9x)` equals `sin(x)`, because `9*k*pi/4` is `k*pi/4` plus `2*k*pi`.
That is a property of the sample list. The formulas remain different
functions.

Eight equal steps across one full turn can rebuild a curve that completes
fewer than four cycles in that window. `sin(x)` completes one cycle.
`sin(9*x)` completes nine, and it lands on the same nine numbers. The
bandwidth assumption is what would pick one curve. The samples alone do
not.

Shannon's account of a band-limited signal rebuilt from its samples is
"Communication in the Presence of Noise," Proceedings of the IRE, vol. 37,
no. 1, January 1949, pp. 10-21,
<https://doi.org/10.1109/JRPROC.1949.232969>.

Seventeen notes sample `k*2*pi/16`. Index 3 is `3*pi/8`. There `sin(x)` is
positive and `sin(9*x)` is its negative, the same size. On this grid both
curves already run from -1 to 1, so each voice keeps its own height map
and the opposite signs stay opposite pitches. The first voice is `sin(x)`.

</details>
