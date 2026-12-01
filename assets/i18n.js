/* Traducciones. El texto en español es la clave; cada idioma nuevo es un bloque más en DICT y una entrada en LANGS.
   Los huecos van entre llaves ({n}, {name}) y se rellenan con el segundo argumento de tr(). */
(() => {
  const LANGS = { es: { name: 'Español', locale: 'es-ES' }, en: { name: 'English', locale: 'en-GB' } };
  const DICT = {
    en: {
      // Configuración
      'Nueva sesión de revisión': 'New review session',
      'Revisa una carpeta elemento a elemento y decide qué conservar y qué descartar.': 'Review a folder one item at a time and decide what to keep and what to discard.',
      'Ubicaciones': 'Locations',
      'Carpeta a explorar': 'Folder to review',
      'obligatoria': 'required',
      'opcional': 'optional',
      'Los archivos y carpetas que vas a revisar.': 'The files and folders you are going to review.',
      'Sin seleccionar': 'Not selected',
      'Ninguna': 'None',
      'Examinar...': 'Browse...',
      'Quitar': 'Remove',
      'Carpeta de destino': 'Destination folder',
      'Lo que conserves se moverá aquí. Si no eliges ninguna, se queda donde está y se marca como procesado.': 'What you keep is moved here. If you choose none, it stays where it is and is marked as processed.',
      'Carpeta de eliminación': 'Discard folder',
      'Lo que descartes se moverá aquí en lugar de borrarse. Si no eliges ninguna, irá a la papelera de reciclaje.': 'What you discard is moved here instead of being deleted. If you choose none, it goes to the Recycle Bin.',
      'Opciones': 'Options',
      'Mantener la estructura de subcarpetas al mover a destino o eliminación': 'Keep the subfolder structure when moving to the destination or discard folder',
      'Progreso de la revisión': 'Review progress',
      'Si no usas carpeta de destino, lo que conservas se queda en su sitio y se marca como revisado para no volver a mostrártelo. Este botón quita esas marcas en la carpeta a explorar y vuelve a mostrar todo.': 'Without a destination folder, what you keep stays in place and is marked as reviewed so it is not shown again. This button removes those marks in the folder to review and shows everything again.',
      'Volver a mostrar todo en la carpeta a explorar': 'Show everything again in the folder to review',
      'Atajos de teclado': 'Keyboard shortcuts',
      'Pulsa «Añadir» y después la tecla o combinación que quieras usar. Puedes asignar varias a cada acción.': 'Click “Add” and then press the key or combination you want to use. Each action can have several.',
      'Restablecer atajos': 'Reset shortcuts',
      'Empezar': 'Start',
      'Ajustes y progreso guardados en %APPDATA%\\basureador': 'Settings and progress are saved in %APPDATA%\\basureador',
      'Información': 'About',
      'Listo: 1 elemento vuelve a aparecer como pendiente': 'Done: 1 item is pending again',
      'Listo: {n} elementos vuelven a aparecer como pendientes': 'Done: {n} items are pending again',
      'No había nada marcado en esa carpeta': 'Nothing was marked in that folder',
      // Revisión
      'Configuración': 'Settings',
      'Carpeta superior': 'Parent folder',
      'Deshacer': 'Undo',
      'Por nombre': 'By name', 'Por tamaño': 'By size', 'Por fecha': 'By date', 'Por tipo': 'By type',
      'Todos': 'All', 'Carpetas': 'Folders', 'Imágenes': 'Images', 'Vídeos': 'Videos',
      'Modelos 3D': '3D models', 'Documentos': 'Documents', 'Hojas de cálculo': 'Spreadsheets', 'Texto/código': 'Text/code', 'Otros': 'Other',
      'Ocultar ya procesados': 'Hide processed',
      'Arrastra para cambiar el ancho. Doble clic: ocultar/mostrar': 'Drag to change the width. Double click: hide/show',
      'Arrastra para cambiar el alto. Doble clic: ocultar/mostrar': 'Drag to change the height. Double click: hide/show',
      'Arrastra para cambiar a la vez el ancho de la lista y el alto del panel inferior. Doble clic: tamaño mínimo': 'Drag to resize the list and the bottom panel at once. Double click: minimum size',
      'DESCARTAR': 'DISCARD', 'CONSERVAR': 'KEEP', 'Abrir': 'Open', 'Saltar': 'Skip',
      'Acerca de Basureador': 'About Basureador',
      'Cerrar (Esc)': 'Close (Esc)',
      '{n} pendientes · {m} marcados': '{n} pending · {m} marked',
      'listo': 'done',
      '{n} el.': '{n} it.',
      'Nada que mostrar con este filtro.': 'Nothing to show with this filter.',
      '{n} elementos': '{n} items',
      'Mostrar en el Explorador': 'Show in File Explorer',
      'LISTO': 'DONE', 'VACÍA': 'EMPTY',
      'Todo revisado en esta carpeta': 'Everything in this folder is reviewed',
      'Esta carpeta no tiene elementos': 'This folder has no items',
      'Has terminado con la carpeta principal.': 'You are done with the main folder.',
      'Puedes volver a la carpeta superior.': 'You can go back to the parent folder.',
      'Volver a la carpeta superior': 'Back to the parent folder',
      'Carpeta vacía. Puedes descartarla.': 'Empty folder. You can discard it.',
      '{n} elementos dentro. Conservar/Descartar afecta a la carpeta completa.': '{n} items inside. Keep/Discard applies to the whole folder.',
      'Abrir carpeta': 'Open folder',
      'Abrir con el programa predeterminado': 'Open with the default program',
      'No se pudo previsualizar esta imagen.': 'This image could not be previewed.',
      'El visor integrado no puede reproducir este formato/códec.': 'The built-in player cannot play this format/codec.',
      'Cargando modelo... (arrastra para rotar, rueda para zoom, clic derecho para mover)': 'Loading model... (drag to rotate, wheel to zoom, right click to move)',
      'Arrastra para rotar, rueda para zoom, clic derecho para mover': 'Drag to rotate, wheel to zoom, right click to move',
      'No se pudo mostrar el modelo 3D: {error}': 'The 3D model could not be shown: {error}',
      'Formato 3D no soportado': 'Unsupported 3D format',
      'visor 3D': '3D viewer', 'visor de documentos': 'document viewer',
      'El archivo es demasiado grande para previsualizarlo aquí.': 'The file is too large to preview here.',
      'Cargando documento...': 'Loading document...',
      'No se pudo mostrar este documento: {error}': 'This document could not be shown: {error}',
      '… (archivo recortado)': '… (file truncated)',
      'Sin previsualización para este tipo de archivo.': 'No preview for this type of file.',
      'No se pudo leer el archivo': 'The file could not be read',
      'Hoja vacía.': 'Empty sheet.',
      'Se muestran {r} de {tr} filas y {c} de {tc} columnas': 'Showing {r} of {tr} rows and {c} of {tc} columns',
      'El libro no tiene hojas': 'The workbook has no sheets',
      'El archivo está dañado o no es un documento válido.': 'The file is damaged or is not a valid document.',
      '«{name}» contiene {n} elementos. ¿Descartar la carpeta completa?': '“{name}” contains {n} items. Discard the whole folder?',
      'Enviando a la papelera...': 'Sending to the Recycle Bin...',
      'Moviendo...': 'Moving...',
      'Deshaciendo...': 'Undoing...',
      'La carpeta «{name}» ya no existe: se vuelve a «{back}»': 'The folder “{name}” no longer exists: going back to “{back}”',
      'La carpeta explorada ya no existe': 'The folder being reviewed no longer exists',
      '1 eliminado': '1 removed', '{n} eliminados': '{n} removed', '1 nuevo': '1 new', '{n} nuevos': '{n} new',
      'Lista actualizada (cambios fuera de la aplicación): {changes}': 'List updated (changes made outside the app): {changes}',
      'El elemento actual ha cambiado fuera de la aplicación': 'The current item changed outside the app',
      'La carpeta está vacía': 'The folder is empty',
      // Portapapeles y menús
      'imagen no cargada': 'image not loaded', 'sin datos': 'no data',
      'Texto copiado': 'Text copied', 'Ruta copiada': 'Path copied', 'Imagen copiada': 'Image copied',
      'Carpeta copiada: pégala en el Explorador': 'Folder copied: paste it in File Explorer',
      'Archivo copiado: pégalo en el Explorador o en otra aplicación': 'File copied: paste it in File Explorer or another app',
      'Copiar texto seleccionado': 'Copy selected text', 'Copiar imagen': 'Copy image', 'Copiar carpeta': 'Copy folder',
      'Copiar archivo': 'Copy file', 'Copiar ruta': 'Copy path',
      'Descartar carpetas vacías...': 'Discard empty folders...',
      'Buscar y descartar duplicados...': 'Find and discard duplicates...',
      'Ocultando procesados': 'Hiding processed items', 'Mostrando procesados': 'Showing processed items',
      // Herramientas de carpeta
      'se moverán a la carpeta de eliminación': 'they will be moved to the discard folder',
      'se enviarán a la papelera de reciclaje': 'they will be sent to the Recycle Bin',
      'Descartando carpetas...': 'Discarding folders...', 'Descartando duplicados...': 'Discarding duplicates...',
      'Carpetas descartadas: {n}.': 'Folders discarded: {n}.', 'Duplicados descartados: {n}.': 'Duplicates discarded: {n}.',
      'No se pudieron mover: {n}.': 'Could not be moved: {n}.',
      'Ctrl+Z lo deshace.': 'Ctrl+Z undoes it.',
      'Buscando carpetas vacías...': 'Looking for empty folders...',
      'No hay carpetas vacías dentro de «{name}»': 'There are no empty folders inside “{name}”',
      'Descartar carpetas vacías': 'Discard empty folders',
      'dentro de «{name}»': 'inside “{name}”',
      'Se consideran vacías las carpetas sin archivos (aunque tengan otras carpetas vacías dentro, o solo desktop.ini / thumbs.db). Al confirmar {where}.': 'Folders without files count as empty (even if they hold other empty folders, or only desktop.ini / thumbs.db). When you confirm, {where}.',
      'Cancelar': 'Cancel',
      'Cerrar': 'Close',
      'Incluir subcarpetas': 'Include subfolders',
      '{n} de {total} seleccionadas': '{n} of {total} selected',
      'Descartar 1 carpeta': 'Discard 1 folder', 'Descartar {n} carpetas': 'Discard {n} folders',
      'Buscando duplicados (se compara el contenido)...': 'Looking for duplicates (comparing contents)...',
      'No hay duplicados en «{name}» ({n} archivos revisados)': 'No duplicates in “{name}” ({n} files checked)',
      '«X es duplicado de Y» significa que X y Y tienen exactamente el mismo contenido. En cada grupo se conserva el elegido (por defecto, el que no parece una copia y es más antiguo) y se descartan los demás. Al confirmar {where}.': '“X is a duplicate of Y” means X and Y have exactly the same contents. In each group the selected file is kept (by default, the oldest one that does not look like a copy) and the others are discarded. When you confirm, {where}.',
      '{n} archivos iguales · {size} cada uno · se liberan {freed}': '{n} identical files · {size} each · frees {freed}',
      'Duplicado de «{name}»': 'Duplicate of “{name}”',
      'Se conserva': 'Kept', 'Se descarta': 'Discarded',
      '{n} duplicados · {size}': '{n} duplicates · {size}',
      'Descartar 1 duplicado': 'Discard 1 duplicate', 'Descartar {n} duplicados': 'Discard {n} duplicates',
      'Archivos duplicados': 'Duplicate files',
      '{g} grupos · {n} archivos revisados en «{name}»': '{g} groups · {n} files checked in “{name}”',
      // Atajos
      'Decisión': 'Decision', 'Descartar': 'Discard', 'Conservar': 'Keep',
      'Navegación': 'Navigation', 'Elemento anterior': 'Previous item', 'Elemento siguiente': 'Next item',
      'Abrir la carpeta seleccionada': 'Open the selected folder',
      'Archivo': 'File', 'Copiar (las imágenes como imagen, el resto como archivo)': 'Copy (images as an image, the rest as a file)',
      'Copiar el archivo': 'Copy the file', 'Copiar la ruta': 'Copy the path', 'Pausa / reproducir': 'Pause / play',
      'Vista': 'View', 'Mostrar/ocultar la lista lateral': 'Show/hide the side list', 'Mostrar/ocultar el panel inferior': 'Show/hide the bottom panel',
      'Ocultar/mostrar ya procesados': 'Hide/show processed items', 'Cambiar el orden': 'Change the order', 'Cambiar el filtro': 'Change the filter',
      'Volver a la configuración': 'Back to settings',
      'Espacio': 'Space', 'Supr': 'Del', 'Intro': 'Enter', 'Retroceso': 'Backspace',
      'sin asignar': 'not set',
      'Deshacer la última acción': 'Undo the last action', 'Orden': 'Order', 'Filtro': 'Filter',
      'Pulsa una tecla... (Esc cancela)': 'Press a key... (Esc cancels)',
      'Añadir': 'Add',
      '«{key}» estaba asignada a «{from}»; ahora es de «{to}».': '“{key}” was assigned to “{from}”; it now belongs to “{to}”.',
      // Información
      'Se muestran directamente.': 'Shown directly.',
      'Vídeo': 'Video',
      'Se reproduce con los códecs de Windows (MP4/H.264, WebM y MKV/H.264 siempre; HEVC, AVI, WMV, etc. dependen de tu sistema). Si no se puede, aparece el botón para abrirlo fuera.': 'Played with Windows codecs (MP4/H.264, WebM and MKV/H.264 always; HEVC, AVI, WMV, etc. depend on your system). If it cannot be played, a button lets you open it elsewhere.',
      'Reproductor integrado (según códecs de Windows).': 'Built-in player (depending on Windows codecs).',
      'Visor de PDF integrado.': 'Built-in PDF viewer.',
      'Rotar con el ratón, zoom con la rueda. Las texturas deben estar junto al modelo; el OBJ no carga su .mtl.': 'Rotate with the mouse, zoom with the wheel. Textures must sit next to the model; OBJ does not load its .mtl.',
      'Vista aproximada del contenido (texto, tablas e imágenes). La maquetación puede diferir de Word. El formato antiguo .doc no se previsualiza.': 'Approximate view of the contents (text, tables and images). The layout may differ from Word. The old .doc format is not previewed.',
      'Se muestran los valores de cada hoja (hasta 1000 filas y 60 columnas), sin formato ni fórmulas.': 'Shows the values of each sheet (up to 1,000 rows and 60 columns), without formatting or formulas.',
      'Texto y código': 'Text and code',
      'Se muestran los primeros 256 KB.': 'The first 256 KB are shown.',
      'versión {v}': 'version {v}',
      'Cerrar diálogos / cancelar': 'Close dialogs / cancel',
      'Qué hace': 'What it does',
      'Recorre una carpeta elemento a elemento para que decidas qué conservar y qué descartar. Conservar mueve al destino (o marca como procesado si no hay destino). Descartar mueve a la carpeta de eliminación (o a la papelera si no hay).': 'Goes through a folder one item at a time so you can decide what to keep and what to discard. Keep moves the item to the destination (or marks it as processed if there is none). Discard moves it to the discard folder (or to the Recycle Bin if there is none).',
      'Formatos con previsualización': 'Formats with preview',
      'Cualquier otro tipo de archivo se puede revisar igualmente: se muestra su ficha y puedes abrirlo con su programa predeterminado.': 'Any other type of file can still be reviewed: its details are shown and you can open it with its default program.',
      'Todo se puede hacer con el teclado. Puedes cambiar cualquier atajo en la pantalla de configuración, sección «Atajos de teclado».': 'Everything can be done with the keyboard. You can change any shortcut on the settings screen, under “Keyboard shortcuts”.',
      'Datos': 'Data',
      'Marcas de procesado y última configuración: {path}': 'Processed marks and last settings: {path}',
      'Licencias': 'Licenses',
      'Basureador se distribuye bajo licencia MIT e incluye bibliotecas de terceros, cada una con la suya.': 'Basureador is distributed under the MIT license and includes third-party libraries, each with its own.',
      'Ver licencias y avisos de terceros': 'View licenses and third-party notices',
      'No se pudieron cargar las licencias': 'The licenses could not be loaded',
    },
  };

  const KEY = 'basureador.lang';
  let saved = null;
  try { saved = localStorage.getItem(KEY); } catch {}
  // Sin elección previa: español si Windows está en español; inglés en cualquier otro caso.
  const lang = LANGS[saved] ? saved : /^es\b/i.test(navigator.language) ? 'es' : 'en';

  const tr = (text, vars) => (DICT[lang]?.[text] ?? text).replace(/\{(\w+)\}/g, (m, k) => (vars && k in vars ? vars[k] : m));

  // Traduce el texto fijo del HTML. Se llama una vez, antes de que la interfaz añada nombres de archivos.
  function translatePage() {
    document.documentElement.lang = lang;
    if (lang === 'es') return;
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let n; (n = walk.nextNode());) {
      if (n.parentElement.closest('script,style')) continue;
      const [, pre, text, post] = n.nodeValue.match(/^(\s*)([\s\S]*?)(\s*)$/);
      if (text) n.nodeValue = pre + tr(text.replace(/\s+/g, ' ')) + post;
    }
    for (const attr of ['title', 'aria-label']) {
      document.querySelectorAll(`[${attr}]`).forEach(el => el.setAttribute(attr, tr(el.getAttribute(attr))));
    }
  }

  window.I18N = {
    LANGS, DICT, lang, locale: LANGS[lang].locale, translatePage,
    set(next) { try { localStorage.setItem(KEY, next); } catch {} },
  };
  window.tr = tr;
})();
