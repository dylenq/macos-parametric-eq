# A headphone equalizer for Mac, for every output

> Tune headphones, AirPods or speakers on a Mac with a free system-wide parametric equalizer. Per-output curves, AutoEq import, bass boost, no driver.

Source: https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/

Set your headphones up once and let the Mac remember. EQ keeps a separate equalizer curve for each output device and switches to it when you do.

Updated 21 November 2026 · Applies to EQ 0.6.0

## What it does for headphones

EQ equalizes what plays on your current output device, so it works the same whether that is the built-in speakers, wired headphones or a headset. It is not tied to a particular headphone brand. If macOS lists a device as an output, EQ can equalize what plays on it.

The common jobs:

- **Correct a known frequency response.** Import an [AutoEq correction](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/) for your model, or any Equalizer APO `ParametricEQ.txt` file.
- **Add or reduce bass.** Use the bass control (a shelf at 100 Hz, ±12 dB), the built-in Bass preset, or a low-shelf band of your own.
- **Tame harsh treble.** Use the treble control (a shelf at 10 kHz, ±12 dB), or pull down a single peak band where it bothers you. The [frequency sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/) helps you find it.
- **Fix a lopsided fit.** The balance control turns one side down.
- **Make speech clearer.** Start from the built-in Vocal preset and adjust.

## One curve per output

Speakers and headphones almost never want the same curve. EQ remembers each output's settings and brings them back when you switch to it, so plugging in your headphones does not leave you with the speaker curve. Switching outputs keeps the EQ running. You can turn this off under Equalizer if you prefer a single curve everywhere.

![EQ playing a frequency sweep at 5.2 kHz, with peaks marked at 180 Hz, 2.8 kHz and 7.4 kHz and a narrow cut placed on the 2.8 kHz mark](https://dylenq.github.io/macos-parametric-eq/screenshot-sweep-light.png)

## AirPods and other Bluetooth headphones

EQ is not specific to AirPods or any other headphone model, and this page makes no promise about particular Bluetooth devices. What EQ does is behaviour at the output: it equalizes what plays on the output macOS is using, and keeps running when you switch outputs. If your AirPods or headset appear as the current output, the EQ applies to them like any other device. EQ is a general-purpose equalizer that covers every output rather than one product.

## Protect your ears and your sound

- Boosting makes things louder, and loud boosts can clip. EQ shows the headroom in the top bar and offers a preamp that just fits. Clip protection, a limiter, is on by default.
- Compare fairly. **Set A**, make your change, then flip with ⌥⌘B: the louder side is turned down to match, so a change cannot win just by being louder.
- Everything is undoable (⌘Z), including applying a preset and Reset.

## Setup in a minute

1. **Install EQ.** Download `EQ.zip` from the latest release, unzip it, move `EQ.app` to Applications and open it. Because the app is not notarized, use **Open Anyway** in System Settings › Privacy & Security the first time, and allow system audio capture when asked.
2. **Select your headphones as the output.** Choose your headphones as the Mac's output device and play something. EQ follows the output you switch to.
3. **Shape the sound.** Drag points on the curve, load a preset such as Bass or Vocal, or import an AutoEq file with **Presets › Import…**.
4. **Check headroom and compare.** Accept the suggested preamp if the top bar shows the boosts running over full scale, then use ⌘B or Set A and ⌥⌘B to compare.
5. **Save it.** Choose **Save As…** (⇧⌘S) to keep it as a preset. The curve itself is remembered for that output.

## Frequently asked questions

### Does EQ work with AirPods?

EQ equalizes what plays on the output macOS is using. If your AirPods are the current output device it applies to them like any other output. EQ is not specific to AirPods or any other model, and nothing here is a promise about Bluetooth behaviour.

### Can I have different EQ settings for speakers and headphones?

Yes. Each output remembers its own curve and gets it back when you switch to it. You can turn this off under Equalizer to use one curve everywhere.

### How do I boost the bass on my Mac?

Use the bass control, a shelf at 100 Hz with up to 12 dB of gain, or the built-in Bass preset, or add a low-shelf band. Watch the headroom in the top bar and accept the suggested preamp if the boost runs over full scale.

### Does the equalizer change a call on a headset while music plays on the speakers?

No. EQ equalizes what plays on the current output. An app you route to another device plays there untouched.

Free, open source, no account. macOS 14.2 or later.

[Download EQ for macOS](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip)

Version 0.7.2 · universal build, developed on Apple silicon · [Source on GitHub](https://github.com/dylenq/macos-parametric-eq)

## More from EQ

- [AutoEq on Mac](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/)
- [No driver](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/)
- [Frequency sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/)
- [Alternatives](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/)
