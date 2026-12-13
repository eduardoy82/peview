<h1 align="center">Peview - Image Preview Utility for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1f6feb?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Peview - image viewer, thumbnail grid, EXIF metadata, folder preview</i></p>

<p align="center"><img src="./assets/cover.png" alt="Peview on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://eduardoy82.github.io/peview/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Peview

Peview is a Windows image preview utility that opens a folder of photos as a thumbnail grid and reads embedded metadata alongside each file. It is published by the Peview project for Windows 10 and 11 users who want fast folder-level browsing.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1809) | Windows 11 22H2 or newer |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz |
| RAM | 2 GB | 8 GB |
| GPU | DirectX 11 capable | DirectX 12 capable |
| Storage | 150 MB free | 500 MB free on SSD |
| Formats | JPEG, PNG, BMP, GIF | Adds TIFF, WebP, HEIC, RAW |
​
## Recipes

### Recipe 1: Open a folder as a thumbnail grid

Load an entire photo directory into a scrollable grid in one action.

1. Launch Peview and press Ctrl+O.
2. Select the folder containing your images and click Select Folder.
3. Adjust the thumbnail size slider at the bottom right to fit more or fewer tiles.
4. Click any thumbnail to open a full-size preview pane on the right.

**Gotcha:** Subfolders are not scanned by default; tick Include Subfolders in the open dialog before confirming.

### Recipe 2: Read EXIF data for a single photo

Inspect camera model, shutter speed, and GPS for one selected image.

1. Click a thumbnail in the grid to select it.
2. Press F4 or click the Metadata tab in the right pane.
3. Expand the EXIF section to see camera, lens, and exposure fields.
4. Scroll to the GPS block to view coordinate values, if present.

**Gotcha:** Metadata is read live from the file, so edits made in another app will not appear until you press F5 to refresh.

### Recipe 3: Sort the grid by capture date

Reorder a mixed folder chronologically using each file's embedded timestamp.

1. Right-click any empty area of the thumbnail grid.
2. Hover over Sort By and choose Date Taken.
3. Click the Sort By submenu again and pick Ascending or Descending.
4. Verify the order, then press Ctrl+Shift+S to save the sort as the folder default.

**Gotcha:** Files missing a Date Taken field fall back to Date Modified and sort to the end of the list.

### Recipe 4: Export metadata for a whole folder to CSV

Produce a spreadsheet of dimensions, camera, and timestamps for every image.

1. Open the target folder in the grid view.
2. Press Ctrl+A to select all thumbnails.
3. Open File > Export Metadata and choose CSV as the format.
4. Pick a destination path and click Save.

**Gotcha:** The CSV mirrors the current grid sort order, so set your sort before exporting if column order matters.
​
### Recipe 5: Filter the grid by format or orientation

Narrow a large folder down to only portrait shots or only one file extension.

1. Click the Filter bar above the grid.
2. Choose Orientation from the dropdown and select Portrait.
3. Add a second filter by clicking the plus icon and picking Extension.
4. Clear all filters with the Reset button when finished.

**Gotcha:** Filters apply to the loaded list only; if you later open a new folder, the filter is reset.

### Recipe 6: Set Peview as the default handler for image files

Make double-clicking a JPEG or PNG open in Peview instead of Photos.

1. Open Settings in Peview and click File Associations.
2. Select the extensions you want to claim, such as .jpg and .png.
3. Click Register and confirm the Windows prompt.
4. Test by double-clicking an image in File Explorer.

**Gotcha:** Windows may reset associations after a major update; re-run Register if the handler reverts to Photos.

## FAQ

### Does Peview write anything back into my photo files?

No. Peview opens images read-only, and any metadata edits you make through the Metadata tab are saved to a sidecar file, never to the original.

### Can Peview render RAW files from my camera?

RAW support is available but depends on the codec pack installed on the machine. If a RAW file shows a generic icon, install the manufacturer codec and press F5.

### Why does the grid take long to load a folder with thousands of images?

Thumbnails are generated at first load and cached per folder. The initial pass on a large directory is slower; subsequent opens read from cache and are much faster.

### Does Peview support network shares and external drives?

Yes, mapped drives and USB volumes open like local folders. Note that thumbnail caching on a network path is per-session and is not persisted.

## Notes

Peview is a product of the Peview project. Windows is a trademark of Microsoft Corporation. All other product names, including camera brands and file format names, are the property of their respective owners.

<!-- m:1cb2f50585 -->
