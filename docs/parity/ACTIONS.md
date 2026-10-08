# LTspice action parity

Every LTspice menu item, right-click menu entry, toolbar button, keyboard shortcut, mouse gesture and Settings tab, and the TurboSpice command that does the same thing. This file is generated from `app/src/commands/ltspiceActions.ts` by `app/src/app/menuSpec.test.ts`: edit the table there and run `UPDATE_ACTIONS=1 pnpm test menuSpec`. The test fails if this file is stale, if an action is listed twice, or if the number of unmapped actions goes up.

**Status.** *done*: the command is registered and reachable from a menu, the ribbon or a right-click menu (keys: bound to the same key in both presets). *partial*: registered but not everywhere LTspice has it, or behaviour incomplete. *planned*: the command id is reserved and its owner workstream implements it; menus show it as soon as it is registered. *excluded*: deliberately not reproduced, with the reason. *unmapped*: no plan yet.

**Totals:** 435 actions · 391 done · 3 partial · 24 planned · 17 excluded · 0 unmapped.

**Keys.** The key columns are LTspice's own two sets, which the *LTspice 26* and *LTspice classic (XVII/IV)* keyboard profiles reproduce (checked by `commands/profiles.test.ts`). The default *TurboSpice* profile keeps the LTspice 26 keys and adds the platform's conventions (⇧⌘Z / Ctrl+Y redo, Select All, ⌘Q / Ctrl+Q, Ctrl+F4 on Windows); the *KiCad (eeschema)* profile maps our commands to KiCad's hotkeys. On macOS, `Ctrl` means ⌘ and `Control` is the physical ⌃ key. Chords macOS reserves are remapped there: `Ctrl+Space` (Spotlight) becomes ⇧⌘Space and `Ctrl+H` (Hide) becomes ⌃H. Next/previous tab use ⌃Tab / ⌃⇧Tab and ⇧⌘] / ⇧⌘[.

## Remaining gaps

Every LTspice action that isn't fully reproduced yet (27), from the tables below. *partial* means it works but not everywhere LTspice has it; *planned* means there is no equivalent yet.

| Kind | Where | LTspice action | Status | Owner | Notes |
|---|---|---|---|---|---|
| Menu items | Waveform › File | Convert to Fast Access | planned | waveform | P1-48 lazy loading may make this unnecessary. |
| Menu items | Schematic › Tools | Export Netlist | planned | netlist-hier |  |
| Menu items | Symbol › Tools | Copy bitmap to Clipboard | planned | render |  |
| Menu items | Schematic › Edit | Draw › Line Style | planned | edit |  |
| Menu items | Schematic › View | Bill of Materials › Show on Schematic | planned | components |  |
| Menu items | Schematic › View | Bill of Materials › Paste to clipboard | planned | components |  |
| Menu items | Schematic › View | Efficiency Report › Show on Schematic | planned | simulate |  |
| Menu items | Schematic › View | Efficiency Report › Paste to clipboard | planned | simulate |  |
| Menu items | Schematic › View | Visible Traces | planned | waveform |  |
| Menu items | Schematic › View | Autorange Y-axis | planned | waveform |  |
| Menu items | Schematic › View | Marching Waves › (Re-)Start | planned | simulate |  |
| Menu items | Schematic › View | Marching Waves › Pause | planned | simulate |  |
| Menu items | Schematic › View | Set Probe Reference | partial | simulate | Only from the net right-click menu (Set as Probe Reference); no View-menu command yet. |
| Menu items | Schematic › Simulate | Efficiency Calculation › Mark Start | planned | simulate |  |
| Menu items | Schematic › Simulate | Efficiency Calculation › Mark End | planned | simulate |  |
| Menu items | Netlist editor | View › Set Font... | planned | netlist-hier |  |
| Menu items | Netlist editor | View › Tabstop Width | planned | netlist-hier |  |
| Menu items | Waveform › Plot Settings | Notes & Annotations › Line Style/Color | planned | waveform |  |
| Menu items | Symbol editor | View › Zoom In | planned | netlist-hier |  |
| Right-click menus | Right-click › schematic | View › Show .op Data Flags | planned | simulate |  |
| Right-click menus | Right-click › waveform | Notes › Draw Nyquist Unit Circle | planned | waveform |  |
| Toolbar buttons | Toolbar | Pick Visible Traces | planned | waveform |  |
| Keyboard shortcuts | Waveform keys | Annotation Line Style/Color | planned | waveform |  |
| Mouse gestures | Schematic | Draw a wire through a part to insert it in series | partial | edit |  |
| Mouse gestures | Schematic | Right-click a part's text: edit that attribute | partial | components |  |
| Mouse gestures | Schematic | Ctrl while placing graphics: no grid snap | planned | edit | Gap: graphics always snap to the grid. |
| Settings tabs and dialogs | Tools › Settings | Netlist Options | planned | netlist-hier | Gap: no pane yet for netlist options (alphabetical order, include path style); the generated netlist follows LTspice defaults. |

## Menu items

