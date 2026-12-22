# Changelog

What changed for users in each version of OpenLibrary, newest first.

## 0.1.10 — 2026-12-22

- **Triplanar alone no longer puts a UVW Map on the object.** The modifier comes only with *UVW Map* lit too, and then
  it shows the size of the triplanar in the viewport, as before. With Triplanar and without *UVW Map*, an
  *OpenLibrary UVW* left by an earlier material is taken off; other modifiers are not touched. In V-Ray, whose
  triplanar only takes square textures, light *UVW Map* for one that is not square.
- **3ds Max needs the new bridge for materials**: install it from the notice, and restart 3ds Max.

## 0.1.9 — 2026-12-17

- **Delete from OpenLibrary.** *Delete…* in the menu of a card, or the Delete key, for one or several models, materials,
  textures, HDRI or windows. It lists the files (the .max of each renderer, the preview, the folder of its maps) and you
  untick what you want to keep. Nothing is lost: Windows has no Recycle Bin on a server, so they go to
  `.openlibrary\deleted` inside the same library, by day and folder. Open it from the same window to take them back, or
  to empty it.
- **Show in Explorer no longer ends in Documents.** When a file had been moved or taken away, Explorer opened your
  Documents. Now it opens the nearest folder that is there, tells you, and reads the tab again.
- **Your renderers, asked from the start.** The welcome has a third step with the renderers you work with. If you
  already had OpenLibrary, it asks you once when it opens, and then offers the new bridge if yours is old.
- **OpenLibrary opens by itself after an update**, to offer the new bridge. The bridge in 3ds Max does it: some seconds
  after the update if 3ds Max is open, or the next time you start it. Once for each update. It works from the update
  after this one, because the bridge you have now does not know how to do it yet.
- **What is yours is told where you choose it.** The renderers shown and the buttons of the Materials bar are each
  person's, also with a shared workspace: nobody changes them for the others.

## 0.1.8 — 2026-12-16

- **A new bar in Materials, the same for every material.** *Real World*, *Triplanar* and *UVW Map* are three buttons:
  what is lit is what every material you drag goes with, until you change it. Triplanar goes with either of the others:
  with Real World, the maps keep their real size and the triplanar, which rules, lays them. With none lit, the
  material uses the UV of the object. The three drop-downs and *Displacement* are gone: the material is made for the
  renderer of the scene, and a displacement map comes wired but off.
- **Randomize and MultiMap.** Lit, every map of the material goes through a UVW Randomizer (each element of the mesh
  takes another part of the texture) and a MultiMap (a little hue and gamma by element). In V-Ray, its UVW Randomizer
  and MultiSubTex.
- **X, Y and Z at the left of the bar**, for the selected material. Y and Z follow X while the size has the proportions
  of the image.
- **The size of a triplanar, seen in the viewport.** An object with a triplanar material gets a UVW Map whose size is
  tied to it: change the size in the material and the modifier changes too, without an interactive render. The colour
  map is the one shown.
- **Choose the renderers of your models**, in *Settings › 3ds Max*: Corona, V-Ray, FStorm, Arnold, others. Only models
  with a version of those ticked are shown and counted. With one alone, the cards carry no logo. They replace the
  first five buttons of Models.
- **Models made for Arnold are recognised.**
- **Textures and Parallax with fewer options.** Textures go to 3ds Max as they are, with no bar, like the HDRIs;
  Parallax keeps the light and the depth. The resolution of materials is now in *Settings › Import*.
- **3ds Max needs the new bridge for materials**: install it from the notice, and restart 3ds Max.
- **Choose which folders of a tab are shown.** In *Settings › Tabs*, each folder has an arrow that opens what is inside,
  with ticks: untick what you do not want in that tab, at any depth. One folder (`Textures`) is then enough, instead of
  adding the makers one by one, and each tab may show other parts of it. What is hidden is not read either. *Hide this folder*, in the menu of the tree, is now for that tab alone. The choice is the team's, with
  a shared workspace: update OpenLibrary in every computer before using it.
- **Adding the folder above replaces those inside it.** The tab goes on showing the same: what was not in it is left
  unticked. Favourites, sizes and mapping of each material are kept, and what was already read is not read again.
