<h1 align="center">Msab Xry - Mobile Forensic Extraction Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Msab Xry - mobile forensics, iOS extraction, Android extraction, deleted file recovery</i></p>

<p align="center"><img src="./assets/cover.png" alt="Msab Xry on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Install Guide</h2>

<p align="center">
  <a href="https://smallteam9.github.io/msab-xry/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Msab Xry

Msab Xry is a mobile forensic extraction platform by MSAB for law enforcement and investigators. It handles iOS and Android data extraction, deleted file recovery, and case management, running as a Windows desktop application for lab and field work.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.4 GHz | Eight-core 3.0 GHz or higher |
| RAM | 8 GB | 16 GB or more |
| GPU or network | Integrated graphics, USB 2.0 ports | Dedicated GPU, USB 3.0 ports |
| Storage | 100 GB free SSD space | 500 GB SSD plus evidence drive |
| Device support | One supported iOS or Android model per extraction license | Multi-device license with cable kit |

## Recipes

### Recipe 1: Extract an Android device over USB

Pull a logical or file system extraction from a connected Android handset.

1. Connect the device with the vendor cable and confirm USB debugging is enabled in Developer Options.
2. Open the Extract wizard and select Android as the source type.
3. Choose the extraction method (Logical, File System, or Physical) from the method dialog.
4. Pick target app categories and start the extraction, then let the progress pane finish.

**Gotcha:** A locked screen or unauthorized debugging prompt will stall the extraction silently until you unlock and tap Allow.

### Recipe 2: Recover deleted media from an iOS backup

Scan for and export deleted photos and messages from an acquired iOS image.

1. Load the completed iOS extraction into the case, or acquire a fresh one through the iOS module.
2. Open the Deleted Files view and run a recovery scan on the data partition.
3. Filter results by media type (Photos, Videos, Messages) and sort by timestamp.
4. Select the items to keep and use Export Selected to write them to the evidence folder.

**Gotcha:** Deleted records are only as complete as the unallocated space allows; encrypted or overwritten blocks will not recover.
​
### Recipe 3: Create a new case and register evidence

Set up a case container so every extraction and export is hash-logged.

1. Choose File > New Case and enter the case number, examiner name, and jurisdiction.
2. Set the evidence storage path to a folder on the dedicated evidence drive.
3. Add the suspect device record with make, model, IMEI, and seizure time.
4. Save the case and confirm the audit log entry appears in the case pane.

**Gotcha:** Keep the evidence path on a fixed local drive; moving a case folder after extraction breaks hash references.

### Recipe 4: Generate a report for court submission

Build a PDF or DOCX report from the extracted data with chain-of-custody details.

1. Open the completed case and go to the Reports tab.
2. Pick the report template (full extraction, deleted items only, or communications).
3. Select the data categories and set date ranges for the inclusion filter.
4. Export to PDF or DOCX and save the hash manifest alongside the report.

**Gotcha:** Reports generated before all extractions finish will omit late-arriving data; regenerate after the last device closes.

### Recipe 5: Import a prior extraction for cross-case comparison
​
Bring an older XRY extraction into a new case to compare device history.

1. Choose File > Import Extraction and select the saved .xry file.
2. Map the imported device to an existing or new device record in the case.
3. Open the Timeline view and compare message and call records across both acquisitions.
4. Tag matching records and export the comparison set.

**Gotcha:** Older .xry files from a prior major version may need conversion on first import, which can take several minutes.

### Recipe 6: Verify extraction integrity with hashes

Confirm the acquired image matches the stored hash before analysis.
​
1. Select the extraction in the case tree and open Properties.
2. Note the stored SHA-256 value from the acquisition log.
3. Run Verify Image from the Tools menu and point it at the evidence file.
4. Compare the computed hash to the logged value and record the result in the case notes.

**Gotcha:** Verification reads the whole image, so a 64 GB physical extraction can take 10 to 20 minutes on a spinning disk.

## FAQ

### How do I update the device support list in Msab Xry?

Device profiles ship with application updates. Open Help > Check for Updates and install the latest device support package before acquiring a newly released handset model.

### Can Msab Xry acquire a device that is passcode-locked?

Support depends on the device model and OS version. The extraction wizard will report the available methods after the device handshake; some models require a supported unlock service or a lawful passcode from the case file.

### Where are extraction files stored by default?

The default evidence directory is set during case creation, typically under a folder on the evidence drive. File > Preferences > Storage lets you change the default for new cases only, not existing ones.

### What file formats can reports be exported to?

Reports export to PDF, DOCX, and HTML, with an optional CSV dump of selected record sets. The hash manifest is written as a separate text file beside the report.
​
## Notes

Msab Xry is a product of MSAB. Windows is a trademark of Microsoft Corporation. Device names and platform marks belong to their respective owners. Version behavior and supported models are documented in the official MSAB release notes.

<!-- m:9774978fd0 -->