| Where | LTspice action | Our command | Status | Owner | Test / notes |
|---|---|---|---|---|---|
| File (all editors) | New Schematic | `file.new` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | New Symbol | `file.newSymbol` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Open... | `file.open` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Open Examples... | `file.openExamples` | done | platform | e2e platform.spec: examples gallery |
| File (all editors) | New Library › Capacitor |  | excluded |  | LTspice component-database editors (.cap/.ind/.res lists) are not reproduced; parts come from model libraries and the part pickers. |
| File (all editors) | New Library › Inductor |  | excluded |  | See New Library › Capacitor. |
| File (all editors) | New Library › Resistor |  | excluded |  | See New Library › Capacitor. |
| File (all editors) | Save | `file.save` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Save As... | `file.saveAs` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Close | `file.close` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Print... | `file.print` | done | platform | e2e platform.spec: print dialog |
| File (all editors) | Print Preview | `file.printPreview` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Print Setup... | `file.print` | done | platform | menuSpec.test (registered, in a menu) · Paper and orientation are in the Print dialog. |
| File (all editors) | Print Monochrome | `file.printMonochrome` | done | platform | menuSpec.test (registered, in a menu) |
| File (all editors) | Recent File (MRU list) | `file.clearRecent` | done | platform | menuSpec.test (registered, in a menu) · File › Open Recent submenu; Clear Recent. |
| File (all editors) | Exit | `file.exit` | done | platform | menuSpec.test (registered, in a menu) · Windows and Linux; macOS uses TurboSpice › Quit. |
| Waveform › File | Export data as text | `wave.exportCsv` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › File | Execute .MEAS Script | `sim.runMeasFile` | done | simulate | menuSpec.test (registered, in a menu) · Runs a .meas file against the open waveform (also Measurements › Run .meas file…). |
| Waveform › File | Convert to Fast Access | `wave.convertFastAccess` | planned | waveform | menuSpec.test (registered, in a menu) · P1-48 lazy loading may make this unnecessary. |
| View (all editors) | Toolbar | `view.toolbar` | done | platform | menuSpec.test (registered, in a menu) |
| View (all editors) | Status Bar | `view.statusbar` | done | platform | menuSpec.test (registered, in a menu) |
| View (all editors) | Window Tabs | `view.windowTabs` | done | platform | menuSpec.test (registered, in a menu) |
| Tools (all editors) | Settings | `app.settings` | done | platform | menuSpec.test (registered, in a menu) |
| Tools (all editors) | Color Preferences | `app.colorPreferences` | done | render | menuSpec.test (registered, in a menu) · Opens the Colors settings pane (P1-04). |
| Tools (all editors) | Configure Third-Party AI Assistants... | `app.connectAi` | done | platform | menuSpec.test (registered, in a menu) |
| Tools (all editors) | Update components |  | excluded |  | Downloads ADI's component library; TurboSpice ships its own and reads an installed LTspice library in place. |
| Schematic › Tools | Copy bitmap to Clipboard | `sch.copyImage` | done | render | menuSpec.test (registered, in a menu) |
| Schematic › Tools | Write image to .emf file | `sch.exportPng` | done | render | menuSpec.test (registered, in a menu) · PNG and SVG (sch.exportSvg) instead of EMF. |
| Schematic › Tools | Export Netlist | `sch.exportPcbNetlist` | planned | netlist-hier | menuSpec.test (registered, in a menu) |
| Waveform › Tools | Copy Graph Image to Clipboard | `wave.copyImage` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Tools | Write image to .emf file | `wave.exportPng` | done | waveform | menuSpec.test (registered, in a menu) · PNG and SVG (wave.exportSvg) instead of EMF. |
| Symbol › Tools | Copy bitmap to Clipboard | `sym.copyImage` | planned | render | menuSpec.test (registered, in a menu) |
| Window (all editors) | Tile Horizontally | `window.tileH` | done | platform | menuSpec.test (registered, in a menu) |
| Window (all editors) | Tile Vertically | `window.tileV` | done | platform | menuSpec.test (registered, in a menu) |
| Window (all editors) | Cascade | `window.cascade` | done | platform | menuSpec.test (registered, in a menu) · Tabs replace overlapping MDI windows: Cascade merges every pane back into one tab strip. |
| Window (all editors) | Close Everything | `window.closeAll` | done | platform | menuSpec.test (registered, in a menu) |
| Window (all editors) | Arrange Icons |  | excluded |  | No minimised MDI windows to arrange: documents are tabs. |
| Help (all editors) | LTspice Help | `help.contents` | done | platform | e2e platform.spec: F1 help |
| Help (all editors) | Keyboard Shortcut Cheat Sheet | `help.cheatSheet` | done | platform | e2e platform.spec: cheat sheet |
| Help (all editors) | Get Support on EngineerZone | `help.website` | done | platform | menuSpec.test (registered, in a menu) · Links to Analog Devices' web services; TurboSpice has its own project page (Help › TurboSpice on the Web). |
| Help (all editors) | Go to Analog.com |  | excluded |  | Links to Analog Devices' web services; TurboSpice has its own project page (Help › TurboSpice on the Web). |
| Help (all editors) | Go to myAnalog |  | excluded |  | Links to Analog Devices' web services; TurboSpice has its own project page (Help › TurboSpice on the Web). |
| Help (all editors) | Show Model Change Log |  | excluded |  | ADI's model library change log; we don't ship ADI models. |
| Help (all editors) | Show LTspice Change Log |  | excluded |  | LTspice's own release notes. |
| Help (all editors) | Check for LTspice updates... |  | excluded |  | Updates come with the TurboSpice release; no update server. |
| Help (all editors) | About LTspice | `help.about` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Undo | `sch.undo` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Redo | `sch.redo` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Text | `sch.comment` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | SPICE Directive | `sch.directive` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Configure SPICE Analysis | `sch.configureAnalysis` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Resistor | `sch.resistor` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Capacitor | `sch.capacitor` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Inductor | `sch.inductor` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Diode | `sch.diode` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Component | `sch.component` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Rotate | `sch.rotate` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Mirror | `sch.mirror` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Draw Wire | `sch.wire` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Label Net | `sch.netname` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Place GND | `sch.ground` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Place BUS tap | `sch.busTap` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Delete | `sch.delete` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Duplicate | `sch.duplicate` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Move | `sch.move` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Stretch | `sch.drag` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Paste | `sch.paste` | done | edit | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Cut (delete mode) | `sch.cut` | done | edit | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Copy (duplicate mode) | `sch.duplicate` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Draw › Line | `sch.drawLine` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Draw › Rectangle | `sch.drawRect` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Draw › Ellipse | `sch.drawCircle` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Draw › Arc | `sch.drawArc` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Edit | Draw › Line Style | `sch.lineStyle` | planned | edit | menuSpec.test (registered, in a menu) |
| Schematic › Hierarchy | Open or Generate this Sheet's Symbol | `sch.openSheetSymbol` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Hierarchy | Create a New Blank Symbol | `file.newSymbol` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Hierarchy | Create a New Blank Sheet | `file.new` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Hierarchy | Generate Subckt Netlist | `sch.exportSubckt` | done | netlist-hier | menuSpec.test (registered, in a menu) · Hierarchy › Export as Subcircuit… |
| Schematic › View | Zoom Area | `sch.zoomArea` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Zoom Back | `sch.zoomBack` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Zoom to Fit | `sch.zoomFit` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Recenter | `sch.recenter` | done | edit | menuSpec.test (registered, in a menu) |
| Schematic › View | Show Grid | `sch.grid` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Mark Unconn. Pins | `sch.unconnPins` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Mark Anchors | `sch.anchors` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Bill of Materials › Show on Schematic | `sch.bomShow` | planned | components | menuSpec.test (registered, in a menu) |
| Schematic › View | Bill of Materials › Paste to clipboard | `sch.bomCopy` | planned | components | menuSpec.test (registered, in a menu) |
| Schematic › View | Efficiency Report › Show on Schematic | `sch.effReportShow` | planned | simulate | menuSpec.test (registered, in a menu) |
| Schematic › View | Efficiency Report › Paste to clipboard | `sch.effReportCopy` | planned | simulate | menuSpec.test (registered, in a menu) |
| Schematic › View | Update and View SPICE Netlist | `view.netlist` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | SPICE Output Log | `view.log` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › View | Visible Traces | `sch.visibleTraces` | planned | waveform | menuSpec.test (registered, in a menu) |
| Schematic › View | Autorange Y-axis | `sch.autorangeY` | planned | waveform | menuSpec.test (registered, in a menu) |
| Schematic › View | Marching Waves › (Re-)Start | `sim.marchStart` | planned | simulate | menuSpec.test (registered, in a menu) |
| Schematic › View | Marching Waves › Pause | `sim.marchPause` | planned | simulate | menuSpec.test (registered, in a menu) |
| Schematic › View | Set Probe Reference | `sch.probeReference` | partial | simulate | menuSpec.test (registered, in a menu) · Only from the net right-click menu (Set as Probe Reference); no View-menu command yet. |
| Schematic › Simulate | Run/Pause | `sim.run` | done | platform | menuSpec.test (registered, in a menu) · Pause/Resume is P1-30 (simulate). |
| Schematic › Simulate | Stop | `sim.stop` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Simulate | Clear Waveforms | `sch.resetT0` | done | platform | menuSpec.test (registered, in a menu) |
| Schematic › Simulate | Efficiency Calculation › Mark Start | `sch.effMarkStart` | planned | simulate | menuSpec.test (registered, in a menu) |
| Schematic › Simulate | Efficiency Calculation › Mark End | `sch.effMarkEnd` | planned | simulate | menuSpec.test (registered, in a menu) |
| Netlist editor | Edit › Undo | `net.undo` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | Edit › Redo | `net.redo` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | View › SPICE Output Log | `view.log` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | View › Find | `net.find` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | View › Go to line No. | `net.gotoLine` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | View › Set Font... | `net.setFont` | planned | netlist-hier | menuSpec.test (registered, in a menu) |
| Netlist editor | View › Tabstop Width | `net.tabWidth` | planned | netlist-hier | menuSpec.test (registered, in a menu) |
| Netlist editor | Simulate › Run/Pause | `sim.run` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | Simulate › Stop | `sim.stop` | done | platform | menuSpec.test (registered, in a menu) |
| Netlist editor | Simulate › Clear Waveforms | `sim.clearWaveforms` | done | simulate | menuSpec.test (registered, in a menu) |
| Waveform › View | Zoom Area | `wave.zoomArea` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › View | Zoom Back | `wave.zoomBack` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › View | Zoom to Fit | `wave.zoomFit` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › View | Recenter | `wave.recenter` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › View | SPICE Output Log | `view.log` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › View | FFT | `wave.fft` | done | waveform | menuSpec.test (registered, in a menu) · P0-13 adds the FFT dialog. |
| Waveform › Plot Settings | Visible Traces | `wave.visibleTraces` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Add trace | `wave.addTrace` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Delete Traces | `wave.deleteMode` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Select Steps | `wave.selectSteps` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Place Cursor on Active Trace | `wave.placeCursor` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Clear All Cursors | `wave.clearCursors` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Redraw | `wave.redraw` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Add Plot Pane Above Active Pane | `wave.addPaneAbove` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Add Plot Pane Below Active Pane | `wave.addPaneBelow` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Move Active Pane Up | `wave.movePaneUp` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Move Active Pane Down | `wave.movePaneDown` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Delete Active Pane | `wave.deletePane` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Sync. Horiz. Axes | `wave.syncX` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Grid | `wave.grid` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Reset Colors | `wave.resetColors` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Mark Data Points | `wave.markPoints` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Eye Diagram › Enable | `wave.eye` | done | waveform | menuSpec.test (registered, in a menu) · One Eye Diagram… dialog enables it and sets its properties. |
| Waveform › Plot Settings | Eye Diagram › Properties | `wave.eye` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Undo | `wave.undo` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Redo | `wave.redo` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Autorange Y-axis | `wave.autorangeY` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Manual Limits | `wave.manualLimits` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Autoranging | `wave.autorange` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Label Curs. Pos. | `wave.labelCursor` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Annotate Phase Margin | `wave.margins` | done | waveform | menuSpec.test (registered, in a menu) · One command marks both margins. |
| Waveform › Plot Settings | Notes & Annotations › Annotate Gain Margin | `wave.margins` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Annotate Steps | `wave.annotateSteps` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Place Text | `wave.placeText` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Draw Arrow | `wave.drawArrow` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Draw Line | `wave.drawLine` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Draw Box | `wave.drawBox` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Draw Ellipse | `wave.drawEllipse` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Line Style/Color | `wave.lineStyle` | planned | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Move | `wave.move` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Notes & Annotations › Stretch | `wave.stretch` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Save Plot Settings As... | `wave.savePlt` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Open Plot Settings File... | `wave.openPlt` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Reload Plot Settings | `wave.reloadPlt` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Plot Settings | Edit Plot Defs File | `wave.plotDefs` | done | waveform | menuSpec.test (registered, in a menu) |
| Waveform › Simulation | Run/Pause | `sim.run` | done | platform | menuSpec.test (registered, in a menu) |
| Waveform › Simulation | Stop | `sim.stop` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Undo | `sym.undo` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Redo | `sym.redo` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Attributes › Edit Attributes | `sym.attributes` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Attributes › Attribute Window | `sym.attrWindow` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Add Pin/Port | `sym.addPin` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Move | `sym.move` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Stretch | `sym.drag` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Rotate | `sym.rotate` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Mirror | `sym.mirror` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Delete | `sym.delete` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Edit › Duplicate | `sym.duplicate` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Hierarchy › Open Schematic | `sym.openSheet` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Draw › Line | `sym.drawLine` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Draw › Rect | `sym.drawRect` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Draw › Ellipse | `sym.drawCircle` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Draw › Arc | `sym.drawArc` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | Draw › Line Style | `sym.lineStyle` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Symbol editor | Draw › Text | `sym.text` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | View › Zoom In | `sym.zoomIn` | planned | netlist-hier | menuSpec.test (registered, in a menu) |
| Symbol editor | View › Zoom to Fit | `sym.zoomFit` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | View › Zoom Out | `sym.zoomBack` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | View › Anchor Points | `sym.anchors` | done | platform | menuSpec.test (registered, in a menu) |
| Symbol editor | View › Pin Table | `sym.pinTable` | done | platform | menuSpec.test (registered, in a menu) |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Edit › Insert |  | excluded |  | LTspice's component-database list editors are not reproduced; text libraries open in the netlist editor. |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Edit › Delete |  | excluded |  | LTspice's component-database list editors are not reproduced; text libraries open in the netlist editor. |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Edit › Modify |  | excluded |  | LTspice's component-database list editors are not reproduced; text libraries open in the netlist editor. |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Edit › Add |  | excluded |  | LTspice's component-database list editors are not reproduced; text libraries open in the netlist editor. |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Edit › Sort+Unique |  | excluded |  | LTspice's component-database list editors are not reproduced; text libraries open in the netlist editor. |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Undo (text libraries) | `net.undo` | done | platform | menuSpec.test (registered, in a menu) · Text libraries (.dio, .mos…) open in the netlist editor. |
| Component library editors (.cap .ind .res .bead .dio .mos .bjt .jft) | Redo (text libraries) | `net.redo` | done | platform | menuSpec.test (registered, in a menu) |

