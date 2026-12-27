# The free system-wide parametric equalizer for Mac

> EQ is a free, open-source system-wide equalizer for Mac. Parametric EQ for all audio, AutoEq headphone import, no BlackHole or driver needed. macOS 14.2+.

Source: https://dylenq.github.io/macos-parametric-eq/

A free, open-source EQ for every sound your Mac plays: music, browsers, games and calls. No audio driver, no kernel extension, no account.

[Download EQ.zip](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip)

Version 0.8.0 · macOS 14.2 or later · universal build, developed on Apple silicon · [Release notes and checksum](https://github.com/dylenq/macos-parametric-eq/releases/latest) · [Source on GitHub](https://github.com/dylenq/macos-parametric-eq)

Or with Homebrew: `brew install --cask dylenq/tap/eq`

![EQ for macOS showing a frequency response curve with five draggable bands, a preset menu, a preamp slider, a band list and bass, treble and balance controls](https://dylenq.github.io/macos-parametric-eq/screenshot-light.png)

EQ is a Mac equalizer that applies a parametric EQ to all system audio, on speakers or headphones. Shape the sound by dragging points on a frequency-response curve, the way you would in a studio EQ plugin, and hear the change immediately.

It is a true parametric EQ: every band has its own frequency, gain and Q, so an AutoEq headphone correction is applied filter for filter rather than fitted to fixed sliders. A volume-matched A/B lets you hear whether a change is better, not just louder.

Unlike many Mac equalizers it does not install a virtual audio device. It uses the Core Audio process tap API Apple added in macOS 14.2, so there is nothing to uninstall and your output device and volume keys keep working as usual. [See how it works](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/).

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

Import a headphone correction from AutoEq, or any Equalizer APO ParametricEQ.txt file. Each filter keeps its own frequency and Q.

### A curve for each output

Speakers and headphones each remember their own EQ and get it back when you switch.

### Clip protection

A built-in limiter keeps heavy boosts from distorting. On by default.

### Lives in the menu bar

Close the window and the EQ keeps running. Switch presets or bypass from the menu bar, open at login, and hide the Dock icon while the window is closed.

### Private

Audio is processed on your Mac and never leaves it. The app makes no network connections, not even to check for updates.

### Native feel

Light and dark appearance, your accent color, undo and redo, and a full menu bar.

![EQ playing a frequency sweep at 5.2 kHz, with peaks marked at 180 Hz, 2.8 kHz and 7.4 kHz and a narrow cut placed on the 2.8 kHz mark](https://dylenq.github.io/macos-parametric-eq/screenshot-sweep-light.png)Sweep, mark where it rings, and turn the mark into a cut.

![EQ in graphic mode with ten sliders set to the built-in Vocal preset and the smooth curve they make](https://dylenq.github.io/macos-parametric-eq/screenshot-graphic-light.png)Prefer sliders? Graphic mode has 5, 10, 15 or 31.

## Is it really system-wide?

Yes, for what plays on your current output: music, browsers, games and calls. It does not touch these:

- Audio an app sends to a different device.
- Encoded passthrough, such as Dolby Digital going to a receiver.
- An output that another app holds for its exclusive use.
- Your microphone.

Audio is processed as a stereo mix, so EQ is not for surround playback. There is no per-app EQ. If you need that, use [SoundSource](https://rogueamoeba.com/soundsource/) (paid, with a trial) or [FineTune](https://github.com/ronitsingh10/FineTune) (free, macOS 15 or later).

## AirPods and headphones on a Mac

On macOS 27, AirPods 4 or later, AirPods Pro 2 or later and AirPods Max 2 have Apple’s own Low, Mid and High equalizer in System Settings; if that is enough, use it. EQ is for older AirPods, other headphones, Macs before macOS 27, or control over frequency, gain and Q. [How to equalize AirPods and headphones on a Mac](https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/).

## Guides

### [How to use AutoEq on a Mac](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/)

Get a headphone correction and apply it to all system audio.

### [Equalizer APO for Mac](https://dylenq.github.io/macos-parametric-eq/equalizer-apo-for-mac/)

Which Mac apps read your config.txt, and what EQ imports from it.

### [Headphone and AirPods EQ](https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/)

One curve per output, bass, treble and presets.

### [No BlackHole, no driver](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/)

How the macOS process tap replaces a virtual audio device.

### [Find resonances with a sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/)

Hear where your headphones ring, then cut it.

### [eqMac alternatives compared](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/)

A neutral, sourced look at Mac equalizers.

## Install

1. [Download `EQ.zip`](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip) and unzip it. The [release page](https://github.com/dylenq/macos-parametric-eq/releases/latest) has the notes and the SHA-256 checksum.
2. Move `EQ.app` to Applications and open it.
3. The app is not notarized by Apple, so macOS blocks the first launch. Click **Done** on the warning, then open **System Settings › Privacy & Security** ([open it](x-apple.systempreferences:com.apple.preference.security?Security)), scroll to **Security**, and click **Open Anyway**. You only do this once.

   ![The Security section of Privacy & Security in System Settings, saying “EQ.app” was blocked to protect your Mac, with an Open Anyway button](https://dylenq.github.io/macos-parametric-eq/open-anyway.png)Privacy & Security, Security section, after the first launch.
4. Allow system audio capture when macOS asks. If you hear nothing, enable EQ under **System Settings › Privacy & Security › Screen & System Audio Recording**; EQ offers a button that opens it when no audio arrives.

With [Homebrew](https://brew.sh), `brew install --cask dylenq/tap/eq` does steps 1 and 2 for you. Use that full name: the cask is in dylenq’s own tap, and Homebrew 6 and later then [needs no separate `brew trust` step](https://docs.brew.sh/Tap-Trust). Steps 3 and 4 still apply. To update, use **EQ › Check for Updates…**, which opens the latest release in your browser, or `brew upgrade`.

## Frequently asked questions

### Is there a built-in equalizer on macOS?

Not one for all audio. The Music app has its own equalizer, and on macOS 27 supported AirPods have a three-band one, but macOS has no general equalizer for everything you hear.

### Does it work with AirPods?

Yes. When your AirPods are the current output, EQ applies to what plays on them. It cannot improve the lower quality that Bluetooth uses while the AirPods microphone is in use.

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
