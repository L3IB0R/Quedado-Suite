# Quedado Suite

Apps pequeñas para Android con el mismo enfoque que [Quedado](https://github.com/L3IB0R/Quedado):
**pocos datos, poca RAM, cero rastreo**. Cada app es un APK propio que comparte el
núcleo de la suite (`nucleo`) y, cuando lee páginas, el lector (`lector`).

<p align="center"><em>Leer con los datos justos… y usar el teléfono con ellos.</em></p>

## Apps

| App | Paquete | Estado |
| --- | --- | --- |
| **Quedado Launcher** | `com.akaomi.quedado.launcher` | 0.1.2 — pantalla de inicio en texto puro |
| Teclado | — | idea, prueba de concepto pendiente |
| Mensajes / Teléfono | — | idea |

### Quedado Launcher

- Lista de apps en **texto puro**: sin iconos, sin widgets, sin pantalla de recientes.
- **Buscador** inmediato (opcional), **fijadas** arriba (en un solo scroll con la
  lista, así nunca se comen el espacio de «Todas») y apertura con un toque.
- Pulsación larga: abrir, fijar e información de la app. El botón **Desinstalar**
  está oculto por defecto; se permite desde Menú y, entonces, pide confirmación
  dentro de la app antes del diálogo del sistema.
- Los errores se muestran en una **barra inferior fija**, visible aunque la lista
  ocupe toda la pantalla.
- Al volver de otra app **refresca la lista** sola (instalar o desinstalar se nota
  sin reiniciar).
- Seis temas con contraste AA, letra de 13 a 32 pt, monoespaciada.
- Icono adaptativo propio (tres renglones de texto sobre fondo oscuro).
- Solo pide lo justo: `<queries>` del manifiesto, sin permisos peligrosos.
- Se puede usar como pantalla de inicio (HOME) además de como app normal.

**RAM honesta:** ~130 MB PSS recién abierto en el TECNO (el launcher del sistema,
~279 MB). De eso, ~82 MB son superficies gráficas del driver EGL (tres búferes de
1080×2460), no código de la app: recortar glifos o fuentes ahorra pocos MB. Lo que
sí baja de verdad es no pintar filas invisibles (`show_rows`) y refrescar solo al
volver al foco.

## Pruebas

`cargo test --workspace` ejecuta 29 pruebas (19 del launcher, 3 del núcleo y 7 del
lector). La interfaz del launcher se prueba sin teléfono pintando fotogramas en un
`egui::Context` real: textos visibles, confirmación de desinstalar y aviso dentro
de pantalla.

## Estructura

```
nucleo/          ajustes, temas, rutas, hora y puente JNI compartidos
lector/          HTML → bloques de texto (sin CSS ni JavaScript)
apps/launcher/   Quedado Launcher (APK propio)
```

## Compilar

Escritorio (para probar la interfaz):

```sh
cargo run -p quedado-launcher
```

Android (con el NDK y `cargo-apk` instalados):

```sh
export JAVA_HOME=~/Android/jdk-21.0.13.1+2
export ANDROID_HOME=~/Android/sdk
export ANDROID_NDK_HOME=$HOME/Android/sdk/ndk/27.0.12077973
export PATH="$JAVA_HOME/bin:$PATH"
BIN=$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
export CC_aarch64_linux_android=$BIN/aarch64-linux-android34-clang
export AR_aarch64_linux_android=$BIN/llvm-ar
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$BIN/aarch64-linux-android34-clang
cargo apk build -p quedado-launcher --lib --release --target aarch64-linux-android
```

La firma del APK se configura solo en la copia local de quien compila; el
keystore y su contraseña no se versionan.

## Licencia

MIT.