## Right-click menus

| Where | LTspice action | Our command | Status | Owner | Test / notes |
|---|---|---|---|---|---|
| Right-click › empty window | Tile/Cascade/Close Everything/New/Open/Print/Recent/Exit | `window.closeAll` | done | platform | menuSpec.test (registered, in a menu) · contextMenuFor('workspace'): right-click the tab strip or the empty workspace. |
| Right-click › empty window | Exit | `file.exit` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › schematic | View › Show .op Data Flags | `sch.showOpFlags` | planned | simulate | menuSpec.test (registered, in a menu) |
| Right-click › schematic | Draft › .op Data Label | `sch.opLabel` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › schematic | Float Window | `window.float` | done | platform | e2e platform.spec: float window |
| Right-click › schematic | (whole menu) |  | done | edit | Right-click empty space, a wire, a part, a text or a label (schematic/contextMenus.ts); Shift+right-click a part for its symbol menu. |
| Right-click › schematic | Edit the selected object (ours) | `sch.editSelection` | done | edit | menuSpec.test (registered, in a menu) |
| Right-click › wire/net | Highlight Net | `sch.highlightNet` | done | edit | menuSpec.test (registered, in a menu) · In the net menu (not a separate command). |
| Right-click › wire/net | Mark Reference | `sch.markReference` | done | simulate | menuSpec.test (registered, in a menu) · Set as / Clear Probe Reference in the net menu. |
| Right-click › wire/net | Place .op Data Label | `sch.opLabel` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › wire/net | Delete Net | `sch.deleteNet` | done | edit | menuSpec.test (registered, in a menu) · In the net menu (not a separate command). |
| Right-click › waveform | Zoom to Fit | `wave.zoomFit` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Autorange Y-axis | `wave.autorangeY` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | View › Grid | `wave.grid` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | View › Mark Data Points | `wave.markPoints` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | View › Visible Traces | `wave.visibleTraces` | done | waveform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | View › Select Steps | `wave.selectSteps` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | View › FFT | `wave.fft` | done | waveform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Add Traces | `wave.addTrace` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Place Cursor on Active Trace | `wave.placeCursor` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Add Plot Pane Above | `wave.addPaneAbove` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Add Plot Pane Below | `wave.addPaneBelow` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Move Plot Pane Up | `wave.movePaneUp` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Move Plot Pane Down | `wave.movePaneDown` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Delete this Pane | `wave.deletePane` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Notes › Annotate Phase Margin | `wave.margins` | done | waveform | menuSpec.test (registered, in a menu) · One command marks both margins. |
| Right-click › waveform | Notes › Annotate Gain Margin | `wave.margins` | done | waveform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Notes › Draw Nyquist Unit Circle | `wave.nyquistCircle` | planned | waveform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Edit › Duplicate | `wave.duplicate` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | Waveform Settings | `wave.settings` | done | waveform | menuSpec.test (registered, in a menu) |
| Right-click › waveform | (whole menu) |  | done | waveform | Right-click the plot (pane menu) or a trace name (trace menu). |
| Right-click › netlist | Open .inc/.lib File | `net.openInclude` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Create Symbol | `net.createSymbol` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Help me Edit › Analysis Command | `net.helpAnalysis` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Help me Edit › .inc/.lib Statement | `net.helpInclude` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Help me Edit › .step Command | `net.helpStep` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Help me Edit › .meas Statement | `net.helpMeas` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Help me Edit › .ic/.param/etc. Statement | `net.helpStatement` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Generate Expanded Listing | `net.expandedListing` | done | netlist-hier | menuSpec.test (registered, in a menu) |
| Right-click › netlist | Cut / Copy / Paste |  | done | platform | Native text clipboard items. |
| Right-click › log / text window | Find | `net.find` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › log / text window | Close | `file.close` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › SPICE log | Plot .step'ed .meas data | `sim.plotMeas` | done | simulate | menuSpec.test (registered, in a menu) |
| Right-click › generated netlist | Edit as Independent Netlist | `net.editAsNetlist` | done | simulate | menuSpec.test (registered, in a menu) · P1-38. |
| Right-click › directive dialog | Paste |  | done | platform | Text fields use the native clipboard. |
| Right-click › Settings › Search Paths | Browse |  | done | platform | Browse… buttons in Settings › Search Paths. |
| Right-click › Settings › Search Paths | Disable |  | done | platform | A checkbox per folder in Settings › Search Paths. |
| Right-click › recent file | Open this file | `recent.open` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › recent file | Show in folder | `recent.reveal` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › recent file | Remove from this list | `recent.remove` | done | platform | menuSpec.test (registered, in a menu) |
| Right-click › document tab | Close / Close Others / Copy Path / Reveal / Split Right (ours) | `tab.closeOthers` | done | platform | menuSpec.test (registered, in a menu) · Beyond LTspice (P2-67). |

