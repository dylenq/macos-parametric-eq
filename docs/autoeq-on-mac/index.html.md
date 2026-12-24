# How to use AutoEq on a Mac

> Step-by-step: get an AutoEq headphone correction and apply it to all Mac audio with EQ, a free system-wide equalizer. No BlackHole or driver needed.

Source: https://dylenq.github.io/macos-parametric-eq/autoeq-on-mac/

AutoEq produces headphone correction settings, but it does not equalize anything itself. On macOS you need an equalizer that can load them. EQ imports them directly and applies them to every sound your Mac plays.

Updated 21 November 2026 · Applies to EQ 0.6.0

## What AutoEq is, and what it is not

[AutoEq](https://github.com/jaakkopasanen/AutoEq) is a project that uses headphone measurements to generate correction settings for them. Its own description is that it produces settings for many kinds of equalizer apps but does not do the equalization itself. The corrected sound only exists once an equalizer on your computer applies those settings to what you play.

On a Mac that usually raises a second problem: macOS does not include a general-purpose system-wide equalizer, and many third-party equalizers need a virtual audio device installed first. EQ avoids that by using the system audio capture API built into macOS 14.2 and later; see [how EQ works without BlackHole](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/).

## Step by step

1. **Find your headphones.** Open [autoeq.app](https://autoeq.app) and pick your headphone model and the measurement or target you want.
2. **Choose the Equalizer APO format.** Choose “EqualizerAPO ParametricEq” as the equalizer app and download the `ParametricEQ.txt` file.
3. **Import it into EQ.** In EQ, choose **Presets › Import…**, or drop the `.txt` file on the EQ window. It is saved as a preset.
4. **Check the headroom.** Look at the headroom in the top bar. If the boosts reach past full scale, accept the suggested preamp. With clip protection on (the default), the limiter also turns the output down for a moment instead of distorting.
5. **Compare with bypass.** Press ⌘B to switch the EQ off and on, or use Set A and ⌥⌘B for a volume-matched comparison, and listen for what changed.

EQ reads up to 16 filters from the file. Peak, low shelf, high shelf, low pass and high pass filters are supported, with either Q or a bandwidth in octaves, and a `Preamp` line is applied as the preamp. Filters of any other type, or beyond the sixteenth, are skipped.

Importing never replaces a preset you already have. If a preset with the same name exists, the new one gets a number.

## Apply it to the right output

EQ remembers a separate curve for each output, so your speakers and your headphones each keep their own settings and get them back when you switch. Make your headphones the current output before you apply the imported preset, so the correction lands on the output it was made for. If you would rather use one curve everywhere, turn off the per-output option under Equalizer.

A preset keeps the whole sound: the mode, the bands or sliders, the preamp, and bass, treble and balance. Applying a preset can be undone with ⌘Z.

## Adjust it after importing

An imported correction is a starting point, not a verdict. In EQ it is an ordinary set of parametric bands: drag a point on the curve to change its frequency and gain, scroll over it to change Q, or type exact values in the band list. If a correction sounds too bright or too heavy for your taste, nudge the shelves or use the bass and treble controls rather than starting over, and save the result with **Save As…** (⇧⌘S).

![EQ in graphic mode, with the built-in Vocal preset on ten sliders](https://dylenq.github.io/macos-parametric-eq/screenshot-graphic-light.png)

## Other equalizers for the same files

The `ParametricEQ.txt` format comes from Equalizer APO, a Windows equalizer, which is why AutoEq publishes it. EQ reads the same format on the Mac. If you are moving a whole `config.txt` from Windows, see [Equalizer APO for Mac](https://dylenq.github.io/macos-parametric-eq/equalizer-apo-for-mac/). If you are choosing between Mac equalizers, the [comparison page](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/) lists the main options.

## Frequently asked questions

### Does AutoEq work on a Mac?

AutoEq itself only generates settings. On a Mac you load them into an equalizer that supports the format. EQ imports AutoEq ParametricEQ.txt files, and any Equalizer APO file in that style, as a preset.

### Which AutoEq format should I download for EQ?

Choose “EqualizerAPO ParametricEq” as the equalizer app and download the ParametricEQ.txt file.

### Do I need BlackHole to use AutoEq on a Mac?

Not with EQ. EQ captures system audio with a Core Audio process tap built into macOS 14.2 and later, so no virtual audio device is installed.

### Why is my imported preset quieter than the original?

AutoEq files usually include a negative preamp so boosts do not clip, and EQ applies it. The top bar shows the headroom and offers the preamp that just fits.

Free, open source, no account. macOS 14.2 or later.

[Download EQ for macOS](https://github.com/dylenq/macos-parametric-eq/releases/latest/download/EQ.zip)

Version 0.7.2 · universal build, developed on Apple silicon · [Source on GitHub](https://github.com/dylenq/macos-parametric-eq)

## More from EQ

- [Headphones](https://dylenq.github.io/macos-parametric-eq/headphone-equalizer-mac/)
- [No driver](https://dylenq.github.io/macos-parametric-eq/equalizer-without-blackhole/)
- [Frequency sweep](https://dylenq.github.io/macos-parametric-eq/frequency-sweep-headphones/)
- [Alternatives](https://dylenq.github.io/macos-parametric-eq/eqmac-alternatives/)
