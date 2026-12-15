<h1 align="center">Stride Engine - Real-Time 3D Rendering and Animation Engine on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Stride Engine - 3D rendering engine, skeletal animation, physics integration, Windows game development</i></p>

<p align="center"><img src="./assets/cover.png" alt="Stride Engine on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Setup Button</h2>

<p align="center">
  <a href="https://grace-kusuma.github.io/stride-engine/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added temporal anti-aliasing to the deferred renderer, enabled per-camera in the Graphics Compositor.
* Fixed a crash in the skeleton importer when a .fbx file contained more than 255 bones.
* Improved shadow map caching, cutting CPU draw submission time by roughly 18% in scenes with static lights.
* Removed the legacy DirectX 11 fallback path from the rendering pipeline; DirectX 12 is now the only backend.
* Updated the bundled Bullet physics library to 3.25, with revised contact solver defaults for rigid bodies.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Temporal anti-aliasing, faster shadow caching, Bullet 3.25 update |
| 2026.1 | 2026-01-14 | DirectX 12 only backend, skeleton importer fixes, asset compiler rewrite |
| 2025.4 | 2025-11-19 | Animation blending graph editor, improved GPU skinning, shader cache tuning |
| 2025.3 | 2025-09-23 | Physics debug renderer, .sdpkg package format, editor undo history fixes |
| 2025.2 | 2025-07-08 | Deferred lighting passes, particle system rework, crash fixes on resize |

## Core features

* Deferred renderer with clustered lighting and per-camera compositor graphs.
* Skeletal animation system with cross-fade blending, IK chains, and root motion extraction.
* Physics integration through Bullet, including rigid bodies, character controllers, and trigger volumes.
* Asset pipeline that compiles .fbx, .gltf, and .png sources into .sdpkg packages.
* Scene editor with transform gizmos, live material preview, and entity component editing.
* Scripting layer for C# game logic with hot reload during play mode.
* DirectX 12 rendering backend with support for compute shaders and GPU instancing.
* Build tooling that packages Windows desktop executables and content bundles.

## Migration from previous versions

Version 2026.2 drops the DirectX 11 fallback path and changes the compiled asset package format used by the editor. Existing projects load correctly, but any project that relied on the DirectX 11 backend must be reviewed in the Graphics Compositor before rebuilding. Settings previously stored in the per-project `settings.xml` have moved to `project.settings` in the project root.

Before upgrading, back up your project folder and export any custom editor settings from Tools > Export Settings. After installing 2026.2, open the project once so the asset compiler can regenerate .sdpkg packages, then run Tools > Import Settings to restore your preferences from the exported file.

## FAQ
​
### Can I open projects created with 2025.x releases in 2026.2?

Yes. The editor migrates scene and asset files on first open. Keep a backup of the original project folder in case you need to reopen it in an older version.
​
### Which graphics APIs does the renderer support now?

Only DirectX 12 as of 2026.2. Projects configured for DirectX 11 need their render path reassigned in the Graphics Compositor.

### Does the physics integration require a separate Bullet install?

No. Bullet 3.25 is bundled with the engine and linked into the runtime, so no external physics library install is needed.

### How are animation assets compiled?

FBX and glTF animation sources are compiled into .sdpkg packages by the asset compiler, either from the editor or through the command line build tool.
​
## Notes

Stride Engine is a project of the Stride contributors. Windows, DirectX, and Bullet are trademarks or projects of their respective owners. Version numbers and release dates listed here reflect the distribution published on this page.

<!-- m:1b5918a084 -->