- **The tree of folders opens as you left it**, in every tab. Folders started closed in some tabs and open in others,
  depending on how many the settings had.
- **Packs in Catalogue.** A download with several models (a volume of trees, a set of chairs) is recognised, and each
  model goes to the library with its own name and its own picture, all in one folder, with the textures of them all
  once in `Maps` beside. The folder is proposed like the ones next to it (`VOL.046` beside `VOL.045`). Repeated
  pictures, catalogue sheets and files for other programs are left out. Untick *Several models* to make versions of
  one model with all the `.max`, as until now.
- **A pack in Corona, in V-Ray or in both.** You choose, and see the size before saving. A version the pack does not
  have as a `.max` is made by a 3ds Max in the background with the materials its maker left in a `.mat` library, or
  with the Corona Converter when there is none. With both, each model is one card, and the one of your renderer comes
  in.
- **Archives inside a download are opened too.** A `.rar` with several `.7z` inside no longer looks empty.
- **Maps kept beside a volume are found.** In a pack left as it came, with the `.max` in one folder and the textures in
  another one next to it (`VOL.100\V100_Maps`), OpenLibrary said that the maps were missing, and models came in
  without them.
- **The renderer of scenes compressed by recent versions of 3ds Max.** With *Compress on Save* on, 3ds Max 2026 writes
  in a new way, and those models had no renderer badge. The first time it opens, OpenLibrary reads the renderers again.
- **Smaller files.** The `.max` that Catalogue prepares are saved compressed, also when your 3ds Max does not do it;
  your settings are not changed.
- **What went wrong in Catalogue can be read.** The notices after saving were cut in the bar at the top.
- **A folder opened in Catalogue is only copied.** Its files are never moved from where you have them.
- **After relinking, remove at once what you do not want.** When *Relink › Inside the .max…* ends and something is
  still lost, a window tells what it is, by type (`.cube`, `.hdr`, checker, `.jpg`...), with how many of each and
  their names. Tick the types you do not want and they are removed from all those `.max` in one go, by a 3ds Max in
  the background; `.cube`, `.hdr` and checkers come ticked. *See the list* goes through them one by one. The
  Python version had this question, and the new one had lost it.
- **Stopping a job that writes in your `.max` files leaves none half done.** Cancelled, or closing OpenLibrary, it
  ends the file it is at and stops there.

## 0.1.7 — 2026-12-04

- **The "garbage collection" error after a long session: found and fixed.** Each model put into the scene left
  a broken step in 3ds Max's undo list. Ctrl+Z right after a merge closed 3ds Max, and after a while of work,
  when 3ds Max let go of that step (20 more actions later), MAXScript's memory broke: *An unknown error occurred
  while MAXScript was performing garbage collection*, macros failing, maps not loading, until 3ds Max was
  restarted. It did not depend on other plug-ins. Merges no longer leave that step. Ctrl+Z never took a merged
  model away (3ds Max does not undo merges): to take it away, delete it. Install the new bridge in every 3ds Max
  (OpenLibrary offers it when it opens) and restart 3ds Max.
- **Closing a large preview no longer freezes OpenLibrary.** Closing the large view of a card (double click)
  waited until its picture had finished loading; a large HDRI on the server could take long, and OpenLibrary
  looked as if it had hung or closed. Now it closes at once, and going through the cards quickly loads only the
  one you stop at.

## 0.1.6 — 2026-12-01

- **HDRI tabs.** A tab can now hold HDRIs (*Settings › Tabs › Contents: HDRI*). It shows each `.hdr` (or the
  `.exr` when there is no `.hdr` of that name) once, with the picture of the same name beside it as its preview
  (also "_preview", or a name its own starts with, like "x_+22EV"); the pictures and photos such as backplates
  are not cards. An HDRI without a picture is shown from the HDRI itself, read in small pieces even at 14000
  pixels. *Use as environment*, or dragging it onto 3ds Max, puts it as the environment of the scene, as a
  spherical map.
- **Placing a model in heavy scenes.** While a model followed the mouse, every movement asked every object of the
  scene, Forest Pack and RailClone among them, whether the mouse was over it, and a failure there was hidden. It
  came with the MAXScript *garbage collection* error in scenes with Forest Pack. Now only the visible geometry the
  pointer is over is asked, scatters are left out, and a failure is said in the Listener: placing goes on on the
  grid.

