<h1 align="center">Terragen 4 Professional - Landscape Rendering Software on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Terragen 4 Professional - terrain generator, atmospheric renderer, landscape software, procedural terrain</i></p>

<p align="center"><img src="./assets/cover.png" alt="Terragen 4 Professional on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://sandtech87.github.io/terragen-4-professional/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added path tracing support for the Easy Cloud layer, allowing volumetric clouds to bounce light from surrounding terrain.
* Fixed a crash in the Render Node when exporting EXR sequences with 32-bit float depth enabled.
* Improved displacement tessellation speed on high-resolution terrain grids during interactive preview.
* Removed the legacy V2 cloud layer from the Add Layer menu. Existing scenes keep converting on load.
* Updated the bundled Python runtime to 3.11 for the scripting console and TGP import scripts.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 4.8.2 | 2026-02-10 | Path traced clouds, EXR export fix, faster tessellation |
| 4.8.1 | 2025-12-18 | Render Node stability, Python console updates, UI scaling |
| 4.8.0 | 2025-11-04 | Atmosphere rework, cloud lighting controls, GPU preview |
| 4.7.3 | 2025-08-21 | Terrain import fixes, water shader tweaks, undo history |
| 4.7.2 | 2025-07-02 | Camera path corrections, world file export, startup speed |

## Core features

* Procedural terrain generation with erosion, displacement, and fractal detail nodes.
* Atmospheric scattering with adjustable haze, cloud density, and sun position controls.
* Cloud layers including Easy Cloud, Enviro Cloud, and localized cloud volumetrics.
* Water shading with subsurface scattering, reflection roughness, and shoreline foam.
* Render Node support for offloading frames to additional machines on a local network.
* Python scripting console for automating scene setup and render batch jobs.
* Output to EXR, TIFF, TGA, and PNG with layered and multi-pass options.
* World file saving and terrain export to OBJ with terrain grid coordinates.

## Migration from previous versions

Version 4.8 changes the cloud layer stack: the legacy V2 cloud type is removed from the Add Layer menu, and scenes containing it convert to the Easy Cloud layer when opened. Saved atmosphere settings have moved to a new per-scene section, so project files from 4.7 need to be re-saved after opening. Terrain and displacement data remain readable, and rendered output settings carry over unchanged.

Before upgrading, back up your Terragen project folders and copy the contents of `Documents\Terragen 4` to a separate location. After installing 4.8.2, open older scenes once to confirm the cloud conversion, then re-save them so the new atmosphere section is written. Keep the previous version installed until your main projects have been checked.

## FAQ
​
### Can I run 4.8.2 alongside an earlier 4.x version on the same PC?

Yes. Each major 4.x build has its own application folder, so 4.7 and 4.8 can coexist. Point project files at the version you intend to open, since re-saving a 4.8 scene is not backward compatible.
​
### Does the Render Node need to match the main application version?

The Render Node must be the same build number as the main application. A 4.8.2 node will not accept jobs from a 4.7.3 host, so update every node machine in the same pass.

### Which GPU features affect preview speed?

Interactive preview uses the GPU for displacement and shading previews. A card with a current driver and at least 8 GB of VRAM reduces preview latency on dense terrains.

### Why did my cloud layer disappear after opening a 4.7 scene?

The V2 cloud layer was removed. On load, Terragen converts it to an Easy Cloud layer with matching density and altitude values. Adjust the new volumetric settings once and re-save the scene.

## Notes

Terragen is a trademark of Planetside Software. Windows is a trademark of Microsoft Corporation. This page describes the Professional edition distributed for Windows 10 and Windows 11.

<!-- m:f424fbcc95 -->
