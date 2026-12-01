<div align="center">

<img src="assets/logo.png" alt="Icono de Basureador" width="128" height="128">

# Basureador

**¿Se queda o se va? Decide en un segundo.**<br>
Revisa una carpeta elemento a elemento: **conservar** o **descartar**.

[English](README.md) · **Español**

[![Descargar para Windows](https://img.shields.io/badge/Descargar-basureador.exe-2a9650?style=for-the-badge&logo=windows)](https://github.com/RobertoTM03/basureador/releases/latest/download/basureador.exe)

Windows 10 y 11 · Un solo archivo de unos 3,2 MB · Sin instalación · [Licencia MIT](LICENSE)

<img src="docs/img/revision.png" alt="Pantalla de revisión: lista de elementos, vista previa y botones Descartar y Conservar" width="900">

</div>

## Cómo funciona

1. **Elige la carpeta** que quieres revisar.
2. **Mira cada elemento** en la vista previa.
3. **Decide** con una tecla: `→` conservar, `←` descartar, `Tab` saltar.

¿Te has equivocado? `Ctrl+Z` lo deshace. Lo que descartas va a la **papelera de reciclaje** o a la carpeta que tú elijas.

## Funciones principales

### Vista previa sin salir de la app

Imágenes, vídeo, audio, PDF, texto y código, modelos 3D, documentos de Word (`.docx`) y hojas de cálculo (`.xlsx`, `.xls`, `.xlsm`, `.ods`).

<table>
  <tr>
    <td width="50%"><img src="docs/img/modelo3d.png" alt="Vista previa de un modelo 3D"></td>
    <td width="50%"><img src="docs/img/hoja.png" alt="Vista previa de una hoja de cálculo"></td>
  </tr>
  <tr>
    <td align="center">Modelos 3D que puedes girar y ampliar</td>
    <td align="center">Hojas de cálculo con sus pestañas</td>
  </tr>
</table>

### Duplicados, fuera de golpe

Compara el contenido **byte a byte**, no solo el nombre. Busca en la carpeta que estás viendo y, si marcas **Incluir subcarpetas**, también en las de dentro. Tú eliges qué copia se queda y el resto se descarta de una vez.

<div align="center">
<img src="docs/img/duplicados.png" alt="Diálogo de archivos duplicados, con la copia que se conserva y la que se descarta en cada grupo" width="900">
</div>

### Y además

- **Carpetas vacías:** las encuentra todas y desmarcas las que quieras conservar.
- **Retoma donde lo dejaste:** lo conservado queda marcado como procesado, o se mueve a una carpeta de destino.
- **Siempre al día:** si algo cambia en la carpeta (por ejemplo, termina una descarga), la lista se actualiza sola.
- **A tu manera:** atajos configurables, orden, filtros y paneles redimensionables.
- **En español e inglés:** sigue el idioma de Windows y puedes cambiarlo arriba a la derecha en la pantalla de inicio.
- **En tu equipo:** no sube tus archivos a ningún sitio.

## Descarga

1. Descarga [`basureador.exe`](https://github.com/RobertoTM03/basureador/releases/latest/download/basureador.exe) (o mira [todas las versiones](https://github.com/RobertoTM03/basureador/releases)).
2. Ábrelo. No hay que instalar nada.

> [!NOTE]
> El ejecutable no está firmado, así que Windows SmartScreen puede avisarte la primera vez: pulsa **Más información → Ejecutar de todas formas**. Si no te fías, puedes [compilarlo tú mismo](#compilarlo-tú-mismo).

Necesita WebView2, que ya viene con Windows 11.

## Compilarlo tú mismo

Así el `.exe` sale del código que puedes revisar en este repositorio.

1. Instala [Rust](https://rustup.rs) (1.85 o posterior) y las [Build Tools de Visual Studio](https://visualstudio.microsoft.com/es/visual-cpp-build-tools/) con la carga **Desarrollo para el escritorio con C++**, que incluye el Windows SDK.
2. Descarga el código y compila:

   ```sh
   git clone https://github.com/RobertoTM03/basureador
   cd basureador
   cargo build --release --locked
   ```

3. El programa queda en `target\release\basureador.exe`.

No hace falta Node: los visores de JavaScript ya van empaquetados en `assets\`.

## Formatos soportados

| Tipo | Extensiones | Notas |
|---|---|---|
| Imagen | `jpg` `jpeg` `jfif` `png` `gif` `webp` `bmp` `svg` `avif` `ico` | |
| Vídeo | `mp4` `m4v` `webm` `mkv` `mov` `ogv` `avi` `wmv` `flv` `mpg` `mpeg` `3gp` | Depende de los códecs de Windows. Si no se puede reproducir, se abre con tu reproductor. |
| Audio | `mp3` `wav` `ogg` `flac` `m4a` `aac` `opus` `wma` | Depende de los códecs de Windows. |
| PDF | `pdf` | |
| Modelo 3D | `glb` `gltf` `obj` `stl` `ply` `fbx` | |
| Documento | `docx` | Vista aproximada. |
| Hoja de cálculo | `xlsx` `xlsm` `xls` `ods` | Solo valores, hasta 1000 filas y 60 columnas. |
| Texto y datos | `txt` `md` `log` `csv` `tsv` `json` `xml` `yaml` `yml` `toml` `ini` `cfg` `srt` `lrc` | Se muestran los primeros 256 KB. |
| Código | `rs` `py` `js` `jsx` `tsx` `html` `htm` `css` `c` `h` `cpp` `hpp` `java` `cs` `go` `sh` `bat` `ps1` `sql` | Se muestran como texto, sin ejecutarse. |

El resto de archivos se pueden revisar igual y abrir con su programa predeterminado.

## Atajos de teclado

Se pueden cambiar en la pantalla de configuración.

| Tecla | Acción |
|---|---|
| `←` / `Supr` | Descartar |
| `→` / `Intro` | Conservar |
| `Tab` | Saltar |
| `Ctrl+Z` | Deshacer |
| `↑` / `↓` | Moverse por la lista |
| `E` / `Retroceso` | Entrar en la carpeta / subir |
| `O` | Abrir con el programa predeterminado |
| `R` | Mostrar en el Explorador |
| `Ctrl+C` | Copiar (imagen, archivo o texto seleccionado) |
| `Ctrl+Alt+C` / `Ctrl+Alt+P` | Copiar el archivo / la ruta |
| `Espacio` | Reproducir o pausar |
| `F1` | Información |

El clic derecho sobre la vista previa permite copiar, abrir y mostrar en el Explorador (en los modelos 3D mueve la cámara). Sobre la lista de la izquierda abre las herramientas de carpetas vacías y duplicados.

## Conviene saber

- Sin carpeta de destino, lo conservado se queda donde está y la marca se guarda en `%APPDATA%\basureador`.
- Una carpeta vacía solo se puede descartar.
- Los vídeos con códecs que Windows no reproduce (HEVC sin extensión, AVI...) se abren con tu reproductor.
- Word se dibuja de forma aproximada. Las hojas muestran valores, sin fórmulas ni formato, hasta 1000 filas y 60 columnas.
- `.pptx`, `.ppt` y `.doc` no tienen vista previa.
- Windows puede borrar definitivamente, sin pasar por la papelera, los archivos muy grandes.
- Mientras revisas una carpeta, Windows no deja renombrar ni mover las carpetas que la contienen. Se libera al pulsar **Configuración** o al cerrar la app.

## Para desarrolladores

Está escrito en Rust (`tao` + `wry`) con la interfaz en HTML y JavaScript.

Para compilar, mira [Compilarlo tú mismo](#compilarlo-tú-mismo). Los tests se ejecutan con `cargo test`.

- **Icono:** `build.rs` lo incrusta con `rc.exe` (Windows SDK); sin él compila igual, pero sin icono. Para cambiarlo, sustituye `tools\icon\logo-original.png` y ejecuta `python tools\icon\make_icon.py` (requiere Pillow).
- **Visores:** `assets\viewer3d.js` y `assets\docview.js` ya van empaquetados. Para regenerarlos, `npm ci` y `npm run build` en `tools\viewer3d` o `tools\docview`.
- **Traducciones:** los textos de la interfaz están en `assets\i18n.js`, con el original en español como clave. Para añadir un idioma, añade una entrada a `LANGS` y un bloque a `DICT`. Los mensajes que genera Rust (`tr` en `src\main.rs`) solo tienen español e inglés; con cualquier otro idioma salen en inglés.
- **Avisos de terceros:** tras cambiar dependencias, `python tools\licenses\generate.py`.
- **Publicar una versión:** actualiza `version` en `Cargo.toml` y sube una etiqueta `v*` (p. ej. `v0.1.0`). GitHub Actions compila y publica el `.exe`.

## Licencia

[MIT](LICENSE). Los componentes de terceros conservan sus licencias: [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). La app también los muestra en su ventana **Información**.

## Uso de inteligencia artificial

En el desarrollo de este proyecto se ha usado inteligencia artificial generativa: Claude (Anthropic), a través de Claude Code, como asistente de programación y redacción. Ha participado en el código, las pruebas, las traducciones y la documentación.