## 0.1.5 — 2026-12-01

- **The "garbage collection" error, also from other plug-ins.** 0.1.4 took the bridge's own thread away, but
  other plug-ins of 3ds Max run Python on threads of their own (Connecter, Poliigon...), and Python could still
  free values of MAXScript on them. Now, while OpenLibrary's bridge runs, Python cleans up only on 3ds Max's own
  thread, for every plug-in.

## 0.1.4 — 2026-12-01

- **No more "garbage collection" error in 3ds Max.** With OpenLibrary open, 3ds Max could show *An unknown error
  occurred while MAXScript was performing garbage collection*, and after it every macro (Line, Box, Measure
  Distance...) crashed until 3ds Max was restarted. The bridge answered the app on a thread of its own, and Python
  could free values of MAXScript there. Now it answers on 3ds Max's own thread. While 3ds Max is busy (a heavy
  scene, a render) it answers when it is done, and OpenLibrary keeps it in its list meanwhile.

## 0.1.3 — 2026-11-27

- **The button in 3ds Max stays.** 3ds Max saves its interface when it closes, and it could save it without the
  OpenLibrary button (a 3ds Max opened before the button was put, for one), which then did not come back. Now each
  start of 3ds Max puts it back if it is missing, where you left it if you moved it. To take it away, untick it in
  *Settings › 3ds Max*.
- **Catalogue: only what the model needs is copied.** The list of what is not copied now takes everything that is not
  a `.max` or a map: the FBX, OBJ and other formats of the model, material libraries, texts. Maps are images
  (also EXR, HDR, TGA, PSD...) and the files a scene points at (IES, V-Ray and Corona proxies). You can still drag
  anything to the maps.
- **Catalogue: pasting the name.** Ctrl+V and Ctrl+C work in the name box, and in every text box of OpenLibrary;
  they did not work anywhere.
- **Catalogue: the Corona version when it is missing.** *Make the Corona version* is ticked by itself when the
  download has no Corona `.max`, and unticked when it has one.

## 0.1.2 — 2026-11-27

- **The renderer of compressed scenes.** A `.max` saved with *Compress on Save* showed no Corona or V-Ray logo, as if
  it were made for another renderer, because its list of classes is compressed. It is now opened and read, and the
  renderer of every scene is read again once.

## 0.1.1 — 2026-11-26

- **A welcome the first time.** After installing it, OpenLibrary asks whether you work alone or share a workspace with a
  team, connects each 3ds Max (with its button), and makes the shortcuts on the desktop and in the Start menu that are
  not there yet; it also says how to pin it to the taskbar, which Windows lets no program do by itself.
- **The button in 3ds Max.** The bridge puts a button that opens OpenLibrary beside those of the other Open3D apps, such
  as OpenManager's, or on a toolbar of its own; once, and you can move it or take it away. It comes unless you say no
  in *Settings › 3ds Max*. In 0.1.0 it only came when you chose it there.

## 0.1.0 — 2026-11-24

- **First version.** Starts the Rust rewrite of OpenLibrary from the Open3D template.
- **Browse your models.** The models tab shows every model of its folders with its preview, or, when it has
  none, the viewport capture 3ds Max saved in the `.max`, with the Corona, V-Ray and FStorm versions it has.
  The folder tree, the search box and the panel of the selected model (its versions, its missing external
  files, *Open folder*) work as in the Python version. The library is read once and then only the folders
  that changed; while it reads, the status bar counts what it has seen.
- **Your settings come along.** The first time, the tabs and folders of the Python version are brought over
  from its settings; that version's own files are not touched.
- In English and in Spanish, as the other Open3D apps.
- **Where the Python version had it.** The tabs, the search, the light and dark modes, the filters (renderer, with
  warnings, without preview), the order, cards or only images, the size of the thumbnails and always on top are where
  they were. A button of the status bar shows and hides the panel of information.
- **The panel of a model.** Its preview large, opening its `.max` in a 3ds Max, its versions with their size, date and
  data, the external files it does not find by name, and whether its proxy is made.
