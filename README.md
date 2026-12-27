<h1 align="center">Hwaccel Xbox Game Bar - GPU Encoder Load Overlay for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Hwaccel Xbox Game Bar - GPU encode load, video encoder overlay, OBS capture diagnostics, hardware acceleration monitor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Hwaccel Xbox Game Bar on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Windows Installer</h2>

<p align="center">
  <a href="https://server-we5t.github.io/hwaccel-xbox-game-bar/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user
​
A streaming producer who runs capture and encode for a mid-size racing league, using Hwaccel Xbox Game Bar for about two years to keep an eye on GPU encode and decode load during long broadcast nights.

## Opening question
​
> Q: What does a typical session look like for you with Hwaccel Xbox Game Bar?

I keep the overlay pinned in the corner while OBS is capturing. The encode load widget is the one I actually watch: if the video engine graph climbs past where I usually see it, I know the scene or the bitrate is asking too much before my viewers start buffering.

## On the workflow

> Q: How do you get set up at the start of a session?
​
Before the first race, I open the widget once and check that the engine readout matches what OBS reports for NVENC or AMF. If the two disagree, I alt-tab, confirm the capture backend, then pin the overlay again. Checks over, I leave it alone.

> Q: What are you watching mid-session?

Mostly the decode side, since my capture machine also plays back a preview feed. When decode and encode climb together, I drop the preview quality in the Game Bar overlay settings instead of touching the main encode. It keeps the broadcast stable without a visible quality hit for viewers.

> Q: How do you wrap up after a broadcast?

I take a quick look at peak encode load in the widget history before closing OBS, then note it in the league log. If encode peaked high, I lower bitrate or scene complexity for the next night. The history readout in the overlay is what makes that a two minute job.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Decode watch | worth checking for a full session before you trust it |
| Overlay placement | keep it off the preview monitor, always |
| Widget history | more useful than the live number |
| Matching OBS | trust before you blame the encoder |
| Bitrate | drop bitrate before dropping resolution |

## Closing question

> Q: What would you tell someone starting with Hwaccel Xbox Game Bar today?

Pin the overlay once, then leave it pinned. The live encode readout only becomes useful after you have seen your own normal baseline a few times, and the pin setting in the widget menu is what makes that consistent across sessions.

## Notes

Hwaccel Xbox Game Bar is an independent overlay utility. Xbox Game Bar, Windows, NVIDIA, AMD and Intel names are trademarks of their respective owners. This project is not affiliated with or endorsed by Microsoft or any GPU vendor.

<!-- m:464e7e56a0 -->
