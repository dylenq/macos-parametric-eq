# The free system-wide parametric equalizer for Mac

> EQ is a free, open-source system-wide equalizer for Mac. Parametric EQ for all audio, AutoEq headphone import, no BlackHole or driver needed. macOS 14.2+.

Source: https://dylenq.github.io/macos-parametric-eq/

A free, open-source EQ for every sound your Mac plays: music, browsers, games and calls. No audio driver, no kernel extension, no account.

[Download for macOS](https://github.com/dylenq/macos-parametric-eq/releases/latest)

Version 0.6.0 · macOS 14.2 or later · universal build, developed on Apple silicon · [Source on GitHub](https://github.com/dylenq/macos-parametric-eq)

![EQ for macOS showing a frequency response curve with five draggable bands, a preset menu, a preamp slider, a band list and bass, treble and balance controls](https://dylenq.github.io/macos-parametric-eq/screenshot-light.png)

EQ is a Mac equalizer that applies a parametric EQ to all system audio, on speakers or headphones. Shape the sound by dragging points on a frequency-response curve, the way you would in a studio EQ plugin, and hear the change immediately.

Unlike most Mac equalizers it does not install a virtual audio device. It uses the Core Audio process tap API Apple added in macOS 14.2, so there is nothing to uninstall and your output device and volume keys keep working as usual. [See how it works](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/).

## Features

### System-wide

One EQ for everything the Mac plays, with no per-app setup.

### Fully parametric

Up to 16 bands, each with its own frequency (20 Hz to 20 kHz), gain (±24 dB) and Q.

### Five filter types

Peak, low shelf, high shelf, low pass and high pass.

### Graphic mode too

5, 10, 15 or 31 sliders at the standard frequencies, joined by a smooth curve.

### Frequency sweep

Play a sine sweep through the EQ, press Space where your speakers or headphones ring, and turn the mark into a cut.

### Volume-matched A/B

Compare before and after a change at the same loudness, so louder never fools your ears.

### Bass, treble and balance

Tone shelves at 100 Hz and 10 kHz and a left/right balance, in both modes.

### Presets

Flat, Bass, Treble and Vocal built in, and your own saved by name. Applying one can be undone.

### AutoEq headphone presets

Import a headphone correction from AutoEq, or any Equalizer APO ParametricEQ.txt file.

### A curve for each output

Speakers and headphones each remember their own EQ and get it back when you switch.

### Clip protection

A built-in limiter keeps heavy boosts from distorting. On by default.

### Lives in the menu bar

Close the window and the EQ keeps running. Switch presets or bypass from the menu bar, and open at login.

### Private

Audio is processed on your Mac and never leaves it. The app makes no network connections.

### Native feel

Light and dark appearance, your accent color, undo and redo, and a full menu bar.

## Guides

### [How to use AutoEq on a Mac](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/)

Get a headphone correction and apply it to all system audio.

### [Headphone and AirPods EQ](https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/)

One curve per output, bass, treble and presets.

### [No BlackHole, no driver](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/)

How the macOS process tap replaces a virtual audio device.

### [Find resonances with a sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/)

Hear where your headphones ring, then cut it.

### [eqMac alternatives compared](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/)

A neutral, sourced look at Mac equalizers.

## Install

1. Download `EQ.zip` from the [latest release](https://github.com/dylenq/macos-parametric-eq/releases/latest) and unzip it.
2. Move `EQ.app` to Applications and open it.
3. The app is not notarized by Apple, so macOS blocks the first launch. Open **System Settings › Privacy & Security**, scroll down, and click **Open Anyway**.
4. Allow system audio capture when macOS asks. If you hear nothing, enable EQ under **System Settings › Privacy & Security › Screen & System Audio Recording**.

With [Homebrew](https://brew.sh), `brew install --cask dylenq/tap/eq` does steps 1 and 2 for you. Steps 3 and 4 still apply.

## Frequently asked questions

### Do I need BlackHole, Soundflower or another virtual audio driver?

No. EQ captures system audio with a Core Audio process tap, which is built into macOS 14.2 and later.

### Is EQ free?

Yes. EQ is free and open source under the GPL-3.0 license, with no account and no in-app purchases.

### Which Macs does it run on?

Any Mac on macOS 14.2 (Sonoma) or later. The download is a universal build; it is developed on Apple silicon and the Intel half has not been tested yet.

### How do I use an AutoEq headphone profile on a Mac?

Find your headphones on [autoeq.app](https://autoeq.app), choose “EqualizerAPO ParametricEq” and download the file. Import it with **Presets › Import…**, or drop it on the window. [Read the full guide](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/).

### Why does macOS ask for permission to record audio?

Reading system audio is what lets the app equalize it, and macOS guards that behind the “System Audio Recording” permission. Nothing is recorded or saved, and the app makes no network connections.

### How do I uninstall it?

Turn off **EQ › Open at Login** if you enabled it, quit the app and delete `EQ.app`. No drivers or background services are installed.
