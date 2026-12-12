<h1 align="center">Panic Nova - Native Code Editor on Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat" alt="Version 2026"></p>

<p align="center"><i>Panic Nova - syntax highlighting, project search, split-pane editing, code editor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Panic Nova on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Windows Install Guide</h2>

<p align="center">
  <a href="https://hverma60.github.io/panic-nova/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Panic Nova

Panic Nova is a native code editor from Panic Inc. built for the Windows desktop, with syntax highlighting, project-wide search, and split-pane editing aimed at Mac and iOS developers working across platforms.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 11 capable | DirectX 12 capable |
| Storage | 500 MB free | 2 GB free (SSD) |
| Languages | Swift, Objective-C basics | Swift, Objective-C, web stack |

## Recipes

### Recipe 1: Open a folder as a project

Load an existing codebase so Nova indexes files for search and navigation.

1. Choose File > Open Folder from the menu bar.
2. Select the project root folder in the dialog and click Select Folder.
3. Confirm the sidebar shows the file tree and the tab bar is empty.
4. Press Ctrl+P and type a filename to verify indexing finished.

**Gotcha:** Opening a parent folder that contains build artifacts can slow indexing, so exclude output directories in Project Settings.

### Recipe 2: Find text across the whole project

Locate a symbol or string everywhere in the workspace.

1. Press Ctrl+Shift+F to open the project search pane.
2. Type the search term and toggle the case-sensitive button if needed.
3. Expand a result row to preview the matching line in context.
4. Click a result to jump to that file and line.

**Gotcha:** Search respects your excluded folders, so a term inside an ignored build directory will not appear in results.

### Recipe 3: Set up split-pane editing

View two files side by side while refactoring.

1. Open the first file in a tab.
2. Choose View > Split Editor Right (or drag the tab to the right edge).
3. Click the new pane and open the second file from the sidebar.
4. Drag the divider to resize the panes.

**Gotcha:** Each pane keeps its own tab set, so closing one pane hides its tabs rather than closing the files.

### Recipe 4: Configure syntax highlighting for a file type

Apply the right grammar to an extension Nova does not recognize by default.

1. Open the file and click the language name in the status bar.
2. Pick the correct language from the popup list.
3. Choose Nova > Settings > Languages to set a default for that extension.
4. Reopen the file to confirm the grammar sticks.

**Gotcha:** Changing the language for one file does not change the default, so set the extension mapping separately in Settings.
​
### Recipe 5: Run a build task from the toolbar

Trigger your project build without leaving the editor.

1. Choose Project > Edit Tasks to open the task configuration.
2. Add a new task, set its command, and save it.
3. Select the task in the toolbar dropdown.
4. Click Run and watch output in the bottom panel.

**Gotcha:** Tasks run with the project root as the working directory, so use relative paths in your command.

### Recipe 6: Save and reopen a workspace layout

Restore tabs and panes for a project you return to often.

1. Arrange your tabs and split panes as you want them.
2. Choose File > Save Workspace and give it a name.
3. Close the project.
4. Reopen it and pick the saved workspace from File > Open Workspace.

**Gotcha:** A saved workspace stores file references, not file contents, so moving files on disk breaks the layout.

## FAQ

### Does Nova support Swift and Objective-C syntax highlighting?

Yes, Nova ships with grammars for Swift, Objective-C, and common web languages, and you can assign a grammar per file from the status bar.

### Can I connect Nova to a remote server over SFTP?

Nova supports publishing and remote file access through its server connections, configured under Nova > Settings > Servers.

### How does project search handle large repositories?

Search indexes the folders you include and skips excluded ones, so tuning exclusions in Project Settings keeps results fast on big trees.

### Can I use Nova alongside Xcode on a Mac?

Nova edits the same source files, so you can keep Xcode for builds and simulators while using Nova for editing and project search.

## Notes

Panic Nova is a product of Panic Inc. Windows is a trademark of Microsoft Corporation. Swift and Objective-C are referenced as languages supported by the editor; all trademarks belong to their respective owners.

<!-- m:35ff654595 -->