- **Clear at a glance.** The cards show the logo of each renderer, a yellow triangle when files are not found, the maps of
  a material in coloured circles, and whether its texture is square or not. The window has the icon of the app.
- **Settings in order.** Each page in its groups; the tabs of the window with their folders beside them, and the folders
  that cannot be reached now in another colour.
- **Quick.** The window never waits for the server: what it shows of each card is read beforehand, and the tabs stay
  as you left them.
- **Drag models into 3ds Max.** Drop one or several cards on a 3ds Max window and choose in the menu that opens there:
  merge and place with the mouse (it rests on surfaces; the wheel turns it, a right click or Esc ends), as a Corona or
  V-Ray proxy, or in its original place. Shift and Ctrl skip the menu, for the last two. The same choices are in the
  panel of the model and in the card's right-click menu. The version of the scene's renderer is used; when there is
  none you are asked which one, or it is used without asking, as you choose in Settings.
- **A model the scene has already.** When it is there as a proxy or as geometry, OpenLibrary says so and offers an
  instance of it, or bringing it in again; then 3ds Max asks what to do with the repeated names and materials.
- **The bridge in 3ds Max.** When OpenLibrary opens it offers to install its bridge in every 3ds Max 2025 or
  later that lacks it, and to update one that is old. It lives beside the Python version's bridge, which
  keeps working. It obeys only OpenLibrary: every request carries a token, kept encrypted for your Windows
  user.
- **Catalogue a download.** *Catalogue* opens a zip, rar, 7z (in parts and with a password too) or a folder, proposes
  which files are the `.max`, the preview and the textures, and saves them in a folder of the library under one
  name. Drag files between the lists, drop an image from a folder as the preview, or paste one copied in the browser.
  If asked, a 3ds Max in the background makes the Corona version of a V-Ray `.max` with the Corona Converter, and
  leaves everything in layer 0.
- **Previews and model data in the background.** A 3ds Max in the background makes the preview of a model, or of all
  those without one, and reads faces, vertices, displacement and animation, without touching the scene you have open.
  A file that leaves it stuck is skipped.
- **Missing files.** The panel of a model opens the list of what it does not find: relink it by hand, search for it in
  a folder, use what is in the model's folder, or remove it, and save it in the `.max` without opening it.
- **Materials, textures and interiors.** Their tabs show PBR materials (maps of one name, with all their
  resolutions), `.mat` libraries, loose textures and wParallax / ShadersBOX rooms. Drag a card onto an object in
  3ds Max, where there is nothing (a room makes its window) or onto the Slate editor, or use its right-click menu.
  Each material keeps its real size and its mapping, with those you wrote in the Python version. If the scene has the
  material already, you choose whether to use it.
- Materials whose maps end in how the set was made (`..._COL_4K_METALNESS`, `..._GLOSS_4K_SPECULAR`) are found too; the
  Python version left them out.
- Numbered materials with a folder each are no longer taken for the planks of one floor; the colours of a set that share
  its other maps are a material each, with all of them; and maps told by one letter (`-D`, `-B`, `-G`, `-N`) are found.
- A Corona material with a normal and a bump map can be put with triplanar mapping (in the Python version 3ds Max
  refused it).
- **Settings.** The window has its own settings: the tabs and their folders, how models come in, previews, the bridge
  of each 3ds Max (install, update, remove, with or without its toolbar button) and the language. The first time,
  it opens by itself.
- **Shared workspace.** A team that chooses the same folder shares tabs, hidden folders, folder icons, material sizes
  and mapping, and preview settings, also with people who still use the Python version.
- **Favourites and folders.** A heart on each card marks a favourite, and each tab can open on them. Folders show how
  many items they have and an icon by their name; their right-click menu gives them a colour or another icon, and
  hides them.
- **Quick look.** The space bar, or a double click, shows the image of a card large; the arrows go to the next one.
- **Lost paths and live previews.** Find the lost files of the scene open in 3ds Max or inside `.max` files of the
  library, and make the preview of a model from what is selected, or from your view, in 3ds Max.
- **Safe with other people's files.** The 3ds Max in the background always runs with Safe Scene Script Execution on;
  network paths written in a `.max` are not followed to computers you do not use; and a damaged file does not stop the
  app.
