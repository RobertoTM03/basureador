# Basureador

Revisa una carpeta (Descargas, Vídeos...) elemento a elemento y decide si **conservar** (verde) o **descartar** (rojo).

## Probarlo (sin compilar)

1. Ejecuta `dist\basureador.exe` (un único archivo, unos 2 MB).
2. Requiere Windows 10/11 con WebView2 (ya incluido en Windows 11).

## Uso

1. **Carpeta a explorar** (obligatoria).
2. **Carpeta de destino** (opcional): lo conservado se mueve ahí. Si no eliges, se queda donde está y se marca como procesado (se guarda en `%APPDATA%\basureador`).
3. **Carpeta de eliminación** (opcional): lo descartado se mueve ahí. Si no eliges, va a la papelera de reciclaje.
4. Pulsa **Empezar**. Centro: previsualización. Izquierda: lista con orden y filtros. Abajo: nombre, información y botones. Clic derecho sobre la previsualización: copiar (imagen, archivo, carpeta o ruta), mostrar en el Explorador y abrir (no en los modelos 3D, donde el clic derecho mueve la cámara). Clic derecho sobre la lista de la izquierda (filtros y elementos): herramientas sobre la carpeta que se está procesando y lo que cuelga de ella. **Descartar carpetas vacías** muestra la lista para que desmarques las que quieras conservar. **Buscar y descartar duplicados** compara el contenido byte a byte y muestra cada grupo con «X es duplicado de Y»; eliges cuál conservar y se descartan los demás. Ambas envían a la carpeta de eliminación o a la papelera, y `Ctrl+Z` las deshace de una vez. Los bordes de los paneles se arrastran para cambiar su tamaño (la esquina donde se cruzan cambia los dos a la vez).

Se previsualizan imágenes, vídeo, audio, PDF, texto y código, modelos 3D, y documentos de Office (`.docx`, `.xlsx`, `.xls`, `.xlsm`, `.ods`). El detalle completo está en el botón **Información**. Lo que no se pueda previsualizar se revisa igual y se abre con su programa predeterminado.

Las carpetas se pueden abrir; una carpeta vacía solo se puede descartar.

Si cambias algo desde fuera mientras revisas (borrar, mover o copiar archivos en el Explorador, una descarga que termina...), la lista se actualiza sola y aparece un aviso con lo que ha cambiado. La previsualización solo se rehace si el elemento que estás viendo desaparece o cambia.

Atajos por defecto (se pueden cambiar en la pantalla de configuración): `←`/`Supr` descartar · `→`/`Intro` conservar · `Tab` saltar · `Ctrl+Z` deshacer · `↑`/`↓` moverse · `E` entrar en la carpeta · `Retroceso` carpeta superior · `O` abrir con el programa predeterminado · `R` mostrar en el Explorador · `Ctrl+C` copiar (una imagen se copia como imagen; el resto, como archivo; si hay texto seleccionado, ese texto) · `Ctrl+Alt+C` copiar el archivo · `Ctrl+Alt+P` copiar la ruta · `Espacio` pausa/play · `F1` información.

Notas:
- Los vídeos con códecs que Windows no reproduce (p. ej. HEVC sin extensión, AVI) muestran el botón para abrirlos con tu reproductor.
- Los documentos de Word se dibujan de forma aproximada (fuentes y maquetación pueden no coincidir con Word). Las hojas de cálculo muestran los valores, no las fórmulas ni el formato, hasta 1000 filas y 60 columnas. Las presentaciones (`.pptx`, `.ppt`) y los formatos antiguos de Word (`.doc`) no se previsualizan: se abren con su programa predeterminado.
- Windows puede borrar definitivamente en lugar de usar la papelera si el archivo es muy grande.
- Mientras revisas una carpeta, Windows no deja renombrar ni mover las carpetas que la contienen (la aplicación las está vigilando). Se libera al pulsar **Configuración** o al cerrar la aplicación. Renombrar, borrar o mover lo que hay dentro no tiene ningún problema.

## Compilar (opcional)

`cargo build --release` → `target\release\basureador.exe`

El icono (`assets\icon.ico`) se incrusta en el exe con `build.rs`, que necesita el compilador de recursos de Windows (`rc.exe`, incluido en el Windows SDK); sin él compila igual, pero sin icono. Para cambiar el logo, sustituye `tools\icon\logo-original.png` y ejecuta `python tools\icon\make_icon.py` (requiere Pillow): regenera el `.ico` con esquinas redondeadas y el `logo.png` que se muestra dentro de la aplicación.

Los visores de 3D y de documentos son archivos JavaScript ya empaquetados en `assets\` (`viewer3d.js`, `docview.js`). Solo hace falta regenerarlos si se cambian: sus fuentes están en `tools\viewer3d` y `tools\docview` (`npm install` y `npm run build` en cada carpeta).
