# Equalizer APO for Mac

> Equalizer APO is Windows only. Mac apps that read its config.txt or ParametricEQ.txt, which lines EQ imports, what it skips, and a worked example.

Source: https://dylenq.github.io/macos-parametric-eq/equalizer-apo-for-mac/

Equalizer APO only runs on Windows, and there is no Mac version. You can still use your filters: EQ, a free Mac equalizer for macOS 14.2 or later, imports the `Preamp` and `Filter` lines of a `config.txt` or `ParametricEQ.txt` and applies them to all system audio.

Updated 24 December 2026 · Applies to EQ 0.7.3

If your file uses `Include`, `Channel`, `GraphicEQ`, convolution or more than 16 filters, use a different app from the table below. EQ reads only part of the [Equalizer APO configuration language](https://sourceforge.net/p/equalizerapo/wiki/Configuration%20reference/).

## Which Mac app, by what is in your file

| Your file or need | App to try | Notes |
| --- | --- | --- |
| `Preamp` and peak, shelf or pass filters, 16 or fewer | [EQ](https://dylenq.github.io/macos-parametric-eq/) | macOS 14.2 or later. Also has a graphic mode and keeps a curve per output. |
| `Include`, per-channel filters, `Device`, `If`, `GraphicEQ` or convolution | [APOMac](https://github.com/mkroplewski/APOMac) | macOS 15 or later. Runs most of the language, but not VST plugins or loudness correction. The 0.2.0 build is not notarized. |
| `Include`, `Channel`, `GraphicEQ` or convolution, and your Mac is on macOS 14.2 or later but older than 15 | [eqx](https://github.com/lazykern/eqx/blob/HEAD/docs/reference.md) | You build it from source, and its authors call it unstable. `Device` and `If` are ignored with a report. `GraphicEQ` is approximated with peak filters. |
| More than 16 filters, or you want an unusable line named | [MacEQ](https://github.com/jatinindia/MacEQ) | macOS 14.4 or later. 12 filter types, no band limit. Refuses `Include`, one-ear `Channel` sections and `GraphicEQ`, naming the line. Not notarized. |
| A headphone profile plus volume for each app | [FineTune](https://github.com/ronitsingh10/FineTune/blob/main/guide/autoeq.md) | macOS 15 or later. Imports up to 10 peak and shelf filters per device. |

All of these are free. The notes on other apps come from their documentation, release notes and, for MacEQ, its importer source, read on 24 December 2026. They were not run or tested for this page.

## Bring your file to a Mac

1. **Copy the file.** Equalizer APO's `config.txt` is normally in `C:\Program Files\EqualizerAPO\config`. Copy it, or the `.txt` file with your filters, to the Mac.
2. **Follow any `Include` lines.** EQ does not open included files. Paste the `Preamp` and `Filter` lines you want into one `.txt` file.
3. **Select your output.** Make the headphones or speakers the filters are meant for the current Mac output. EQ keeps a curve for each output.
4. **Import.** Choose **Presets › Import…** in EQ, or drop the `.txt` file on the window.
5. **Read the message.** It names the new preset and says how many filters were skipped. It does not mention other ignored lines.

The preset takes the file name, minus a trailing `ParametricEQ`. Importing switches EQ to parametric mode, replaces the bands and preamp, and sets bass and treble to 0. Balance and graphic sliders are kept. It never replaces a preset you already have.

Installing EQ: [download it](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip), unzip, move it to Applications and open it. It is not notarized, so the first launch needs **Open Anyway** under System Settings › Privacy & Security. Then allow system audio capture. No audio driver is installed.

## What EQ imports

| In the file | What EQ does |
| --- | --- |
| `Preamp: -6 dB` | Applies it. Several preamp lines add up, limited to ±24 dB. |
| `PK`, `PEQ` | Peak filter. |
| `LS`, `LSC`, `LSQ` | Low shelf. |
| `HS`, `HSC`, `HSQ` | High shelf. |
| `LP`, `LPQ` | Low pass. |
| `HP`, `HPQ` | High pass. |
| `Q` or `BW Oct` | Sets the width. `Q` wins if both are present. With neither, Q is 0.707. |
| `ON`, `OFF` | An `OFF` filter arrives disabled and still uses one of the 16 places. |
| File encoding and size | UTF-8, or UTF-16 with a byte order mark. Files over 1 MiB are refused. |

Values outside EQ's range are moved to the nearest limit without a message: 20 Hz to 20 kHz, ±24 dB gain, Q 0.1 to 18.

## What is skipped and counted

These appear in the "filters skipped" number:

- Other filter types, such as `NO` (notch), `BP`, `AP`, `IIR`, `Modal` and `None`.
- A peak or shelf with no `Gain`.
- A filter with no readable `Fc`.
- Every usable filter after the 16th.

## What is ignored without a message

`Include`, `Device`, `Channel`, `Stage`, `If` / `Else`, `Copy`, `Delay`, `Convolution`, `GraphicEQ`, `Eval`, `VSTPlugin`, `LoudnessCorrection` and `# comment` lines. Search your file for these before importing.

**Per-channel and per-device files need editing.** EQ drops the `Channel`, `Device` and `If` lines but still reads the filters under them. Left and right filters are both applied to both ears, and their preamps add: -3 dB for each side becomes -6 dB. Filters for several devices or branches stack. Delete the sections you do not want.

A file with no `Preamp` or `Filter` lines at all, such as one with only `Include` or `GraphicEQ`, gives "No Equalizer APO filters found in that file".

## Check these before importing

- **Decimal commas work.** EQ reads `Gain -2,5 dB` as -2.5 dB, as Equalizer APO does. Units may touch the number, as in `1000Hz` or `3dB`. Both need EQ 0.7.3 or later. Older versions skip those filters, or drop the preamp or Q without a message.
- **Look at frequencies with a thousands separator.** EQ reads `Fc 1.000 Hz` and `Fc 1,000 Hz` as 1000 Hz, the way Room EQ Wizard writes them. A frequency written `1 000 Hz` with an ordinary space, `1'000 Hz` or `1 kHz` is skipped and counted. Write `1000 Hz`.
- **Compare shelves by ear.** EQ treats `Fc` as the middle of a shelf. Equalizer APO treats it as a corner frequency for `LS` and `HS` (without the C) when a Q or slope is given, so those can sound different. A shelf with no Q also differs a little.
- **Slopes are ignored.** In `LS 6dB` or `LSC 12 dB`, the slope is dropped and Q becomes 0.707 unless the line has a `Q`.

## Worked example

Save this as `config.txt` and import it:

```
# Desk headphones
Device: Speakers
Preamp: -6 dB
Include: extra.txt
Filter 1: ON LSC Fc 105 Hz Gain 5.5 dB Q 0.70
Filter 2: ON PK Fc 200 Hz Gain -2.5 dB Q 1.4
Filter 3: ON PK Fc 3000 Hz Gain 3 dB BW Oct 0.5
Filter 4: ON NO Fc 60 Hz
Filter 5: OFF PK Fc 6000 Hz Gain -4 dB Q 4
Filter 6: ON HSC Fc 10000 Hz Gain -2 dB Q 0.70
Filter 7: ON None
GraphicEQ: 20 0; 1000 0
```

EQ reports **Imported “config”, 2 filters skipped**. The preamp is -6 dB, with these five bands:

| Band | Frequency | Gain | Q | State |
| --- | --- | --- | --- | --- |
| Low shelf | 105 Hz | +5.5 dB | 0.70 | On |
| Peak | 200 Hz | -2.5 dB | 1.4 | On |
| Peak | 3000 Hz | +3 dB | 2.87 (from 0.5 octave) | On |
| Peak | 6000 Hz | -4 dB | 4 | Off |
| High shelf | 10 kHz | -2 dB | 0.70 | On |

The two skipped filters are the notch and `None`. The comment, `Device`, `Include` and `GraphicEQ` lines are ignored without a message.

## What Equalizer APO does that EQ cannot

- Different filters for the left and right channels.
- Several device sections, included files and conditions in one configuration.
- Convolution, `GraphicEQ` files and VST plugins.
- Delay, and copying or mixing channels.
- Notch, band-pass, all-pass and custom IIR filters.
- More than 16 filters.
- Processing a microphone or other capture device.

EQ has its own graphic mode with 5, 10, 15 or 31 sliders, but it does not load them from `GraphicEQ` lines. It also has no export to Equalizer APO format, so keep your original file.

## When EQ is not the right choice

- Your Mac runs something older than macOS 14.2.
- You need a notarized app. EQ is not notarized.
- You depend on anything in the list above.

EQ is developed on Apple silicon. The download includes an Intel build, which has not been tested.

## Frequently asked questions

### Is there an official Equalizer APO for Mac?

No. The Equalizer APO project is for Windows. Mac apps that read its file format are separate projects.

### Is there Peace for Mac?

No. Peace is a Windows interface for Equalizer APO and needs Equalizer APO installed. On a Mac, use an equalizer with its own interface and import your filters.

### Can I use my Equalizer APO config.txt on a Mac?

Yes, in part or in full depending on the app. EQ imports the Preamp and Filter lines, up to 16 filters. For Include, per-channel filters, GraphicEQ or convolution, use an app that supports them, such as APOMac.

### Can I import REW filters?

Yes, if the exported text file has Equalizer APO style Filter lines. EQ counts empty None slots as skipped, but they use none of the 16 places. Frequencies written with a thousands separator, such as 1,000 Hz, are read correctly from EQ 0.7.3.

### Does AutoEq GraphicEQ.txt work?

Not in EQ. Download the EqualizerAPO ParametricEq file (ParametricEQ.txt) for your headphones instead.

### Do I need BlackHole or another virtual audio driver?

Not with EQ. It uses the Core Audio process tap built into macOS 14.2 and later.

Free, open source, no account. macOS 14.2 or later.

[Download EQ for macOS](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip)

Version 0.7.3 · universal build, developed on Apple silicon · [Source on GitHub](https://github.com/dylenq/macos-parametric-eq)

## More from EQ

- [Use an AutoEq headphone profile on a Mac](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/)
- [Compare Mac equalizers](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/)
- [A Mac equalizer without BlackHole](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/)
- [Equalize headphones and AirPods](https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/)