## Toolbar buttons

| Where | LTspice action | Our command | Status | Owner | Test / notes |
|---|---|---|---|---|---|
| Toolbar | Settings (gear) | `app.settings` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | New Schematic | `file.new` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Open | `file.open` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Save | `file.save` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Print | `file.print` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Configure Analysis | `sch.configureAnalysis` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Run | `sim.run` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Halt | `sim.stop` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Tile Vertically | `window.tileV` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Tile Horizontally | `window.tileH` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Cascade | `window.cascade` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Zoom to rectangle | `sch.zoomArea` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Zoom back | `sch.zoomBack` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Zoom to Fit | `sch.zoomFit` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Autorange | `wave.autorangeY` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Pick Visible Traces | `sch.visibleTraces` | planned | waveform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Wire | `sch.wire` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Ground | `sch.ground` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Voltage Source | `sch.voltage` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Current Source | `sch.current` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Resistor | `sch.resistor` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Capacitor | `sch.capacitor` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Inductor | `sch.inductor` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Diode | `sch.diode` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Component | `sch.component` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Label Net | `sch.netname` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Text | `sch.comment` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | SPICE Directive | `sch.directive` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Delete Mode | `sch.delete` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Duplicate Mode | `sch.duplicate` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Move Mode | `sch.move` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Stretch Mode | `sch.drag` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Rotate | `sch.rotate` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Mirror | `sch.mirror` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Undo | `sch.undo` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Redo | `sch.redo` | done | platform | menuSpec.test (registered, in the ribbon) |
| Toolbar | Find | `edit.find` | done | platform | menuSpec.test (registered, in the ribbon) · Schematic find is P1-15 (edit). |
| Toolbar | AI Assistant | `app.connectAi` | done | platform | menuSpec.test (registered, in the ribbon) · LTspice opens its own assistant; ours connects your assistant over MCP. |

