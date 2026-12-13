<h1 align="center">Steinberg Wavelab Pro - Professional Audio Editing and Mastering for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a7ea4?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Steinberg Wavelab Pro - audio mastering, spectral repair, loudness metering, batch processing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Steinberg Wavelab Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Open Install Guide</h2>

<p align="center">
  <a href="https://albert-kowalczyk.github.io/steinberg-wavelab-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Steinberg Wavelab Pro

Steinberg Wavelab Pro is a professional audio editing and mastering application from Steinberg Media Technologies. It handles stereo and multichannel work through spectral repair tools, loudness metering, and configurable batch processing, aimed at mastering engineers and post-production editors on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i3 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB or more |
| GPU | OpenGL 2.0 capable graphics | Dedicated GPU, 1920x1080 display |
| Storage | 20 GB free disk space | SSD with 50 GB free |
| Audio hardware | Any ASIO or WASAPI device | ASIO audio interface with 24-bit/96 kHz support |

## Recipes

### Recipe 1: Repair a click in a vocal take with spectral editing
​
Remove a single transient defect without smearing the surrounding vocal.

1. Open the file in the Audio Editor and zoom to the click waveform.
2. Select the Spectral Editor tab and switch to the Spectral view.
3. Lasso the dark vertical band around the click, staying inside the vocal harmonics.
4. Press Delete or use the healing tool, then audition the result.

**Gotcha:** Over-select vertically and you will notch breaths and sibilance; keep the selection narrow and A/B against the original.

### Recipe 2: Set up and read the loudness meter for a streaming deliverable

Confirm your master hits a target integrated loudness before export.

1. Add the Loudness Meter to the Master Section and choose the target preset (for example, -14 LUFS).
2. Play the whole track from the start, never starting mid-song.
3. Watch Integrated Loudness, True Peak, and Loudness Range readouts.
4. Adjust gain or limiting, then reset the meter and replay to confirm.

**Gotcha:** Reset the meter between passes; a stale integrated value will mislead you about the exported file.

### Recipe 3: Batch convert a folder to MP3 with consistent processing

Apply one chain of edits and a codec to many files in one run.

1. Open the Batch Processor and add your source files or a watched folder.
2. Set the output format to MP3, choose bitrate and dither settings.
3. Load a Master Section preset into the batch operations list.
4. Name output files with the naming scheme and click Run.
​
**Gotcha:** Sample rate conversion and dither must be placed after the effects in the operation order, or you will process the converted signal twice.

### Recipe 4: Assemble a CD-style album with markers and gaps
​
Lay out tracks with correct spacing and pause behavior for a continuous program.

1. Create an Audio Montage and drop the source tracks onto separate lanes.
2. Set each clip's start and end, then add track markers at the boundaries.
3. Define the pause type for each track (CD track gap or no pause, as required).
4. Enable CD burning mode and check the disc layout before writing.

**Gotcha:** CD track markers must sit exactly on a sector boundary; nudge to the nearest frame or the burn will reject the marker.

### Recipe 5: Create a sample-accurate edit with crossfades

Splice two takes cleanly without an audible seam.

1. In the Audio Editor, place the cursor at the splice point and split the clip.
2. Select both sides and open the crossfade dialog.
3. Choose a fade shape (linear or equal-gain) and set fade length by ear.
4. Audition the seam with loop playback off before saving.

**Gotcha:** A cut exactly at a zero crossing is not automatically inaudible; always audition the crossfade at full monitoring level.

### Recipe 6: Analyze and match an external reference track

Compare a mix against a commercial release for tone and loudness.

1. Open the reference file and add it as a second file in the Audio Editor.
2. Use the Spectrum tab to view both spectra at the same FFT size.
3. Run Loudness Match or compare integrated values to set the gain offset.
4. Adjust EQ bands on your master to close the tonal gap.

**Gotcha:** Matching loudness before comparing spectra is essential; otherwise the louder reference will always seem to have more bass and treble.

## FAQ

### Can Wavelab Pro process multichannel surround files, not just stereo?

Yes, the Audio Montage supports multichannel layouts, and surround masters can be assembled and rendered from a matching channel configuration.

### Does Wavelab Pro support external VST plugins in the Master Section?

It hosts VST 3 plugins, and any installed VST 3 processor can be inserted into the Master Section on the main or montage bus.

### What file formats can Wavelab Pro export?

Common deliverables include WAV, AIFF, FLAC, MP3, and Ogg, plus DDP images and Red Book CD layouts from the montage.

### Does the Batch Processor work with a watched folder?

Yes, the Batch Processor can monitor a folder and process incoming files automatically with a saved operation set.

## Notes

Steinberg, WaveLab, and Cubase are trademarks of Steinberg Media Technologies GmbH. Windows is a trademark of Microsoft Corporation. Product names and menu labels referenced here reflect current documented behavior and may change between releases.

<!-- m:4eff558c76 -->

