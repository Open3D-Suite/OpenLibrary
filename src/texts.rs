// SPDX-License-Identifier: GPL-3.0-or-later
//! Every text of the interface, in English and in Spanish, side by side.
//!
//! A text is a variant of [`Text`]; [`Text::get`] gives it in a language. A text with a value in it marks the
//! place with `{}` names (`{count}`), filled with [`fill`]. The tests fail when a text lacks one of its
//! languages, or when the two do not name the same values.

use crate::open3d_settings::Language;

macro_rules! texts {
    ($($name:ident => $en:literal, $es:literal;)*) => {
        /// A text of the interface.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Text {
            $($name,)*
        }

        impl Text {
            /// Every text, for the tests.
            pub const ALL: &[Text] = &[$(Text::$name,)*];

            /// The text in a language.
            pub fn get(self, language: Language) -> &'static str {
                match (self, language) {
                    $((Text::$name, Language::English) => $en,
                      (Text::$name, Language::Spanish) => $es,)*
                }
            }
        }
    };
}

texts! {
    Search => "Search the library…", "Buscar en la biblioteca…";
    AllFolders => "All", "Todo";
    Scanning => "Reading the library…", "Leyendo la biblioteca…";
    ScanProgress => "Reading the library: {folders} folders, {models} models so far…",
        "Leyendo la biblioteca: {folders} carpetas, {models} modelos por ahora…";
    Models => "{count} models", "{count} modelos";
    NoFolders => "This tab has no folders yet. Add them in Settings.",
        "Esta pestaña aún no tiene carpetas. Añádelas en Ajustes.";
    NoModels => "No models here.", "Aquí no hay modelos.";
    NoPreview => "no preview", "sin preview";
    Loading => "loading…", "cargando…";
    Versions => "Versions", "Versiones";
    Folder => "Folder", "Carpeta";
    ViewportCapture => "No preview: the image is the viewport capture 3ds Max saved.",
        "Sin preview: la imagen es la captura del visor que guardó 3ds Max.";
    EnginePending => "reading…", "leyendo…";
    EngineOther => "other renderer", "otro motor";
    ExternalFiles => "External files", "Archivos externos";
    FilesOk => "{count} files, all found", "{count} archivos, todos encontrados";
    FilesMissing => "{missing} of {count} files missing", "faltan {missing} de {count} archivos";
    CarriedOver => "Your settings from the previous OpenLibrary were brought over.",
        "Se han traído los ajustes de la OpenLibrary anterior.";
    BridgeMissing => "{maxes} has no bridge: without it, models cannot be dragged from OpenLibrary into the scene.",
        "{maxes} no tiene el puente: sin él no se pueden arrastrar modelos de OpenLibrary a la escena.";
    BridgeOld => "The bridge of {maxes} is from an earlier OpenLibrary. Update it, so that dragging into the scene works.",
        "El puente de {maxes} es de una OpenLibrary anterior. Actualízalo para que arrastrar a la escena funcione.";
    Install => "Install", "Instalar";
    Update => "Update", "Actualizar";
    InstallUpdate => "Install and update", "Instalar y actualizar";
    Later => "Later", "Más tarde";
    DontAskAgain => "Do not ask again", "No volver a preguntar";
    BridgeDone => "Bridge ready in {maxes}. If 3ds Max is open, restart it.", "Puente listo en {maxes}. Si 3ds Max está abierto, reinícialo.";
    BridgeError => "The bridge could not be installed in {max}: {error}", "No se pudo instalar el puente en {max}: {error}";
    NoMax => "No 3ds Max with the bridge is open.", "No hay ningún 3ds Max abierto con el puente.";
    DropOnMax => "Drop the model on the window of a 3ds Max with the bridge.", "Suelta el modelo sobre la ventana de un 3ds Max con el puente.";
    Placing => "{name}: in 3ds Max, click to place · the wheel turns 90° · right button or Esc ends",
        "{name}: en 3ds Max, clic para colocar · la rueda gira 90° · botón derecho o Esc termina";
    Merged => "{name}: {count} objects in {max}", "{name}: {count} objetos en {max}";
    MergeFailed => "{name} could not be brought in: {error}", "No se pudo traer {name}: {error}";
    OtherEngine => "{name} has no {engine} version: the {used} one came in.", "{name} no tiene versión de {engine}: ha entrado la de {used}.";
    NoFile => "{name} has no .max file.", "{name} no tiene archivo .max.";
    Busy => "3ds Max is busy with the command before.", "3ds Max está ocupado con la orden anterior.";
    MenuPlace => "Merge and place", "Merge and place";
    MenuProxy => "Merge as proxy", "Merge as proxy";
    MenuOrigin => "Merge in its original place", "Merge en su posición original";
    ProxyNeedsEngine => "Merge as proxy (needs Corona or V-Ray)", "Merge as proxy (necesita Corona o V-Ray)";
    ProxyLocal => "The proxy could not be written beside the model, so it went to this computer: {folder}",
        "No se pudo escribir el proxy junto al modelo, así que se ha guardado en este ordenador: {folder}";
    Continue => "Continue",
        "Continuar";
    Cancel => "Cancel",
        "Cancelar";
    Close => "Close",
        "Cerrar";
    Undo => "Undo",
        "Deshacer";
    Cancelled => "Cancelled.",
        "Cancelado.";
    CopyList => "Copy the list",
        "Copiar la lista";
    NoMaxBatch => "3dsmaxbatch.exe, which comes with 3ds Max, was not found.",
        "No se encuentra 3dsmaxbatch.exe, que viene con 3ds Max.";
    BatchBusy => "A 3ds Max is already working in the background.",
        "Ya hay un 3ds Max trabajando en segundo plano.";
    BatchStarting => "Starting a 3ds Max in the background…",
        "Arrancando un 3ds Max en segundo plano…";
    BatchProgress => "In the background: {done} of {count}…",
        "En segundo plano: {done} de {count}…";
    BatchDone => "Done: {ok} · could not be done: {failed}",
        "Hechos: {ok} · no se pudieron hacer: {failed}";
    BatchFailed => "The 3ds Max in the background did not work ({error}).",
        "El 3ds Max en segundo plano no funcionó ({error}).";
    Previews => "Preview",
        "Preview";
    PreviewOfSelected => "Of the {count} selected, in the background…",
        "De los {count} seleccionados, en segundo plano…";
    PreviewOfMissing => "Of all those without one here ({count}), in the background…",
        "De todos los que no tienen aquí ({count}), en segundo plano…";
    PreviewAsk => "A 3ds Max in the background is going to make {count} previews. It does not touch the scene you have open, and you can go on working. Each image is saved beside its model, in the library.",
        "Un 3ds Max en segundo plano va a hacer {count} previews. No toca la escena que tengas abierta y puedes seguir trabajando. Cada imagen se guarda junto a su modelo, en la biblioteca.";
    PreviewAskReplace => "{count} of them have a preview already, and it will be replaced.",
        "{count} de ellos ya tienen preview y se sustituirá.";
    MenuPreview => "Make its preview in the background…",
        "Hacer su preview en segundo plano…";
    MenuData => "Read its faces and vertices",
        "Leer sus caras y vértices";
    StatsAllRead => "The data of these models is already read.",
        "Los datos de estos modelos ya están leídos.";
    StatsRead => "Read faces and vertices",
        "Leer caras y vértices";
    StatsUnreadable => "3ds Max could not read it in the background.",
        "3ds Max no pudo leerlo en segundo plano.";
    StatsLine => "{polys} faces · {verts} vertices · objects: {objects}",
        "{polys} caras · {verts} vértices · objetos: {objects}";
    StatsDisplacement => "With displacement",
        "Con desplazamiento";
    StatsAnimation => "Animated, frames {start} to {end}",
        "Animado, fotogramas {start} a {end}";
    MissingOpen => "See the missing files…",
        "Ver los archivos que faltan…";
    MissingTitle => "Missing files · {name}",
        "Archivos que faltan · {name}";
    MissingNothing => "Nothing is missing: every external file of this model is in its place.",
        "No falta nada: todos los archivos externos de este modelo están en su sitio.";
    MissingHead => "{count} files not found. Select rows (Ctrl, Shift) to relink or remove them; nothing changes until you save.",
        "{count} archivos sin encontrar. Selecciona filas (Ctrl, Shift) para re-enlazarlas o quitarlas; no cambia nada hasta que guardes.";
    Missing => "Missing",
        "Falta";
    MissingNearby => "Missing, but it is in the model's folder",
        "Falta, pero está en la carpeta del modelo";
    MissingToRemove => "Removed from the .max",
        "Se quita del .max";
    MissingRelink => "Relink by hand…",
        "Re-enlazar a mano…";
    MissingSearch => "Search in a folder…",
        "Buscar en una carpeta…";
    MissingUseNearby => "Use those in the model's folder ({count})",
        "Usar los de la carpeta del modelo ({count})";
    MissingRemove => "Remove from the .max",
        "Quitar del .max";
    MissingRemoveJunk => "Remove .cube, .hdr and checkers ({count})",
        "Quitar .cube, .hdr y checker ({count})";
    MissingSearching => "Searching in {folder}…",
        "Buscando en {folder}…";
    MissingFound => "Found {found} of {count}.",
        "Encontrados {found} de {count}.";
    MissingSave => "Save in the .max ({count})",
        "Guardar en el .max ({count})";
    MissingSaving => "Saving with a 3ds Max in the background (about half a minute)…",
        "Guardando con un 3ds Max en segundo plano (medio minuto)…";
    MissingSaved => "Saved: {count} paths changed.",
        "Guardado: {count} rutas cambiadas.";
    MissingNotSaved => "These could not be written (open in 3ds Max, or read-only?): {files}",
        "No se pudo escribir en estos (¿abiertos en 3ds Max o de solo lectura?): {files}";
    MissingAskSave => ".max files to write again: {files}. Paths relinked: {linked}. References removed: {removed}, which cannot be brought back from here: those maps are left without an image. Go on?",
        "Archivos .max que se reescriben: {files}. Rutas re-enlazadas: {linked}. Referencias quitadas: {removed}, que no se pueden recuperar desde aquí: esos mapas se quedan sin imagen. ¿Seguir?";
    MissingAskClose => "There are changes not saved in the .max. Close without saving them?",
        "Hay cambios sin guardar en el .max. ¿Cerrar sin guardarlos?";
    LeftTitle => "Still lost",
        "Siguen perdidas";
    LeftHead => "Tick what you do not want, and it is removed at once from every .max:",
        "Marca lo que no quieras y se quita de golpe de todos los .max:";
    LeftCheckers => "checker",
        "checker";
    LeftNote => "The .max stop asking for them. It cannot be undone from here, and a map you remove is left without its image.",
        "Los .max dejan de pedirlas. No se puede deshacer desde aquí, y el mapa que quites se queda sin imagen.";
    LeftRemove => "Remove {count}",
        "Quitar {count}";
    LeftList => "See the list…",
        "Ver la lista…";
    LeftListTip => "One by one, to relink or remove each",
        "Una a una, para re-enlazar o quitar cada una";
    LeftLeave => "Leave them",
        "Dejarlas";
    LeftLooking => "Looking at what is still lost…",
        "Mirando qué sigue perdido…";
    LeftRemoved => "Removed: {count} paths, from {files} .max files.",
        "Quitadas: {count} rutas, de {files} archivos .max.";
    EngineUnknown => "  ·  renderer not known",
        "  ·  motor sin identificar";
    ReasonOpen => "3ds Max could not open it.",
        "3ds Max no pudo abrirlo.";
    ReasonSave => "It could not be saved.",
        "No se pudo guardar.";
    ReasonConverter => "The Corona Converter was not found (is Corona installed?).",
        "No se encuentra el Corona Converter (¿está Corona instalado?).";
    ReasonVray => "V-Ray must be installed to convert its materials.",
        "Hace falta V-Ray instalado para convertir sus materiales.";
    ReasonStuck => "The 3ds Max in the background closed, or got stuck, on it.",
        "El 3ds Max en segundo plano se cerró o se quedó atascado con él.";
    CatalogHint => "Choose a download, or drag it to this window.",
        "Elige una descarga o arrástrala a esta ventana.";
    CatalogOpenArchive => "Open archive…",
        "Abrir comprimido…";
    CatalogOpenFolder => "Open folder…",
        "Abrir carpeta…";
    CatalogPaste => "Paste preview",
        "Pegar preview";
    CatalogPasteHint => "In the browser, right-click an image and choose to copy it; then press here.",
        "En el navegador, clic derecho en una imagen y copiarla; luego pulsa aquí.";
    CatalogNoImage => "There is no image in the clipboard.",
        "No hay ninguna imagen en el portapapeles.";
    CatalogOpening => "Opening {name}…",
        "Abriendo {name}…";
    CatalogOpened => "{name} · {count} files, {size}",
        "{name} · {count} archivos, {size}";
    CatalogOpenedNoMax => "{name} · {count} files, {size} · there is no .max in it",
        "{name} · {count} archivos, {size} · no hay ningún .max dentro";
    CatalogTooMany => "That folder has more than {count} files: it looks like a whole library. Choose the folder of one model.",
        "Esa carpeta tiene más de {count} archivos: parece una biblioteca entera. Elige la carpeta de un modelo.";
    CatalogParts => "Parts of this download are missing; put them in the same folder: {parts}",
        "Faltan partes de esta descarga; ponlas en la misma carpeta: {parts}";
    CatalogNoTool => "7-Zip (7-zip.org) is needed to open this file. Install it and try again.",
        "Para abrir este archivo hace falta 7-Zip (7-zip.org). Instálalo y vuelve a probar.";
    CatalogTooLarge => "It takes too much room once extracted (over 60 GB): it was stopped.",
        "Ocupa demasiado al descomprimirse (más de 60 GB): se ha parado.";
    CatalogIncomplete => "The file is incomplete: a part is missing, or the download was cut short.",
        "El archivo está incompleto: falta alguna parte o la descarga se cortó.";
    CatalogOpenFailed => "It could not be opened: {error}",
        "No se pudo abrir: {error}";
    CatalogPassword => "The file has a password (it is usually on the download page or in a .txt):",
        "El archivo tiene contraseña (suele venir en la web de descarga o en un .txt):";
    CatalogWrongPassword => "That is not the password. Try again:",
        "Esa contraseña no es. Prueba otra vez:";
    CatalogSkip => "Not copied",
        "No se copia";
    CatalogMax => "1 · .max files",
        "1 · Archivos .max";
    CatalogPreview => "2 · Preview",
        "2 · Preview";
    CatalogMaps => "3 · Textures and the rest",
        "3 · Texturas y otros";
    CatalogPreviewHint => "Drag an image here from a folder",
        "Arrastra aquí una imagen desde una carpeta";
    CatalogToMax => "Move to the .max files",
        "Mover a «Archivos .max»";
    CatalogToPreview => "Move to the preview",
        "Mover a «Preview»";
    CatalogToMaps => "Move to the textures",
        "Mover a «Texturas y otros»";
    CatalogToSkip => "Do not copy",
        "No copiar";
    CatalogFirst => "Use this one as the thumbnail",
        "Usar esta de miniatura";
    CatalogName => "Name",
        "Nombre";
    CatalogWhere => "Folder of the library",
        "Carpeta de la biblioteca";
    CatalogFindFolder => "Find a folder…",
        "Buscar carpeta…";
    CatalogNewFolder => "New folder…",
        "Nueva carpeta…";
    CatalogAskFolder => "Name of the new folder, inside {folder}:",
        "Nombre de la carpeta nueva, dentro de {folder}:";
    CatalogMapsIn => "Textures in",
        "Texturas en";
    CatalogToCorona => "Make the Corona version of the V-Ray .max too",
        "Crear también la versión Corona del .max de V-Ray";
    CatalogToCoronaHint => "With the Corona Converter, when no Corona .max came. Corona and V-Ray must be installed.",
        "Con el Corona Converter, si no viene ningún .max de Corona. Hace falta tener Corona y V-Ray instalados.";
    CatalogCleanLayers => "Everything to layer 0, and delete the other layers",
        "Todo a la capa 0 y borrar las demás capas";
    CatalogMade => "made from the V-Ray one",
        "se crea a partir del de V-Ray";
    CatalogMapsCount => "{count} files ({skipped} repeated left out)",
        "{count} archivos ({skipped} repetidos fuera)";
    CatalogNoPreview => "Without a preview: drag an image to list 2, or make it later.",
        "Sin preview: arrastra una imagen a la lista 2 o hazlo después.";
    CatalogPack => "Several models: each keeps its name",
        "Varios modelos: cada uno con su nombre";
    CatalogPackTip => "For packs: a folder with every model and its own image, and the textures of them all once. Without it, all the .max are versions of one model.",
        "Para packs: una carpeta con cada modelo y su imagen, y las texturas de todos una sola vez. Sin esto, todos los .max son versiones de un solo modelo.";
    CatalogPackName => "New folder for the pack",
        "Carpeta nueva para el pack";
    CatalogPackNoName => "Empty: straight into the folder chosen",
        "Vacío: directamente en la carpeta elegida";
    CatalogVersions => "Leave each model in",
        "Dejar cada modelo en";
    CatalogVersionsTip => "With both, each model is one card and the .max of your renderer is the one that comes in.",
        "Con los dos, cada modelo es una sola tarjeta y entra el .max de tu motor.";
    CatalogCame => "comes in the pack",
        "viene en el pack";
    CatalogFromLibrary => "with the materials of the pack",
        "con los materiales del pack";
    CatalogFromVray => "converted from V-Ray",
        "convertido desde V-Ray";
    CatalogNoVersion => "not in this pack",
        "no está en este pack";
    CatalogSources => "Folders of the pack",
        "Carpetas del pack";
    CatalogPackSum => "{models} models · {files} .max · about {size}",
        "{models} modelos · {files} .max · unos {size}";
    CatalogPackMade => "{count} .max made by a 3ds Max in the background",
        "{count} .max los hace un 3ds Max en segundo plano";
    CatalogPackNoMaps => "This download brings no textures",
        "Esta descarga no trae texturas";
    CatalogPackBare => "{count} models without an image of their own",
        "{count} modelos sin imagen propia";
    CatalogPreparingPack => "A 3ds Max in the background is preparing the models: {done} of {count}…",
        "Un 3ds Max en segundo plano está preparando los modelos: {done} de {count}…";
    CatalogMore => "…and {count} more.",
        "…y {count} más.";
    ReasonEngine => "That renderer must be installed to leave the model in it.",
        "Hace falta tener instalado ese motor para dejar el modelo en él.";
    ReasonLibrary => "The pack's materials do not match this model.",
        "Los materiales del pack no corresponden a este modelo.";
    CatalogNeedName => "Write the model's name.",
        "Escribe el nombre del modelo.";
    CatalogNeedFolder => "Choose in the tree the folder to save it in.",
        "Elige en el árbol la carpeta donde guardarlo.";
    CatalogNeedFiles => "Drag to lists 1, 2 and 3 what you want to save.",
        "Arrastra a las listas 1, 2 y 3 lo que quieras guardar.";
    CatalogExists => "Some of these files exist already.",
        "Algunos de estos archivos ya existen.";
    CatalogGo => "Catalogue",
        "Catalogar";
    CatalogAskNoMax => "There is no .max in list 1, so it will not show as a model in the library. Save anyway?",
        "No hay ningún .max en la lista 1, así que no saldrá como modelo en la biblioteca. ¿Guardar igualmente?";
    CatalogAskOverwrite => "{count} files exist already:\n\n{files}\n\nReplace them?",
        "Ya existen {count} archivos:\n\n{files}\n\n¿Sustituirlos?";
    CatalogSaving => "Saving {name}…",
        "Guardando {name}…";
    CatalogSaved => "{name} saved in {folder} ({count} files).",
        "{name} guardado en {folder} ({count} archivos).";
    CatalogCancelled => "Cancelled: {count} files of {name} were saved in {folder}.",
        "Cancelado: se guardaron {count} archivos de {name} en {folder}.";
    CatalogSaveFailed => "It could not be saved: {error}",
        "No se pudo guardar: {error}";
    CatalogPreparing => "A 3ds Max in the background is preparing the .max files (a couple of minutes)…",
        "Un 3ds Max en segundo plano está preparando los .max (un par de minutos)…";
    CatalogPrepareCancelled => "The 3ds Max in the background was stopped: look the .max files over.",
        "Se paró el 3ds Max en segundo plano: revisa los .max.";
    SurfacesReading => "Reading the folders for the first time: {count} so far…",
        "Leyendo las carpetas por primera vez: {count} por ahora…";
    SurfacesShown => "{count} here",
        "{count} aquí";
    NoSurfaces => "Nothing here.",
        "Aquí no hay nada.";
    BridgeTooOld => "The bridge in this 3ds Max is older than this function: update it and restart 3ds Max.",
        "El puente de este 3ds Max es anterior a esta función: actualízalo y reinicia 3ds Max.";
    Sending => "{name}: sending to 3ds Max…",
        "{name}: enviando a 3ds Max…";
    SendFailed => "3ds Max could not do it: {error}",
        "3ds Max no pudo hacerlo: {error}";
    MaterialExists => "{name} is in the scene already. Use that one, or bring in a new one (called {name}_01)?",
        "{name} ya está en la escena. ¿Le pongo el que ya hay o meto uno nuevo (se llamará {name}_01)?";
    UseExisting => "Use the scene's",
        "Usar el de la escena";
    MakeNew => "Bring in a new one",
        "Meter uno nuevo";
    ResHighest => "Highest",
        "La más alta";
    ResLowest => "Lowest",
        "La más baja";
    OptBalls => "Show as balls",
        "Ver como bolas";
    OptOnlyLibraries => "Only .mat libraries",
        "Solo bibliotecas .mat";
    OptOnlySized => "Only with a known size",
        "Solo con medida conocida";
    RoleColor => "Colour (sRGB)",
        "Color (sRGB)";
    RoleData => "Data (linear)",
        "Datos (lineal)";
    OptLight => "Light",
        "Luz";
    LightDay => "Day",
        "Día";
    LightNight => "Night",
        "Noche";
    DepthAuto => "Automatic",
        "Automático";
    HintMaterials => "Drag a material onto an object in 3ds Max to put it there, with its size and what is lit in the bar, or onto the Slate editor. Select several (Ctrl, Shift) to take them to Slate at once.",
        "Arrastra un material sobre un objeto de 3ds Max para ponérselo, con sus medidas y lo que esté encendido en la barra, o sobre el editor Slate. Selecciona varios (Ctrl, Shift) para llevarlos a Slate a la vez.";
    HintTextures => "Drag one or several textures onto the Slate editor to have them as maps, or onto an object to make it a quick material.",
        "Arrastra una o varias texturas sobre el editor Slate para tenerlas como mapas, o sobre un objeto para crearle un material rápido.";
    HintInteriors => "Drag a room onto a window (a plane or a box) in 3ds Max. Dropped where there is nothing, the window's plane is made with its size.",
        "Arrastra una habitación sobre una ventana (plano o caja) de 3ds Max. Si sueltas en el vacío, se crea el plano de la ventana con su tamaño.";
    LibraryHint => "A .mat library: to Slate go all its materials, to objects the first one, as they were saved.",
        "Biblioteca .mat: a Slate van todos sus materiales y a los objetos el primero, tal como están guardados.";
    TextureRole => "Its name says: {role}",
        "Por el nombre: {role}";
    RoomWindow => "Window of {width}×{height} cm",
        "Ventana de {width}×{height} cm";
    InteriorNoShader => "The wParallax shader (wParallax_SMP.osl) is not in the folders of this tab: add the folder that has it.",
        "El shader de wParallax (wParallax_SMP.osl) no está en las carpetas de esta pestaña: añade la carpeta que lo trae.";
    SizeSaved => "Size kept for this material",
        "Medidas guardadas para este material";
    SizeFromName => "Size told by its name or its maker",
        "Medidas sacadas del nombre o del fabricante";
    SizeUnknown => "Size not known: write it above and it is kept for this material",
        "Medidas desconocidas: escríbelas arriba y se quedan guardadas para este material";
    SizeForget => "Forget the size kept",
        "Olvidar las medidas guardadas";
    SizeToFolder => "Use this size in the folder (those without one)",
        "Usar estas medidas en la carpeta (los que no tienen)";
    SizeToFolderDone => "{size} given to {count} materials.",
        "{size} puesto a {count} materiales.";
    MapsToLoad => "Maps it would load",
        "Mapas que se cargarían";
    NotWired => "(not wired)",
        "(no se conecta)";
    Planks => "{count} loose planks: the first one is used.",
        "{count} lamas sueltas: se usa la primera.";
    MenuToSelection => "Apply to the selection in 3ds Max",
        "Aplicar a la selección de 3ds Max";
    MenuQuickMaterial => "Quick material on the selection in 3ds Max",
        "Material rápido en la selección de 3ds Max";
    MenuToSlate => "Put in the Slate editor",
        "Poner en el editor Slate";
    MenuWindow => "Make the window in 3ds Max",
        "Crear la ventana en 3ds Max";
    PutObjects => "{name} put on {count} objects.",
        "{name} puesto a {count} objetos.";
    PutAlsoSlate => "It is in the active Slate view too.",
        "También está en la vista activa de Slate.";
    PutLibrary => "The library has {count} materials: the others, with the Slate editor.",
        "La biblioteca trae {count} materiales: los demás, con el editor Slate.";
    PutWindow => "{name}: window made in 3ds Max (selected, to move it to its place).",
        "{name}: ventana creada en 3ds Max (seleccionada para moverla a su sitio).";
    PutSlate => "Nodes in the active Slate view: {count}.",
        "Nodos en la vista activa de Slate: {count}.";
    PutSlateFound => "In Slate. Already in the scene, and selected: {count}.",
        "En Slate. Ya estaban en la escena y quedan seleccionados: {count}.";
    PutNoSlate => "The Slate editor could not be opened in 3ds Max.",
        "No se pudo abrir el editor Slate en 3ds Max.";
    PutNothing => "No objects are selected in 3ds Max: select them, or use the Slate editor.",
        "No hay objetos seleccionados en 3ds Max: selecciónalos o usa el editor Slate.";
    PutNoWindow => "No objects are selected in 3ds Max: select the window, or make it.",
        "No hay objetos seleccionados en 3ds Max: selecciona la ventana o créala.";
    IconFolder => "Folder", "Carpeta";
    IconTree => "Tree", "Árbol";
    IconPlant => "Plant", "Planta";
    IconSofa => "Sofa", "Sofá";
    IconChair => "Chair", "Silla";
    IconTable => "Table", "Mesa";
    IconBed => "Bed", "Cama";
    IconLamp => "Lamp", "Lámpara";
    IconBuilding => "Building", "Edificio";
    IconDoor => "Door / window", "Puerta / ventana";
    IconCar => "Vehicle", "Vehículo";
    IconPerson => "People", "Personas";
    IconBath => "Bathroom", "Baño";
    IconKitchen => "Kitchen", "Cocina";
    IconDecor => "Decoration", "Decoración";
    IconImage => "Textures / maps", "Texturas / mapas";
    IconBox => "Box", "Caja";
    IconStar => "Star", "Estrella";
    ColorRed => "Red", "Rojo";
    ColorOrange => "Orange", "Naranja";
    ColorAmber => "Amber", "Ámbar";
    ColorGreen => "Green", "Verde";
    ColorTurquoise => "Turquoise", "Turquesa";
    ColorBlue => "Blue", "Azul";
    ColorViolet => "Violet", "Violeta";
    ColorPink => "Pink", "Rosa";
    ColorGrey => "Grey", "Gris";
    Favorites => "Favourites",
        "Favoritos";
    FavoriteAdd => "Add to favourites",
        "Añadir a favoritos";
    FavoriteRemove => "Remove from favourites",
        "Quitar de favoritos";
    FolderColor => "Colour",
        "Color";
    FolderNoColor => "No colour",
        "Sin color";
    FolderIcon => "Icon",
        "Icono";
    FolderIconAuto => "By its name",
        "Automático (por el nombre)";
    FolderReveal => "Show in Explorer",
        "Mostrar en el Explorador";
    FolderHide => "Hide this folder",
        "Ocultar esta carpeta";
    FolderHideName => "Hide all those called {name}",
        "Ocultar todas las que se llamen {name}";
    MenuPreviewSelection => "Make its preview with what is selected in 3ds Max",
        "Hacer su preview con lo seleccionado en 3ds Max";
    MenuPreviewView => "Make its preview from my view in 3ds Max",
        "Hacer su preview desde mi vista de 3ds Max";
    PreviewMaking => "3ds Max is making the preview…",
        "3ds Max está haciendo la preview…";
    PreviewMade => "Preview saved.",
        "Preview guardada.";
    PreviewNotMade => "The preview could not be made (see the MAXScript Listener).",
        "No se pudo hacer la preview (mira el MAXScript Listener).";
    Relink => "Relink",
        "Re-enlazar";
    RelinkScene => "Lost files of the scene open in 3ds Max",
        "Archivos perdidos de la escena abierta en 3ds Max";
    RelinkSelected => "Inside the .max of those selected ({count} files)…",
        "Dentro de los .max seleccionados ({count} archivos)…";
    RelinkAll => "Inside the .max of all those here ({count} files)…",
        "Dentro de los .max de todos los de aquí ({count} archivos)…";
    RelinkingScene => "Looking for the lost files of the scene (large folders take a while)…",
        "Buscando los archivos perdidos de la escena (en carpetas grandes tarda)…";
    RelinkAsk => "The paths inside {count} .max files of the library are going to be written again. Go on?",
        "Se van a reescribir las rutas de dentro de {count} archivos .max de la biblioteca. ¿Seguir?";
    Relinked => "Paths found: {fixed}. Still lost: {missing}.",
        "Rutas encontradas: {fixed}. Siguen perdidas: {missing}.";
    RelinkFailed => "Files that could not be written: {count}.",
        "Archivos que no se pudieron escribir: {count}.";
    Settings => "Settings",
        "Ajustes";
    Accept => "Accept",
        "Aceptar";
    Choose => "Choose…",
        "Elegir…";
    Welcome => "Welcome to OpenLibrary. Choose here whether you share a workspace with your team, add the folders of your library in Tabs, and connect your 3ds Max.",
        "Bienvenido a OpenLibrary. Elige aquí si compartes un espacio de trabajo con tu equipo, añade las carpetas de tu biblioteca en Pestañas y conecta tu 3ds Max.";
    PageTabs => "Tabs",
        "Pestañas";
    PageImport => "Import",
        "Importación";
    PagePreview => "Preview",
        "Preview";
    PageMax => "3ds Max",
        "3ds Max";
    PageWorkspace => "Workspace",
        "Espacio de trabajo";
    PageLanguage => "Language",
        "Idioma";
    SetTabs => "Tabs of the window",
        "Pestañas de la ventana";
    SetNewTab => "New tab",
        "Nueva pestaña";
    SetRemoveTab => "Remove",
        "Quitar";
    SetNothingDeleted => "Removing a tab or a folder deletes nothing from the disk.",
        "Quitar una pestaña o una carpeta no borra nada del disco.";
    SetName => "Name",
        "Nombre";
    SetContent => "Content",
        "Contenido";
    SetOpens => "When it opens, show",
        "Al abrir, mostrar";
    SetAddFolder => "Add folder…",
        "Añadir carpeta…";
    KindModels => "3D models",
        "Modelos 3D";
    KindMaterials => "Materials",
        "Materiales";
    KindHdri => "HDRI (environments)",
        "HDRI (entornos)";
    HintHdri => "The .hdr of the folders, with the picture of the same name as their preview. Drag one onto 3ds Max to have it as the environment of the scene.",
        "Los .hdr de las carpetas, con la imagen del mismo nombre como preview. Arrastra uno a 3ds Max para ponerlo de entorno de la escena.";
    CapHdri => "HDRI",
        "HDRI";
    HdriPreview => "Its preview: {file}",
        "Su preview: {file}";
    HdriNoPreview => "No picture beside it: its preview is made from the HDRI itself.",
        "No tiene imagen al lado: su preview se hace del propio HDRI.";
    ToEnvironment => "Use as environment",
        "Poner de entorno";
    MenuEnvironment => "Put it as the environment of the scene (Rendering › Environment), as a spherical map",
        "Ponerlo de entorno de la escena (Rendering › Environment), como mapa esférico";
    PutEnvironment => "{name} is the environment of the scene.",
        "{name} es el entorno de la escena.";
    KindTextures => "Textures",
        "Texturas";
    KindInteriors => "Interiors (wParallax)",
        "Interiores (wParallax)";
    ShowBoth => "Everything, the favourites first",
        "Todo, con los favoritos primero";
    ShowFavorites => "Only the favourites",
        "Solo los favoritos";
    ShowAll => "Everything",
        "Todo (sin poner los favoritos primero)";
    ImpGroup => "Group the model",
        "Agrupar el modelo al importar";
    ImpLayer => "Layer",
        "Capa";
    LayerAsset => "A layer with the model's name",
        "Capa con el nombre del modelo";
    LayerCurrent => "The current layer",
        "Capa actual";
    LayerFile => "The layers of the file",
        "Mantener las capas del archivo";
    ImpObjects => "Repeated objects",
        "Objetos duplicados";
    DupRenameAuto => "Rename them",
        "Renombrar automáticamente";
    DupBoth => "Keep both (same name)",
        "Mantener ambos (mismo nombre)";
    DupSkip => "Skip them",
        "Saltar los repetidos";
    DupReplace => "Replace those of the scene",
        "Reemplazar los de la escena";
    DupAsk => "Ask each time",
        "Preguntar cada vez";
    ImpMaterials => "Repeated materials",
        "Materiales duplicados";
    MatScene => "Use the scene's",
        "Usar los de la escena";
    MatFile => "Use the file's",
        "Usar los del archivo";
    MatRename => "Rename them",
        "Renombrar";
    ImpLights => "Bring the lights",
        "Importar luces";
    ImpCameras => "Bring the cameras",
        "Importar cámaras";
    ImpSurface => "Rest on surfaces when placing",
        "Apoyar sobre superficies al colocar";
    ImpMultiple => "Go on placing instances with each click (Esc ends)",
        "Seguir colocando instancias con cada clic (Esc para terminar)";
    ProxyMode => "Mode",
        "Modo";
    ProxySingle => "One proxy per model",
        "Todo en uno (un proxy por modelo)";
    ProxyPerObject => "One per object",
        "Uno por objeto";
    ProxyDisplay => "In the viewport",
        "Ver en el visor";
    ProxyBox => "Box (the lightest)",
        "Caja (lo más ligero)";
    ProxyPoints => "Preview (points)",
        "Vista previa (nube de puntos)";
    ProxyMesh => "Whole mesh",
        "Malla completa";
    ProxyWhere => "Save the proxies",
        "Guardar proxies";
    ProxyBeside => "Beside the model (_proxies folder)",
        "Junto al modelo (carpeta _proxies)";
    ProxyCustom => "In another folder",
        "En otra carpeta";
    ImpRelink => "Find the lost textures when importing",
        "Re-enlazar texturas perdidas al importar";
    ImpDirs => "More folders to look in (besides the model's)",
        "Carpetas extra donde buscar (además de la del modelo)";
    PrevSize => "Size (px)",
        "Tamaño (px)";
    PrevMethod => "Method",
        "Método";
    PrevRender => "Render with the scene's renderer",
        "Render con el motor de la escena";
    PrevViewport => "Capture of the viewport (quick)",
        "Captura del visor (rápido)";
    PrevMargin => "Margin around",
        "Margen de encuadre";
    PrevElevation => "Camera height (°)",
        "Altura de cámara (°)";
    PrevAzimuth => "Camera turn (°)",
        "Giro de cámara (°)";
    BridgeWhat => "To drag models and materials into the scene, each 3ds Max needs a small bridge, without windows or menus, which listens only on this computer. Restart 3ds Max after installing it.",
        "Para arrastrar modelos y materiales a la escena, cada 3ds Max necesita un puente pequeño, sin ventanas ni menús, que escucha solo en este equipo. Reinicia 3ds Max después de instalarlo.";
    BridgeToolbar => "With a button that opens OpenLibrary, beside those of the other Open3D apps",
        "Con un botón que abre OpenLibrary, junto a los de las demás apps Open3D";
    BridgeAbsent => "not installed",
        "no instalado";
    BridgeIsOld => "out of date",
        "desactualizado";
    BridgeInstalled => "installed",
        "instalado";
    InstallAgain => "Install again",
        "Reinstalar";
    BridgeRemove => "Remove",
        "Quitar";
    BridgeAskRemove => "Remove the bridge of {max}?",
        "¿Quitar el puente de {max}?";
    BridgeRemoved => "The bridge of {max} was removed.",
        "Se ha quitado el puente de {max}.";
    BridgeNoMax => "No 3ds Max 2025 or later was found on this computer.",
        "No se encuentra 3ds Max 2025 o posterior en este equipo.";
    WsWhat => "If several of you work with one library, choose the same folder of the server: the tabs and their folders, the hidden folders, the folder icons, the sizes of each material and the preview settings are kept there, and the whole team sees them. What is yours (favourites, renderers shown, the buttons of the Materials bar, thumbnail size) stays on your computer.",
        "Si trabajáis varios con la misma biblioteca, elegid todos la misma carpeta del servidor: las pestañas y sus carpetas, las carpetas ocultas, los iconos de carpeta, las medidas de cada material y los ajustes de preview se guardan ahí y los ve todo el equipo. Lo tuyo (favoritos, motores que se ven, botones de la barra de Materiales, tamaño de miniatura) se queda en tu equipo.";
    WsAlone => "Only on this computer",
        "Solo en este equipo";
    WsShared => "In a shared folder",
        "En una carpeta compartida";
    WsLocal => "Everything is kept on this computer.",
        "Todo se guarda solo en este equipo.";
    WsOffline => "The shared workspace cannot be reached: this computer's last copy is used, and the changes are joined when it is back.",
        "Sin conexión con el espacio de trabajo compartido: se usa la última copia de este equipo y los cambios se juntan al volver.";
    WsJoined => "You are in this workspace.",
        "Estás en este espacio de trabajo.";
    WsWillJoin => "When you accept, that workspace is used; if there is none, it is made with your tabs and sizes.",
        "Al aceptar se usa ese espacio de trabajo; si no existe, se crea con tus pestañas y medidas.";
    WsTip => "Write the folders of the tabs the same way on every computer (better \\\\SERVER\\… than a drive letter).",
        "Escribid igual las carpetas de las pestañas en todos los equipos (mejor \\\\SERVIDOR\\… que una letra de unidad).";
    WsNotFound => "That folder was not found.",
        "No se encuentra esa carpeta.";
    WsAskTheirs => "That folder has the team's workspace: its tabs, hidden folders and sizes take the place of yours. Accept again to go on.",
        "Esa carpeta ya tiene el espacio de trabajo del equipo: sus pestañas, carpetas ocultas y medidas sustituyen a las tuyas. Pulsa Aceptar otra vez para seguir.";
    WsRefreshed => "Updated with what the team changed.",
        "Actualizado con los cambios del equipo.";
    LanguageWhat => "The language of every Open3D app.",
        "El idioma de todas las aplicaciones Open3D.";
    LanguageWindows => "That of Windows",
        "El de Windows";
    RefreshHint => "Look for changes in the folders (right click: read everything again)",
        "Buscar cambios en las carpetas (clic derecho: volver a leerlo todo)";
    RefreshQuick => "Look for changes",
        "Buscar cambios";
    RefreshAll => "Read everything again",
        "Volver a leerlo todo";
    ThemeLight => "Light mode",
        "Modo claro";
    ThemeDark => "Dark mode",
        "Modo oscuro";
    InfoHint => "Show or hide the information of the selected card",
        "Mostrar u ocultar la información de lo seleccionado";
    PinHint => "Always on top of the other windows",
        "Siempre por encima de las demás ventanas";
    ThumbSize => "Size of the thumbnails",
        "Tamaño de las miniaturas";
    MaxNone => "No 3ds Max",
        "Sin 3ds Max";
    MaxNoneHint => "No 3ds Max with the bridge is open. It connects by itself when one opens.",
        "No hay ningún 3ds Max abierto con el puente. Se conecta solo al abrir uno.";
    MaxHint => "The models go here. With several open, to the one in front or the one under the mouse.",
        "Los modelos van aquí. Con varios abiertos, al que esté delante o al que tenga el ratón.";
    Folders => "Folders",
        "Carpetas";
    Subfolders => "Include subfolders",
        "Incluir subcarpetas";
    ResultsOf => "Results of «{text}»",
        "Resultados de «{text}»";
    CatalogTip => "Open a download (zip, rar, 7z or a folder), sort its files and save it in the library",
        "Abrir una descarga (zip, rar, 7z o una carpeta), repartir sus archivos y guardarla en la biblioteca";
    PreviewTip => "Make previews: of the selected model with what is open in 3ds Max, or of many in the background",
        "Generar previews: del modelo seleccionado con lo que tengas en 3ds Max, o de muchos en segundo plano";
    RelinkTip => "Find lost textures and files: in the scene, or inside the .max of the library",
        "Buscar texturas y archivos perdidos: en la escena, o dentro de los .max de la biblioteca";
    FilterWarn => "With warnings",
        "Con avisos";
    FilterWarnTip => "Only those with files not found (of the ones looked at so far)",
        "Solo los que tienen archivos sin encontrar (de los que ya se han mirado)";
    FilterNoPreview => "Without preview",
        "Sin preview";
    FilterNoPreviewTip => "Only those without an image of their own",
        "Solo los que no tienen imagen propia";
    SortName => "Name A–Z",
        "Nombre A–Z";
    SortRecent => "Newest",
        "Más recientes";
    ShowNames => "Names",
        "Nombres";
    ShowNamesTip => "Cards with the name below, or only the images",
        "Tarjetas con el nombre debajo, o solo las imágenes";
    NothingMatches => "Nothing matches «{text}».",
        "Nada coincide con «{text}».";
    NothingPasses => "Nothing here passes the filters.",
        "Nada de aquí pasa los filtros.";
    NoFavorites => "No favourites yet: mark them with the heart of each card.",
        "Aún no hay favoritos: márcalos con el corazón de cada tarjeta.";
    NoMaxFile => "no .max file",
        "sin archivo .max";
    TipMissing => "Files not found: {count}",
        "Archivos sin encontrar: {count}";
    OpenNewMax => "Open in a new 3ds Max",
        "Abrir en un 3ds Max nuevo";
    OpenHere => "Open in the connected 3ds Max",
        "Abrir en el 3ds Max conectado";
    RevealGone => "It is no longer where it was: its folder is shown, and the tab is read again.",
        "Ya no está donde estaba: se abre su carpeta y se vuelve a leer la pestaña.";
    MenuDelete => "Delete…",
        "Borrar…";
    DeleteTitle => "Delete {name}",
        "Borrar {name}";
    DeleteTitleMany => "Delete {count} items",
        "Borrar {count} elementos";
    DeleteHead => "Untick what you want to keep:",
        "Desmarca lo que quieras conservar:";
    DeleteFolder => "the folder of its maps",
        "la carpeta de sus mapas";
    DeleteNote => "They go to {folder}. To have them back, or to free their space, open that folder in Explorer.",
        "Van a {folder}. Para recuperarlos, o para liberar su espacio, abre esa carpeta en el Explorador.";
    DeleteScenes => "The scenes that use these files from the library will no longer find them.",
        "Las escenas que usen estos archivos desde la biblioteca dejarán de encontrarlos.";
    DeleteGo => "Delete {count}",
        "Borrar {count}";
    DeleteSee => "See what was deleted",
        "Ver lo borrado";
    DeleteDone => "Deleted: {count}. They are in {folder}.",
        "Borrados: {count}. Están en {folder}.";
    DeleteFailed => "Not deleted: {count}. {error}",
        "Sin borrar: {count}. {error}";
    CopyPath => "Copy its path",
        "Copiar la ruta";
    MenuRelink => "Find the lost paths inside its .max…",
        "Re-enlazar las rutas de dentro del .max…";
    SelectOne => "Select a model to see its information.",
        "Selecciona un modelo para ver su información.";
    SelectedCount => "{count} models selected",
        "{count} modelos seleccionados";
    LookHint => "See it large (space bar)",
        "Verla en grande (barra espaciadora)";
    LookKeys => "arrows or wheel: next · space, Esc or click: close",
        "flechas o rueda: siguiente · espacio, Esc o clic: cerrar";
    OpenInMax => "Open in 3ds Max",
        "Abrir en 3ds Max";
    OpenInMaxTip => "Opens the .max itself in a new 3ds Max, to edit it",
        "Abre el propio .max en un 3ds Max nuevo, para editarlo";
    Place => "Place",
        "Colocar";
    PlaceTip => "Merge and place: it follows the mouse until a click",
        "Merge and place: sigue al ratón hasta que hagas clic";
    Proxy => "Proxy",
        "Proxy";
    ProxyTip => "Merge as a Corona or V-Ray proxy",
        "Merge como proxy de Corona o V-Ray";
    Original => "Original",
        "Original";
    OriginalTip => "Merge in its original place",
        "Merge en su posición original";
    HintNoMax => "Open a 3ds Max with the bridge to bring it into the scene.",
        "Abre un 3ds Max con el puente para traerlo a la escena.";
    HintProxyEngine => "Proxies need Corona or V-Ray as the renderer of the scene.",
        "Los proxies necesitan Corona o V-Ray como motor de la escena.";
    SceneEngine => "the scene's",
        "el de la escena";
    Unreachable => "It cannot be reached now.",
        "Ahora no se puede acceder.";
    StatsUnread => "Faces and vertices not read yet.",
        "Caras y vértices sin leer.";
    StatsReading => "Reading faces and vertices…",
        "Leyendo caras y vértices…";
    StatsReadAgain => "Read again",
        "Volver a leer";
    StatsTip => "Opens its .max in a 3ds Max in the background to count",
        "Abre sus .max en un 3ds Max en segundo plano para contarlos";
    StatsPlain => "Without displacement or animation",
        "Sin desplazamiento ni animación";
    Checking => "Looking at them…",
        "Comprobando…";
    FilesNone => "It has no external files.",
        "No tiene archivos externos.";
    FilesNearby => "{count} are in the model's folder: they are relinked by themselves on import.",
        "{count} están en la carpeta del modelo: se re-enlazan solos al importar.";
    FilesNotFound => "Not found ({count}):",
        "Sin encontrar ({count}):";
    FilesMore => "… and {count} more",
        "… y {count} más";
    MissingTip => "Relink them, or remove them from the .max",
        "Re-enlazarlos o quitarlos del .max";
    ProxyReady => "Made already: it comes in at once.",
        "Ya está hecho: entra al momento.";
    ProxyNotYet => "Not made yet: it is made the first time.",
        "Aún no está hecho: se crea la primera vez.";
    PreviewNone => "It has no preview: make it with the Previews button.",
        "No tiene preview: hazla con el botón Previews.";
    InstanceProxy => "Instance of the proxy of the scene",
        "Instancia del proxy que ya hay";
    InstanceModel => "Instance of the geometry of the scene",
        "Instancia de la geometría que ya hay";
    Again => "again",
        "de nuevo";
    HereAlready => "It is in the scene already.",
        "Ya está en la escena.";
    HereAsking => "Looking whether the scene has it…",
        "Mirando si la escena ya lo tiene…";
    HereNot => "How does it come in?",
        "¿Cómo entra?";
    ExistsAsk => "{name} is in the scene already. Make an instance of it, or bring it in again (3ds Max asks what to do with the names and the materials)?",
        "{name} ya está en la escena. ¿Haces una instancia o entra de nuevo (3ds Max pregunta qué hacer con los nombres y los materiales)?";
    BringAgain => "Bring it in again",
        "Que entre de nuevo";
    VersionAsk => "The scene uses {engine} and {name} has no such version. Which one comes in?",
        "La escena usa {engine} y {name} no tiene esa versión. ¿Cuál entra?";
    Opening => "3ds Max is opening it…",
        "3ds Max lo está abriendo…";
    Opened => "{name} opened in 3ds Max.",
        "{name} abierto en 3ds Max.";
    OpeningNew => "Opening {name} in a new 3ds Max…",
        "Abriendo {name} en un 3ds Max nuevo…";
    HideNames => "Hide folders by name…",
        "Ocultar carpetas por nombre…";
    HideNamesAsk => "Names of folders to hide in every tab, separated by commas (* stands for anything):",
        "Nombres de carpetas que ocultar en todas las pestañas, separados por comas (* vale por cualquier cosa):";
    FoldersHidden => "Hidden folders ({count})",
        "Carpetas ocultas ({count})";
    FolderShowName => "Show again all those called {name}",
        "Volver a mostrar las que se llaman {name}";
    FolderShowAgain => "Show again {name}",
        "Volver a mostrar {name}";
    FolderShowAll => "Show them all",
        "Mostrar todas";
    FolderOpenInside => "Open everything inside",
        "Desplegar todo lo de dentro";
    ImpMissingEngine => "Lacking the renderer's version",
        "Si falta la del motor";
    MissingAsk => "Ask which one comes in",
        "Preguntar cuál usar";
    MissingFallback => "Use the one there is",
        "Usar la que haya sin preguntar";
    SelectedAny => "{count} selected",
        "{count} seleccionados";
    Apply => "Apply",
        "Aplicar";
    QuickMaterial => "Quick material",
        "Material rápido";
    MakeWindow => "Make the window",
        "Crear ventana";
    ToSlate => "To Slate",
        "Al Slate";
    ChipBalls => "Balls",
        "Bolas";
    ChipSized => "With a size",
        "Con medidas";
    TipResolution => "Which resolution is loaded when there are several (if there is not that one, the nearest)",
        "Qué resolución se carga cuando hay varias (si no hay esa, la más cercana)";
    TipDepth => "How deep the room is, against the width of the window. Automatic: that of the sample scenes.",
        "Profundidad de la habitación respecto al ancho de la ventana. Automático: la de las escenas de ejemplo.";
    TipSizeSelect => "Select one material to write its size. Y and Z follow X while it has the proportions of the image.",
        "Selecciona un material para escribir sus medidas. Y y Z siguen a X mientras tenga las proporciones de la imagen.";
    TipReal => "Real World: the maps with their real size, X × Y, and a UVW Map with Real-World Map Size on the object.",
        "Real World: los mapas con su tamaño real, X × Y, y un UVW Map con Real-World Map Size en el objeto.";
    TipTriplanar => "Triplanar: needs no UV, and rules in the render. The object gets a UVW Map that shows its size in the viewport.",
        "Triplanar: no necesita UV y es el que manda en el render. El objeto lleva un UVW Map que enseña su tamaño en el visor.";
    TipUvw => "UVW Map: a box of X × Y × Z on the object. It is the same modifier as Real World: one turns the other off.",
        "UVW Map: una caja de X × Y × Z en el objeto. Es el mismo modificador que Real World: uno apaga el otro.";
    TipRandomize => "Every map goes through a UVW Randomizer: each element of the mesh takes another part of the texture.",
        "Todos los mapas pasan por un UVW Randomizer: cada elemento de la malla coge otra parte de la textura.";
    TipMultimap => "Every map goes through a MultiMap: each element of the mesh changes a little in hue (0.5 %) and gamma (1 %).",
        "Todos los mapas pasan por un MultiMap: cada elemento de la malla cambia un poco de tono (0,5 %) y gamma (1 %).";
    MaxEngines => "Renderers of the models",
        "Motores de los modelos";
    MaxEnginesHint => "Only models with a version of those ticked are shown. With one alone, the cards carry no logo.",
        "Solo se ven los modelos con versión de los marcados. Con uno solo, las tarjetas no llevan logo.";
    MaxEnginesYours => "This is only yours, not the team's.",
        "Esto es solo tuyo, no del equipo.";
    MaxEnginesOther => "Others, or not recognised",
        "Otros o sin reconocer";
    ImpResolution => "Resolution of materials",
        "Resolución de los materiales";
    CapLibrary => ".mat library",
        "Biblioteca .mat";
    CapTexture => "Texture",
        "Textura";
    CapWindow => "Window",
        "Ventana";
    CapSize => "Real size",
        "Tamaño real";
    CapResolutions => "Resolutions",
        "Resoluciones";
    RoomPlane => "Making the window makes a plane of that size; on your own planes or boxes the shader adapts itself.",
        "Al crear la ventana se hace un plano de ese tamaño; en tus planos o cajas el shader se adapta solo.";
    ShapeSquare => "Square",
        "Cuadrada";
    ShapeWide => "Wider than tall",
        "Más ancha que alta";
    ShapeTall => "Taller than wide",
        "Más alta que ancha";
    CopyMaps => "Copy the list of maps",
        "Copiar la lista de mapas";
    CatalogDropHere => "Drag files here",
        "Arrastra aquí los archivos";
    CatalogOpenFile => "Open it, or see it in its folder",
        "Abrirlo, o verlo en su carpeta";
    ChannelColor => "Base colour",
        "Color base / difuso";
    ChannelRough => "Roughness",
        "Roughness";
    ChannelGloss => "Glossiness",
        "Glossiness";
    ChannelRefl => "Reflection",
        "Reflexión";
    ChannelMetal => "Metalness",
        "Metalness";
    ChannelNormal => "Normal",
        "Normal";
    ChannelBump => "Bump",
        "Bump";
    ChannelDisp => "Displacement",
        "Desplazamiento";
    ChannelAo => "Ambient occlusion",
        "Oclusión ambiental";
    ChannelOpacity => "Opacity",
        "Opacidad";
    ChannelEmission => "Emission",
        "Emisión";
    ChannelTransl => "Translucency",
        "Translucidez";
    SetChangeFolder => "Change…",
        "Cambiar…";
    SetRemoveThisTab => "Remove this tab",
        "Quitar esta pestaña";
    SetMoveUp => "Move up",
        "Subir";
    SetMoveDown => "Move down",
        "Bajar";
    SetFoldersOf => "Folders of «{name}»",
        "Carpetas de «{name}»";
    SetRowsHint => "The ticked rows are shown above the folder tree.",
        "Las filas marcadas se ven arriba del árbol de carpetas.";
    SetPicksHint => "Open a folder with its arrow and untick what you do not want in this tab. New folders come ticked.",
        "Abre una carpeta con su flecha y desmarca lo que no quieras en esta pestaña. Las carpetas nuevas salen marcadas.";
    SetShowAll => "Show all",
        "Ver todas";
    SetShowNone => "Hide all",
        "Ocultar todas";
    SetNoSubfolders => "There are no folders inside.",
        "No tiene carpetas dentro.";
    SetHiddenCount => "{count} hidden",
        "{count} ocultas";
    SetAdopted => "«{name}» takes the place of {count} folders of this tab that are inside it. The tab shows the same: the rest of its folders is unticked.",
        "«{name}» sustituye a {count} carpetas de esta pestaña que están dentro de ella. La pestaña enseña lo mismo: el resto de sus carpetas queda sin marcar.";
    SetNoTabs => "Make a tab to add folders to it.",
        "Crea una pestaña para añadirle carpetas.";
    SetLostFolder => "The folders in this colour cannot be reached now.",
        "Las carpetas de este color no se encuentran ahora mismo.";
    PrevImage => "Image",
        "Imagen";
    PrevCamera => "Camera",
        "Cámara";
    PrevNote => "The framing comes from the box of the object, so it works for a chair and for a building. «From my view» uses the active view as it is.",
        "El encuadre se calcula con la caja del objeto, así sirve igual para una silla que para un edificio. «Desde mi vista» usa la vista activa tal cual.";
    BridgeRestart => "After installing it, restart 3ds Max.",
        "Después de instalarlo, reinicia 3ds Max.";
    SetupTitle => "Welcome to OpenLibrary",
        "Bienvenido a OpenLibrary";
    SetupStep1 => "Step 1 of 3 · Workspace",
        "Paso 1 de 3 · Espacio de trabajo";
    SetupStep2 => "Step 2 of 3 · Where to have it at hand",
        "Paso 2 de 3 · Dónde tenerla a mano";
    SetupStep3 => "Step 3 of 3 · Your renderers",
        "Paso 3 de 3 · Tus motores";
    SetupEngines => "Which renderers do you work with?",
        "¿Con qué motores trabajas?";
    SetupEnginesNote => "This is only yours, also with a shared workspace: each colleague chooses their own. You can change it in Settings › 3ds Max.",
        "Esto es solo tuyo, también con un espacio compartido: cada compañero elige los suyos. Puedes cambiarlo en Ajustes › 3ds Max.";
    SetupAlone => "Do you work alone, or with more people?",
        "¿Trabajas solo o con más gente?";
    SetupPickFolder => "Choose the folder of the server where the team's library is, or will be.",
        "Elige la carpeta del servidor donde está, o estará, la biblioteca del equipo.";
    SetupWillUse => "The team's things go to {folder}: if your colleagues choose the same folder, you all see them.",
        "Lo del equipo irá a {folder}: si tus compañeros eligen la misma carpeta, lo veis todos.";
    SetupNext => "Next",
        "Siguiente";
    SetupConnect => "Connect {max}",
        "Conectar {max}";
    SetupBridgeNote => "The bridge adds no window and no menu: it lets you drag from OpenLibrary into the scene. Each 3ds Max that is open has to be restarted.",
        "El puente no añade ventanas ni menús: deja arrastrar desde OpenLibrary a la escena. Cada 3ds Max abierto tiene que reiniciarse.";
    SetupDesktop => "A shortcut on the desktop",
        "Un acceso directo en el escritorio";
    SetupStartMenu => "A shortcut in the Start menu",
        "Un acceso directo en el menú Inicio";
    SetupHasIt => "{place}: it is there already.",
        "{place}: ya está.";
    SetupMade => "Done: {place}.",
        "Hecho: {place}.";
    SetupPin => "To have it on the taskbar: with OpenLibrary open, right-click its icon on the taskbar and choose Pin to taskbar. Windows lets no program pin itself.",
        "Para tenerla en la barra de tareas: con OpenLibrary abierta, clic derecho en su icono de la barra de tareas › Anclar a la barra de tareas. Windows no deja que un programa se ancle solo.";
    SetupRestartMax => "Restart 3ds Max, so that it connects and shows the button.",
        "Reinicia 3ds Max para que se conecte y salga el botón.";
    SetupNotNow => "Not now",
        "Ahora no";
    SetupLater => "Nothing was installed. You can do it in Settings › 3ds Max.",
        "No se ha instalado nada. Puedes hacerlo en Ajustes › 3ds Max.";
    SettingsError => "The settings could not be saved: {error}", "No se pudieron guardar los ajustes: {error}";
}