## Keyboard shortcuts

| Where | LTspice action | LTspice 26 key | Classic key | Our command | Status | Owner | Test / notes |
|---|---|---|---|---|---|---|---|
| Global accelerators | LTspice Help | `F1` | `F1` | `help.contents` | done | platform | menuSpec.test (preset binding) |
| Global accelerators | LTspice Help | `Shift+F1` | `Shift+F1` | `help.contents` | done | platform | menuSpec.test (preset binding) |
| Global accelerators | Find | `Ctrl+F` | `Ctrl+F` | `edit.find` | done | platform | menuSpec.test (preset binding) |
| Global accelerators | New Schematic | `Ctrl+N` | `Ctrl+N` | `file.new` | done | platform | menuSpec.test (preset binding) |
| Global accelerators | Open | `Ctrl+O` | `Ctrl+O` | `file.open` | done | platform | menuSpec.test (preset binding) |
| Global accelerators | Save | `Ctrl+S` | `Ctrl+S` | `file.save` | done | platform | menuSpec.test (preset binding) |
| Global accelerators | Print | `Ctrl+P` | `Ctrl+P` | `file.print` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | New Schematic | `Ctrl+N` | `Ctrl+N` | `file.new` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Open | `Ctrl+O` | `Ctrl+O` | `file.open` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Save | `Ctrl+S` | `Ctrl+S` | `file.save` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Save As | `Ctrl+Shift+S` | `Ctrl+Shift+S` | `file.saveAs` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Close File | `Ctrl+W` | `Ctrl+W` | `file.close` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Print | `Ctrl+P` | `Ctrl+P` | `file.print` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Search | `Ctrl+F` | `Ctrl+F` | `edit.find` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Configure Analysis | `A` | — | `sch.configureAnalysis` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Run/Pause Simulation | `Alt+R` | — | `sim.run` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Stop Simulation | `Alt+S` | `Ctrl+H` | `sim.stop` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | View SPICE Log | `Ctrl+L` | `Ctrl+L` | `view.log` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Zoom Area | `Z` | `Ctrl+Z` | `sch.zoomArea` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Zoom Out | `Shift+Z` | `Ctrl+B` | `sch.zoomBack` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Zoom to Fit | `Space` | `Space` | `sch.zoomFit` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Draw Wire | `W` | `F3` | `sch.wire` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Ground | `G` | `G` | `sch.ground` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Voltage Source | `V` | `V` | `sch.voltage` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Current Source | `I` | `I` | `sch.current` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Resistor | `R` | `R` | `sch.resistor` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Capacitor | `C` | `C` | `sch.capacitor` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Inductor | `L` | `L` | `sch.inductor` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Diode | `D` | `D` | `sch.diode` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Component | `P` | `F2` | `sch.component` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Netname | `N` | `F4` | `sch.netname` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place Comment Text | `T` | `T` | `sch.comment` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place SPICE Directive | `.` | `S` | `sch.directive` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Move Mode | `M` | `F7` | `sch.move` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Stretch Mode | `S` | `F8` | `sch.drag` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Rotate | `Ctrl+R` | `Ctrl+R` | `sch.rotate` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Mirror | `Ctrl+E` | `Ctrl+E` | `sch.mirror` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Delete Mode | `Backspace` | `F5` | `sch.delete` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Duplicate Mode | `Ctrl+C` | `F6` | `sch.duplicate` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Undo | `Ctrl+Z` | `F9` | `sch.undo` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Redo | `Ctrl+Shift+Z` | `Shift+F9` | `sch.redo` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Draw Lines | — | — | `sch.drawLine` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Draw Rectangles | — | — | `sch.drawRect` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Draw Circles | — | — | `sch.drawCircle` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Draw Arcs | — | — | `sch.drawArc` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Schematic Grid | `Ctrl+G` | `Ctrl+G` | `sch.grid` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Show/Hide Unconn Pin Marks | `Ctrl+U` | `U` | `sch.unconnPins` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Show/Hide Text Anchor Marks | `Ctrl+A` | `A` | `sch.anchors` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Reset Sim Waveform T=0 | `0` | `0` | `sch.resetT0` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place BUS Tap | `B` | — | `sch.busTap` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Place COM | `Alt+G` | — | `sch.com` | done | platform | menuSpec.test (preset binding) |
| Schematic keys | Show hidden text | `Ctrl+Alt+Shift+U` | — | `sch.showHiddenText` | done | render | menuSpec.test (preset binding) |
| Secondary accelerators | Undo | `Alt+Backspace` | `Alt+Backspace` | `sch.undo` | done | platform | menuSpec.test (preset binding) |
| Secondary accelerators | Cut (delete mode) | `Shift+Delete` | `Shift+Delete` | `sch.cut` | done | edit | menuSpec.test (preset binding) |
| Secondary accelerators | Copy (duplicate mode) | `Ctrl+Insert` | `Ctrl+Insert` | `sch.duplicate` | done | platform | menuSpec.test (preset binding) |
| Secondary accelerators | Paste | `Shift+Insert` | `Shift+Insert` | `sch.paste` | done | edit | menuSpec.test (preset binding) |
| Secondary accelerators | Cut (delete mode) | `Ctrl+X` | `Ctrl+X` | `sch.cut` | done | edit | menuSpec.test (preset binding) |
| Secondary accelerators | Paste | `Ctrl+V` | `Ctrl+V` | `sch.paste` | done | edit | menuSpec.test (preset binding) |
| Symbol keys | Object Anchors | `O` | `O` | `sym.anchors` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Place Pin | `P` | `P` | `sym.addPin` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Delete Mode | `Backspace` | `F5` | `sym.delete` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Duplicate Mode | `Ctrl+C` | `F6` | `sym.duplicate` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Move Mode | `M` | `F7` | `sym.move` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Stretch Mode | `S` | `F8` | `sym.drag` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Undo | `Ctrl+Z` | `F9` | `sym.undo` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Redo | `Ctrl+Shift+Z` | `Shift+F9` | `sym.redo` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Place Comment Text | `T` | `T` | `sym.text` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Draw Lines | `L` | `L` | `sym.drawLine` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Draw Rectangles | `R` | `R` | `sym.drawRect` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Draw Arcs | `A` | `A` | `sym.drawArc` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Draw Circles | `C` | `C` | `sym.drawCircle` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Rotate | `Ctrl+R` | `Ctrl+R` | `sym.rotate` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Mirror | `Ctrl+E` | `Ctrl+E` | `sym.mirror` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Attribute Editor | `Ctrl+A` | `Ctrl+A` | `sym.attributes` | done | platform | menuSpec.test (preset binding) |
| Symbol keys | Attribute Window | `Ctrl+W` | `Ctrl+W` | `sym.attrWindow` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Zoom Extents | `Space` | `Ctrl+E` | `wave.zoomFit` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Zoom Area | `Z` | `Ctrl+Z` | `wave.zoomArea` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Zoom Out | `Shift+Z` | `Ctrl+B` | `wave.zoomBack` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Vertically Autorange | `Ctrl+Y` | `Ctrl+Y` | `wave.autorangeY` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Redraw Window | `F5` | — | `wave.redraw` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Toggle Grid | `Ctrl+G` | `Ctrl+G` | `wave.grid` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Delete Mode | `Backspace` | `F5` | `wave.deleteMode` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Add Trace | `A` | `Ctrl+A` | `wave.addTrace` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Add Pane Above | `P` | — | `wave.addPaneAbove` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Add Pane Below | `B` | — | `wave.addPaneBelow` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Move Pane Up | `U` | — | `wave.movePaneUp` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Move Pane Down | `D` | — | `wave.movePaneDown` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Undo | `Ctrl+Z` | `F9` | `wave.undo` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Redo | `Ctrl+Shift+Z` | `Shift+F9` | `wave.redo` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Run/Pause Simulation | `Alt+R` | — | `sim.run` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Stop Simulation | `Alt+S` | `Ctrl+H` | `sim.stop` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Open Plot Settings File | `O` | — | `wave.openPlt` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Reload Plot Settings File | `Ctrl+Space` | `Space` | `wave.reloadPlt` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Place trace cursor | `C` | — | `wave.placeCursor` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Clear all cursors | `Shift+C` | — | `wave.clearCursors` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Label cursor position | `L` | `F4` | `wave.labelCursor` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Place text on the plot | `T` | `T` | `wave.placeText` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Draw an arrow on the plot | — | — | `wave.drawArrow` | done | waveform | menuSpec.test (preset binding) |
| Waveform keys | Draw a line on the plot | `I` | `F3` | `wave.drawLine` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Draw a box on the plot | `R` | — | `wave.drawBox` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Draw a circle on the plot | — | — | `wave.drawEllipse` | done | waveform | menuSpec.test (preset binding) |
| Waveform keys | Annotation Line Style/Color | — | — | `wave.lineStyle` | planned | waveform | menuSpec.test (preset binding) |
| Waveform keys | Duplicate | `Ctrl+C` | `F6` | `wave.duplicate` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Move | `M` | `F7` | `wave.move` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Stretch | `S` | `F8` | `wave.stretch` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | Select Steps | `Shift+S` | — | `wave.selectSteps` | done | platform | menuSpec.test (preset binding) |
| Waveform keys | View SPICE Log | `Ctrl+L` | `Ctrl+L` | `view.log` | done | platform | menuSpec.test (preset binding) |
| Netlist keys | Goto Line Number | `Ctrl+G` | `Ctrl+G` | `net.gotoLine` | done | platform | menuSpec.test (preset binding) |
| Netlist keys | Run/Pause Simulation | `Alt+R` | `Ctrl+R` | `sim.run` | done | platform | menuSpec.test (preset binding) |
| Netlist keys | Stop Simulation | `Alt+S` | `Ctrl+H` | `sim.stop` | done | platform | menuSpec.test (preset binding) |
| Netlist keys | Undo | `Ctrl+Z` | `F9` | `net.undo` | done | platform | menuSpec.test (preset binding) |
| Netlist keys | Redo | `Ctrl+Shift+Z` | `Shift+F9` | `net.redo` | done | platform | menuSpec.test (preset binding) |
| Netlist keys | View SPICE Log | `Ctrl+L` | `Ctrl+L` | `view.log` | done | platform | menuSpec.test (preset binding) |

