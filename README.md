<h1 align="center">Godot 4 4 - Release Notes on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Godot 4 4 - game engine, scene based editor, node system, 2D and 3D projects</i></p>

<p align="center"><img src="./assets/cover.png" alt="Godot 4 4 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://blu3plus87.github.io/godot-4-4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a reverse-Z depth buffer option per project that reduces z-fighting in large 3D scenes at long view distances.
* Fixed a crash in the AnimationTree editor when deleting a state machine transition while the graph is zoomed out.
* Improved 2D lighting performance, with batching of directional light passes reducing draw calls on dense tilemaps.
* Added a diff view for `.tscn` and `.tres` conflicts in the built-in Git panel, showing node property changes side by side.
* Removed the legacy .NET 6 export target; `.csproj` projects now build against .NET 8 in the export template.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 4.4.2 | 2025-06-11 | Reverse-Z option, AnimationTree crash fix, Git diff view |
| 4.4.1 | 2025-04-22 | 2D lighting batching, GDScript analyzer fixes, macOS arm64 templates |
| 4.4 | 2025-03-03 | .NET 8 export, tilemap layers rework, per-node breakpoints |
| 4.3.2 | 2025-01-14 | Physics interpolation defaults, TextServer fixes, Android gradle update |
| 4.3.1 | 2024-11-26 | Vulkan memory leak fix, editor theme contrast, input map fixes |

## Core features

* Scene based editor with a dockable workspace layout saved per project in `.godot/editor`.
* Node system for composing scenes, with inherited and instanced sub-scenes at any depth.
* GDScript 2.0 with static typing, signals, and an in-editor debugger with breakpoints.
* Separate 2D and 3D renderers, including Forward+, Mobile, and Compatibility backends.
* One-click export templates for Windows `.exe`, Linux, macOS, Android, and Web.
* Built-in 3D physics using Jolt or GodotPhysics, plus 2D physics with collision layers.
* Import pipeline for `.glb`, `.gltf`, `.png`, `.wav`, and `.ttf` assets with reimport settings.
* Resource-based saving of scenes as `.tscn` and resources as `.tres`, text or binary.

## Migration from previous versions

Projects opened in 4.4 are upgraded in place: `.tscn`, `.tres`, and `.godot` caches are rewritten to the new format, and older 4.x projects open without a manual step. The .NET 6 export target is gone, so C# projects must target .NET 8 before exporting. Renderer names and OpenGL compatibility settings moved into `rendering/renderer` project settings, and the old `editor/theme` overrides for dark mode were dropped in favor of the theme editor.
​
Before upgrading on Windows, copy the `%APPDATA%\Godot\` folder and each project's `.godot` directory to a backup location. Open the project once, let the import scan finish, then check `Project > Project Settings > Rendering` for the renderer entry and rebuild C# exports after updating the .NET SDK. Keep the previous editor build installed alongside the new one until the import completes.

## FAQ

### Do Godot 4 4 projects still open in 4.3?

They open in 4.3 only if they use no 4.4-only nodes or renderer settings. The save format is compatible, but the editor warns on downgrade and some project settings are ignored.

### What happened to the .NET 6 export target?
​
It was removed in 4.4. C# projects now build against .NET 8, so update the SDK and reinstall the Mono export templates before exporting to Windows.
​
### Can I mix 2D and 3D nodes in the same scene?

Yes. A `Node3D` and a `Node2D` can share a scene, and each viewport handles its own canvas and camera. Use a separate `SubViewport` when you need a 3D scene rendered inside a 2D UI.

### Where are editor settings stored on Windows?

In `%APPDATA%\Godot\` for the editor and in each project's `.godot` folder for import caches. Copy both when backing up.

## Notes

Godot is developed by the Godot Engine project and contributors, and is distributed under the MIT license. Godot is a trademark of the Godot Engine project. Windows is a trademark of Microsoft Corporation. Version numbers and release dates here describe the Windows 10/11 builds.

<!-- m:20c5cafd62 -->