/// A text with its `{name}` places filled in.
pub fn fill(text: &str, values: &[(&str, &dyn std::fmt::Display)]) -> String {
    values.iter().fold(text.to_string(), |out, (name, value)| out.replace(&format!("{{{name}}}"), &value.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn places(text: &str) -> Vec<String> {
        let mut out: Vec<String> = text.split('{').skip(1).filter_map(|s| s.split_once('}').map(|(name, _)| name.to_string())).collect();
        out.sort();
        out
    }

    #[test]
    fn every_text_has_english_and_spanish_with_the_same_places() {
        for text in Text::ALL {
            let (en, es) = (text.get(Language::English), text.get(Language::Spanish));
            assert!(!en.trim().is_empty(), "{text:?} has no English");
            assert!(!es.trim().is_empty(), "{text:?} has no Spanish");
            assert_eq!(places(en), places(es), "{text:?} names other values in Spanish");
        }
    }

    #[test]
    fn the_fonts_have_every_letter_and_sign() {
        use eframe::egui;
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear(); // the fonts load in a frame
        // besides the texts, the signs the windows draw with a font
        let mut all = String::from("+−×^·…");
        for text in Text::ALL {
            all.push_str(text.get(Language::English));
            all.push_str(text.get(Language::Spanish));
        }
        for c in all.chars().filter(|c| !c.is_control()) {
            assert!(ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::default(), c)), "{c:?}");
        }
    }

    #[test]
    fn places_are_filled() {
        let text = Text::FilesMissing.get(Language::Spanish);
        assert_eq!(fill(text, &[("missing", &2), ("count", &9)]), "faltan 2 de 9 archivos");
    }
}