## Mouse gestures

| Where | LTspice action | Our command | Status | Owner | Test / notes |
|---|---|---|---|---|---|
| Schematic | Right-click ends the current command (once: drop the wire in progress) | `sch.escape` | done | edit | owner's e2e |
| Schematic | Drag a box to select several objects in Move/Drag/Delete/Duplicate |  | done | edit |  |
| Schematic | Click an unconnected pin to start a wire (26.0) |  | done | edit | P1-11 |
| Schematic | Draw a wire through a part to insert it in series |  | partial | edit |  |
| Schematic | Right-click a part's body: assisted editor |  | done | components |  |
| Schematic | Right-click a part's text: edit that attribute |  | partial | components |  |
| Schematic | Ctrl+right-click a part: every attribute |  | done | components | ⌘+right-click on macOS |
| Schematic | Shift+click a text: toggle comment/directive |  | done | edit | Shift+Alt+click (plain Shift+click extends the selection) |
| Schematic | Ctrl while placing graphics: no grid snap |  | planned | edit | Gap: graphics always snap to the grid. |
| Schematic | Mouse wheel zoom / middle-drag pan |  | done | edit |  |
| Schematic | Right-click empty space: schematic menu |  | done | edit | schematic/contextMenus.ts |
| Schematic | Right-click a wire: net menu |  | done | edit | Net menu, with Set Probe Reference |
| Schematic (after a run) | Click a wire: plot its voltage |  | done | simulate |  |
| Schematic (after a run) | Click a part: plot its current |  | done | simulate |  |
| Schematic (after a run) | Drag net to net: differential voltage |  | done | simulate |  |
| Schematic (after a run) | Alt+click a part: power |  | done | simulate |  |
| Schematic (after a run) | Alt+click a wire: wire current |  | done | simulate | P1-17 |
| Schematic (after a run) | Click the same probe twice: plot only that trace |  | done | simulate | P1-17 |
| Schematic (after .op) | Hover a net: its voltage in the status bar |  | done | simulate |  |
| Hierarchy | Right-click a block: open its sheet |  | done | netlist-hier |  |
| Waveform | Drag a box: zoom |  | done | waveform |  |
| Waveform | Click a trace name: attach cursor 1 |  | done | waveform | P0-14 |
| Waveform | Ctrl+click a trace name: average/RMS |  | done | waveform | P0-15; ⌘+click on macOS |
| Waveform | Alt+click a trace name: highlight in schematic |  | done | waveform | wave.crossProbe |
| Waveform | Drag a trace name to another pane (Ctrl copies) |  | done | waveform | P1-42 |
| Waveform | Click an axis: axis dialog |  | done | waveform | P0-16 |
| Waveform | Right-click a trace name: trace menu |  | done | waveform | P0-14 |
| Waveform | Right-click the plot: pane menu |  | done | waveform |  |
| Waveform | Arrow keys move the cursor (Shift ×10, Ctrl ×100) |  | done | waveform | P1-41 |
| Netlist | Ctrl+click an include path: open it |  | done | netlist-hier | ⌘+click on macOS; also Go to Definition (F12) |
| Recent files | Right-click a recent file: Open / Show in folder / Remove | `recent.remove` | done | platform | owner's e2e · Welcome, File › Open Recent and the backstage |
| Document tabs | Right-click a tab: Close Others / Copy Path / Reveal / Split / Float | `tab.closeOthers` | done | platform | owner's e2e · Ours (P2-67) |
| Main window | Right-click the empty workspace: window menu | `window.tileH` | done | platform | owner's e2e · LTspice's ROOT popup |

