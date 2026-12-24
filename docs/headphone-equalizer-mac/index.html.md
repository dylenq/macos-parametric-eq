# AirPods and headphone equalizer for Mac

> Free EQ for AirPods and other headphones on a Mac: per-output curves and AutoEq import. Plus Apple's built-in AirPods EQ and when it is enough.

Source: https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/

Yes, you can equalize AirPods on a Mac. On macOS 27, AirPods 4 or later, AirPods Pro 2 or later and AirPods Max 2 have a three-band equalizer built in. For other headphones, older AirPods or Macs, or finer control, EQ is a free parametric equalizer for macOS 14.2 and later.

Updated 24 December 2026 · Applies to EQ 0.7.2

## What it does for headphones

EQ equalizes what plays on your current output device, so it works the same whether that is the built-in speakers, wired headphones or a headset. It is not tied to a headphone brand. The exceptions are encoded passthrough, such as Dolby Digital to a receiver, and an output another app holds for its exclusive use.

The common jobs:

- **Correct a known frequency response.** Import an [AutoEq correction](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/) for your model, or any Equalizer APO `ParametricEQ.txt` file.
- **Add or reduce bass.** Use the bass control (a shelf at 100 Hz, ±12 dB), the built-in Bass preset, or a low-shelf band of your own.
- **Tame harsh treble.** Use the treble control (a shelf at 10 kHz, ±12 dB), or pull down a single peak band where it bothers you. The [frequency sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/) helps you find it.
- **Fix a lopsided fit.** The balance control turns one side down.
- **Make speech clearer.** Start from the built-in Vocal preset and adjust.

## One curve per output

Speakers and headphones almost never want the same curve. EQ remembers each output's settings and brings them back when you switch to it, so plugging in your headphones does not leave you with the speaker curve. Switching outputs keeps the EQ running. To use one curve everywhere, uncheck **Equalizer › Separate EQ per Output Device** in the menu bar.

![EQ playing a frequency sweep at 5.2 kHz, with peaks marked at 180 Hz, 2.8 kHz and 7.4 kHz and a narrow cut placed on the 2.8 kHz mark](https://dylenq.github.io/macos-parametric-eq/screenshot-sweep-light.png)

## Apple’s AirPods equalizer

The built-in equalizer works on AirPods 4 or later, AirPods Pro 2 or later and AirPods Max 2 ([Apple’s list](https://support.apple.com/en-us/120634)). On a Mac it needs [macOS 27](https://www.cultofmac.com/how-to/airpods-equalizer-how-to) and current AirPods firmware. With the AirPods connected:

1. Open System Settings and click your AirPods in the sidebar.
2. Click **Audio & Routing**, then **Equalizer**, then **Custom**.
3. Drag the **Low**, **Mid** and **High** sliders ([Apple’s steps](https://support.apple.com/guide/airpods/customize-eq-te819024i19r/web)).

The setting is stored on the AirPods, so it follows them to your other devices. Choose **Recommended** to turn it off. A Mac equalizer’s changes come on top of it. If three broad sliders are enough, you do not need another app.

No macOS 27? With AirPods Pro 2 or 3 on macOS Sequoia or later, System Settings › Accessibility › Audio › Headphone Accommodations has three tone choices: Balanced Tone, Vocal Range and Brightness ([Apple’s guide](https://support.apple.com/en-us/120634)).

## What a Mac equalizer adds

EQ works with older AirPods and other headphones, lets you choose the frequency, gain and Q of up to 16 bands, and imports AutoEq corrections. Its curve applies only to what plays on this Mac.

## Sound gets worse during calls?

Using the AirPods microphone switches Bluetooth to a lower-quality mode, and no equalizer fixes that. Quit apps that use the headphone microphone and close the Sound page in System Settings. If it still sounds bad, switch the output to the Mac’s speakers and back to the AirPods ([Apple’s steps](https://support.apple.com/en-us/102217)). During a call, you can pick the Mac’s microphone in the calling app, so the AirPods microphone stays unused. EQ itself does not turn the headset microphone on.

## Protect your ears and your sound

- Boosting makes things louder, and loud boosts can clip. EQ shows the headroom in the top bar and offers a preamp that just fits. Clip protection, a limiter, is on by default.
- Compare fairly. **Set A**, make your change, then flip with ⌥⌘B: the louder side is turned down to match, so a change cannot win just by being louder.
- Everything is undoable (⌘Z), including applying a preset and Reset.

## Setup in a minute

1. **Install EQ.** Download `EQ.zip` from the latest release, unzip it, move `EQ.app` to Applications and open it. Because the app is not notarized, click **Done** on the first-launch warning, then **Open Anyway** in System Settings › Privacy & Security, and allow system audio capture when asked.
2. **Select your headphones as the output.** Choose your headphones as the Mac's output device and play something. EQ follows the output you switch to.
3. **Shape the sound.** Drag points on the curve, load a preset such as Bass or Vocal, or import an AutoEq file with **Presets › Import…**.
4. **Check headroom and compare.** If the top bar says **Over by** some dB, click the **Apply** button next to it to set the suggested preamp. Press ⌘B to compare with the original sound, or click **Set A** before a change and press ⌥⌘B after it.
5. **Save it.** Choose **Save As…** (⇧⌘S) to keep it as a preset. The curve itself is remembered for that output.

## Frequently asked questions

### Does EQ work with AirPods?

Yes. When your AirPods are the current output device, EQ applies to them like any other output. On macOS 27, newer AirPods also have Apple’s own three-band equalizer.

### Why do AirPods sound bad on calls on my Mac?

Using the AirPods microphone switches Bluetooth to a lower-quality mode, and no equalizer fixes that. Quit apps that use the microphone, or pick the Mac’s microphone as the input.

### Can I have different EQ settings for speakers and headphones?

Yes. Each output remembers its own curve and gets it back when you switch to it. You can turn this off under Equalizer to use one curve everywhere.

### How do I boost the bass on my Mac?

Use the bass control, a shelf at 100 Hz with up to 12 dB of gain, or the built-in Bass preset, or add a low-shelf band. Watch the headroom in the top bar and accept the suggested preamp if the boost runs over full scale.

### Does the equalizer change a call on a headset while music plays on the speakers?

No. EQ equalizes what plays on the current output. An app you route to another device plays there untouched.

Free, open source, no account. macOS 14.2 or later.

[Download EQ for macOS](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip)

Version 0.7.3 · universal build, developed on Apple silicon · [Source on GitHub](https://github.com/dylenq/macos-parametric-eq)

## More from EQ

- [AutoEq on Mac](https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/)
- [No driver](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/)
- [Frequency sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/)
- [Alternatives](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/)
