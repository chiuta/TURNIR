# TURNIR

[Română](README.md) · [English](README.en.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Torneos de e-sports donde nada se cree de palabra.**

TURNIR organiza torneos para los juegos que ya juegas: inscripciones, cuadros, marcadores confirmados por ambas partes, clasificaciones, puntuaciones y gráficos para la retransmisión. Con DUEL, su propio juego uno contra uno, cada marcador se recalcula a partir de la repetición, en cualquier teléfono. Implementación clean-room en Rust, sin cuentas ni servidores de juego. Licencia: Apache-2.0.

![DUEL](site/img/duel.png)

## Lo que puedes comprobar tú mismo

- El marcador de una partida: la repetición se vuelve a simular
- El registro de arbitraje: encadenado por huellas y firmado con Ed25519
- El cuadro: reconstruido a partir de las operaciones registradas
- El sorteo: hecho con las palabras secretas de todos los participantes
- Un jugador ausente: jugado por un fantasma comprobado fotograma a fotograma
- Los pronósticos de los espectadores: comprometidos antes de la partida, valorados con la puntuación de Brier

## Inicio rápido

```sh
cargo build --release
turnir new cup.json --name "Club Cup" --game duel --format groups --groups 2 --bo 3
turnir add cup.json "Ana"
turnir serve cup.json --bind 0.0.0.0 --token <referee-code>
turnir verify cup.json
turnir check-update   # only when you want: asks GitHub for a newer version
```

## Límites

Aún no se ha usado en un torneo con personas y teléfonos reales. El servidor no tiene HTTPS y está pensado para una red local. La documentación completa, las mediciones y los límites conocidos están en rumano en el README principal.

- [Página de presentación](https://turnir.chiuta.ro/)
- [Guía del organizador](docs/es/GHID.md)
- [README completo (rumano)](README.md)

<!-- traducere: es=automat -->
