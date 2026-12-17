# Manual de usuario de DBV Unreal AI (Typst)

El manual completo de la aplicación, en español, escrito en [Typst](https://typst.app). Se abre directamente con DBV Typst Editor.

**Para leerlo:** [PDF del manual](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf).

Corresponde a la **v0.10.0**. Las funciones terminadas que llegan con la versión siguiente van marcadas como «Posterior a la v0.10.0».

## Compilar

```powershell
.\docs\manual\build.ps1             # manual de usuario
.\docs\manual\build.ps1 -Formador   # además, la edición para formadores
```

El manual queda en `docs/manual/DBV-Unreal-AI-Manual-ES.pdf`, que sí se sube: es el que enlazan el README y la web. Vuelve a generarlo y súbelo con cada cambio. La edición para formadores queda en `dist/`, que no se sube. También se puede compilar a mano:

```bash
typst compile docs/manual/main.typ manual.pdf
typst compile docs/manual/main.typ manual-formador.pdf --input version=formador
```

La **edición para formadores** es el mismo manual con notas para impartir un taller o una clase y un anexo con un programa de 3 horas.

## Estructura

```text
docs/manual/
├── main.typ      # Documento principal: versión, portada y lista de temas
├── styles.typ    # Aspecto, componentes y sus textos en es, en y zh-CN
├── build.ps1     # Genera los PDF
├── images/       # Capturas y diagramas SVG
└── es/           # Temas 00 a 13 y anexo 90
```

## Mantenerlo al día

- **Al publicar una versión:** cambia `app-version` en `main.typ` y la versión que cita el tema 0, y quita las marcas `#nuevo` de lo que ya esté publicado.
- **Funciones nuevas:** se documentan en su tema, con `#nuevo` hasta que salgan.
- **Capturas:** sin rutas personales, códigos privados de islas ni claves.

## Traducirlo

1. Copia `es/` a `en/` o `zh-CN/` y traduce los textos sin cambiar las llamadas a `styles.typ`.
2. En `main.typ`, incluye la carpeta según `lang-doc` y traduce el título y el subtítulo de la portada; en `styles.typ`, las tarjetas de `portada`.
3. Compila con `--input lang=en` o `--input lang=zh-CN`.
