# Leporello

Ein gemeinsames Album für die Familie oder eine Gruppe: Alle legen ihre Fotos und Videos hinein, in Originalqualität.
Die Bilder liegen verschlüsselt nur auf den Geräten der Familie und gehen direkt von Gerät zu Gerät.

Ohne Konto, ohne Cloud, ohne Werbung. Für Android, bald auch für Linux.

**Noch in Entwicklung.** Es gibt noch keine Version zum Herunterladen.

## Aufbau

- `app/` Kotlin und Compose: alles, was man sieht
- `core/` Rust: Schlüssel, Verschlüsselung, Regeln der Familie
- `node/` Rust: verbindet den Kern mit [Holochain](https://holochain.org) 0.7.3
- `zomes/`, `happ/` das Regelwerk im Netz und die gebaute Datei dazu
- `linux/` Rust: die App für GNOME; der Dienst ohne Fenster ist `node/src/bin/leporello.rs`
- `PLAN.md` was entschieden ist, was fehlt und warum
- `phase0/` Messungen vom Anfang

## Selber bauen

Nötig sind Rust, `cargo-ndk`, das Android-SDK mit NDK (`ANDROID_NDK_HOME`) und Java 21.

```
node/vendor.sh                       # holt Holochain und ändert wenige Stellen
node/android.sh arm64-v8a x86_64     # baut den Rust-Teil
node/bind.sh                         # schreibt die Kotlin-Seite dazu
cd app && ./gradlew :app:assembleDebug
```

Für Linux:

```
flatpak install --user flathub org.gnome.Sdk//51
linux/build.sh run                                                       # die App für GNOME
linux/flatpak.sh                                                         # zum Installieren: linux/dist/leporello.flatpak
cargo build --release --features home --bin leporello                    # in node/: der Dienst
```

Der Dienst tritt mit `leporello <Einladung oder Bild ihres Codes>` einer Familie bei und läuft danach mit
`linux/data/leporello.service` immer. So müssen nicht zwei Handys gleichzeitig wach sein.

Tests: `cargo test` in `core/` und `node/`, `./gradlew :app:testDebugUnitTest` in `app/`.

## Lizenz

Copyright (C) 2026–2027 amadeus-shift

Leporello ist freie Software unter der GNU General Public License, Version 3 (`LICENSE`), ohne jede Gewährleistung.

Additional permission under GNU GPL version 3 section 7: If you modify this program, or any covered work, by linking or
combining it with Holochain and the libraries published with it (or a modified version of them), containing parts covered by
the terms of the Cryptographic Autonomy License version 1.0, the licensors of this program grant you additional permission to
convey the resulting work.
