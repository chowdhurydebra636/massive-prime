<h1 align="center">Massive Prime - PC Build Compatibility and Power Estimator for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-6366f1?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Massive Prime - PC build planner, power draw estimator, parts compatibility checker</i></p>

<p align="center"><img src="./assets/cover.png" alt="Massive Prime on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Install Wizard for Windows</h2>

<p align="center">
  <a href="https://chowdhurydebra636.github.io/massive-prime/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Massive Prime

Massive Prime is a Windows desktop application from Massive for PC builders and system integrators. It selects compatible components, estimates total power draw, and calculates build cost before purchase.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 11 capable | DirectX 12 capable |
| Storage | 500 MB free space | 1 GB free space |
| Parts database | Local catalog, manual refresh | Online catalog sync enabled |

## Recipes

### Recipe 1: Check socket compatibility for a CPU cooler

Confirm a cooler mounts on your chosen CPU socket before buying.

1. Open **Build Editor** and add your CPU from the **Parts** panel.
2. Select the cooler slot and pick a cooler from the filtered list.
3. Read the **Socket Match** field in the details pane.
4. If it shows a mismatch, switch to the **Compatibility** tab and use **Suggest Coolers**.

**Gotcha:** Coolers listed as universal may still need a separate bracket kit, so check the **Mounting Kit** note.

### Recipe 2: Estimate total power draw for a full build

Get a wattage figure to size the PSU correctly.

1. Add all components to the **Build Editor** list.
2. Click **Estimate Power** in the toolbar.
3. Review the **Idle**, **Load**, and **Peak** values in the summary.
4. Use **Add Headroom** to apply a margin to the peak figure.

**Gotcha:** Peak draw includes transient GPU spikes, so a PSU rated just at load draw may still trip.
​
### Recipe 3: Size a power supply from the estimate

Turn a power figure into a PSU selection.

1. Run **Estimate Power** on a completed build.
2. Open the **Power Supply** slot and filter by wattage above the peak value.
3. Compare efficiency ratings in the details pane.
4. Click **Lock Selection** to pin the PSU to the build.

**Gotcha:** Very long PSUs may not fit smaller cases, so check the **Max PSU Length** field in the case details.

### Recipe 4: Calculate build cost before purchase

Produce a cost figure for the parts list.

1. Complete the parts list in the **Build Editor**.
2. Click **Cost Summary** to open the pricing panel.
3. Pick a vendor source from the **Price Source** dropdown.
4. Export the totals with **Export > CSV**.

**Gotcha:** Prices refresh only when you click **Sync Catalog**, so stale figures can appear if the app has been idle.

### Recipe 5: Save and reload a build profile

Keep multiple parts lists for different customers or budgets.

1. Click **File > Save Build** and choose a `.mpb` file name.
2. Name the profile after the customer or budget tier.
3. To reopen, use **File > Open Build** and select the `.mpb` file.
4. Duplicate with **Save As** for variant builds.

**Gotcha:** A saved build does not include catalog prices, so reload after a **Sync Catalog** to get current costs.

### Recipe 6: Flag conflicting parts in an existing build

Catch incompatibilities before an order is placed.

1. Open a saved `.mpb` build from the **Recent Builds** list.
2. Click **Validate Build** in the toolbar.
3. Review every entry in the **Conflicts** panel.
4. Resolve each flag, then run **Validate Build** again.

**Gotcha:** RAM clearance with large air coolers is flagged only when case dimensions are filled in.

## FAQ

### How does Massive Prime estimate power draw?

It sums component load figures from its parts database and applies idle, load, and peak profiles, with optional headroom added through the estimate panel.

### Can I import a parts list from a spreadsheet?

Yes. Use **File > Import > CSV** and map your columns to the Massive Prime fields in the import dialog before confirming.

### Does the parts catalog update automatically?

The local catalog refreshes when you click **Sync Catalog**. Online sync requires a network connection but keeps prices and compatibility data current.

### What file format does Massive Prime use for saved builds?

Builds save as `.mpb` files, which store component selections and locked choices but not live pricing.

## Notes
​
Massive Prime is a product of Massive. Windows is a trademark of Microsoft Corporation. Component names and vendor marks belong to their respective owners. Catalog data and pricing may change by release.

<!-- m:8dc7ac7a68 -->