## Settings tabs and dialogs

| Where | LTspice action | Our command | Status | Owner | Test / notes |
|---|---|---|---|---|---|
| Tools › Settings | Compression | `sim.settings` | done | simulate | panes.test · Settings › Simulator: Compress transient data, ASCII .raw. |
| Tools › Settings | Save Defaults | `sim.settings` | done | simulate | panes.test · Settings › Simulator: save device currents, subcircuit voltages and currents. |
| Tools › Settings | SPICE | `sim.settings` | done | simulate | panes.test · Settings › Simulator: integration method, tolerances, Newton/gmin/source stepping, with an .options preview. |
| Tools › Settings | Schematic (drafting options) | `sch.draftingOptions` | done | edit | panes.test · Settings › Drafting (font, pen, page view, hidden text) and Colors. |
| Tools › Settings | Netlist Options |  | planned | netlist-hier | Gap: no pane yet for netlist options (alphabetical order, include path style); the generated netlist follows LTspice defaults. |
| Tools › Settings | Search Paths | `app.settings` | done | platform | panes.test · Search Paths pane: your files, symbol folders (enable/disable, Browse), library folders, LTspice library, $VAR expansion. |
| Tools › Settings | Waveforms | `app.settings` | done | waveform | panes.test · Waveforms pane: plot style (TurboSpice, LTspice style, Publication), trace and cursor width, grid contrast, background, palette, radians, readout dock, plot labelled nets after a run, marching waveforms, plot.defs. Also Plot Settings › Waveform Settings…. |
| Tools › Settings | Operation | `app.settings` | done | platform | panes.test · Save before run and delete .raw on close are in Settings › Simulator › Running; settings file Export/Import and Reset all are in the Settings footer's … menu; ribbon icon size is in Settings › General, marching waveforms in Settings › Waveforms. |
| Tools › Settings | Hacks! |  | excluded |  | Deprecated in LTspice itself; its switches are either always on or engine options. |
| Tools › Settings | Internet |  | excluded |  | Update checks and analytics talk to ADI's servers; TurboSpice has no telemetry. |
| Tools › Color Preferences | Color Preferences dialog | `app.colorPreferences` | done | render | panes.test · Colors pane (P1-04). |
| Keyboard Shortcut Editor | Edit / Load from file / Save to file / Restore classic | `app.keymap` | done | platform | panes.test · Keyboard pane: profile dropdown (TurboSpice, LTspice 26, LTspice classic, KiCad), per-binding overrides on row hover or right-click, record-a-key search, conflict list with resolution, OS-reserved warnings, JSON Import/Export and printable cheat sheet in the … menu. |
