<h1 align="center">Lychee Slicer - Resin print preparation and slicing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ff8c00?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Lychee Slicer - resin slicer, support generation, hollowing, print nesting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Lychee Slicer on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows Setup Button</h2>

<p align="center">
  <a href="https://juanwijaya63.github.io/lychee-slicer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Lychee Slicer

Lychee Slicer is a resin 3D printing slicer from Lychee, used to prepare models, generate supports, hollow and drain parts, nest jobs, and export layer files for MSLA and DLP printers. It reads common mesh formats and writes slicer files for a broad set of printer brands.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or better |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 integrated | Dedicated GPU with updated drivers |
| Storage | 2 GB free | SSD with 10 GB free |
| Printer link | File export to USB | Direct network connection to supported printers |

## Recipes

### Recipe 1: Import a model and orient it for draining

Load an STL or OBJ and rotate it so resin can escape during printing.

1. Open File > Open and select your `.stl` or `.obj` model.
2. Switch to the Transform tool and use Rotate to tip the part so no cavity faces the build plate.
3. Check the underside in the Cross Section view.
4. Click Apply to lock orientation before adding supports.

**Gotcha:** Orient before hollowing, since drain holes placed first can move out of reach after rotation.

### Recipe 2: Hollow a solid model and place drain holes

Reduce resin volume by hollowing with controlled wall thickness.

1. Select the model and open the Hollow tool.
2. Set wall thickness (typically 1.5 to 2.5 mm) and click Hollow.
3. Switch to Drain Hole mode and place at least two holes at the lowest points of the cavity.
4. Adjust hole diameter with the slider and press Apply.
​
**Gotcha:** A single drain hole traps air and creates suction, so always place a second vent.

### Recipe 3: Generate supports with auto-intersect

Add supports that reach the model surface and the build plate.

1. Open the Supports panel and choose the Auto Supports option.
2. Pick a profile matching your resin and layer height.
3. Enable Intersection to clip supports where they touch the model.
4. Run the generation and review the tree view for missed overhangs.

**Gotcha:** Auto supports can miss thin islands, so scan layer by layer in the Slice preview before exporting.

### Recipe 4: Nest several models into one print job

Fit multiple parts on a single plate to shorten total print time.

1. Open Layout mode from the toolbar.
2. Use Add Model or right-click the plate to place additional copies.
3. Select Arrange to pack parts with the spacing value you set.
4. Verify overlaps with the Collision check, then lock the layout.

**Gotcha:** Spacing that is too tight leaves no room for rafts, so confirm raft radius against your gap setting.

### Recipe 5: Slice, preview layers, and export the file

Convert the prepared job into a printer-ready layer file.

1. Open the Slice tab and wait for the progress bar to finish.
2. Step through layers in the Preview slider to inspect islands and suction forces.
3. Confirm printer and resin profile in the Export dialog.
4. Click Export and save the file (for example `.ctb`, `.cbddlp`, or `.pwmx`).

**Gotcha:** A profile mismatch in layer height against your resin settings produces failed prints even when the preview looks correct.

### Recipe 6: Save a reusable resin and printer profile

Store resin and printer settings so repeat jobs start from a known state.

1. Open the Settings menu and choose Resins.
2. Click New, enter the resin name and exposure parameters.
3. Assign the resin to a printer in the Printers tab.
4. Save the profile and select it from the dropdown on the next job.
​
**Gotcha:** Profiles are in-memory per install unless you export them, so back up custom resins before reinstalling.

## FAQ

### Does Lychee Slicer support my printer brand?

Most common MSLA and DLP printers have a built-in profile in the Printers list. If yours is missing, you can clone a similar profile and adjust resolution manually.

### Can I open Lychee files in another slicer?

The project file format is specific to Lychee. Export to a standard slicer format such as `.ctb` or `.pwmx` if you need to use the job elsewhere.

### What is the difference between a support and a contact point?

The support is the pillar reaching the plate; the contact point is the tip touching the model. Contact diameter controls the mark left after removal, so keep it small on fine detail.

### Does hollowing change the file size of my export?

No, export size depends on layer count and resolution, not wall thickness. Hollowing affects resin use and print success, not the output file dimensions.

## Notes

Lychee Slicer is a product of Lychee. Printer profiles, file formats, and menu labels are set by that vendor and may change between releases. Windows is a trademark of Microsoft Corporation.

<!-- m:64800afd98 -->
