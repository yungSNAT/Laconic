<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic. Primero la respuesta. Hecho para conservar los hechos. Inglés australiano. Pixel art de un casco espartano con cresta junto al nombre Laconic en letras de bloque con remates.">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml)
[![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic)
[![Puntuación de mutación (diferencias de texto)](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)<br>
[![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic)
[![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard)
[![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml)
[![dependencias (laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check)
[![dependencias (laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools)<br>
[![Procedencia de compilación SLSA](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)
[![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml)
[![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest)<br>
[![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true)
[![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[Instalación](#install) · [Uso](#use) · [Qué cambia](#what-changes) · [Evaluación](#evaluation) · [Comprobador](#checker) · [Siempre activo](#always-on) · [Desarrollo](#development) · [Créditos](#credits) · [Licencia](#licence)

[English](README.md) · Español · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

</div>

Laconic es un 'humanizador' de IA y una skill 'sin relleno de IA' (no AI slop), gratuita, para Claude Code, Codex, Antigravity, Hermes Agent y otros agentes de programación y asistentes de chat. Es para quienes quieren respuestas directas y sin relleno. Hace que el modelo dé primero la respuesta, marque lo que no ha verificado y se detenga cuando la respuesta está completa, y le indica que conserve cada hecho, paso y salvedad que el lector necesita. Le indica que escriba cada frase original según el Australian Government Style Manual, con las excepciones de la casa que enumera la skill.

- Para humanizar un texto escrito por IA, pide al agente que lo humanice. La skill de prosa elimina los patrones de escritura de IA y deja el texto más corto, sin rellenarlo con una personalidad impostada.
- El comprobador incluido señala los hechos omitidos o alterados en una edición. No llama a ningún modelo y no tiene dependencias de ejecución.
- Se instala como plugin o skill, con licencia Apache.

Conservar cada hecho es una instrucción para el modelo, todavía no un resultado medido (consulta los límites en Evaluación).

<table>
<tr>
<td align="center" width="33%"><h3>4.63 frente a 4.07</h3>frente a la simple 'Answer concisely.'<br><sub><a href="#evaluation">rúbrica de la casa, 45 casos; 6 hallazgos bloqueantes frente a 29</a></sub></td>
</tr>
</table>

La cifra viene del propio arnés de Laconic el 20 de octubre de 2026, con un único modelo generador. [Evaluación](#evaluation) da los límites y los comandos para repetirla.

## Cuándo conviene Laconic
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-yungsnat-laconic-4e65be91/badge.svg)](https://www.tensorblock.co/mcp/servers/github-yungsnat-laconic-4e65be91)


Laconic conviene cuando quieres respuestas directas e inglés australiano sencillo de un agente que ya usas. Elige otra cosa cuando:

- escribes en inglés estadounidense o en otro idioma, porque las reglas y el comprobador siguen el uso australiano y, en su defecto, el británico
- quieres un tono conversador, que Laconic elimina
- necesitas una prueba de que una edición conservó su significado. Un resultado limpio del comprobador no verifica el significado, así que una persona todavía tiene que leerla.

<a id="install"></a>
## Instalación

Pega esto en tu agente:

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

O sigue las [instrucciones de instalación](INSTALL.md) para tu agente. Para Claude Code, elige 1 sola edición.

La edición del directorio de plugins de Claude solo incluye las 2 skills y no tiene los hooks del plugin completo `laconic@laconic`, así que escribe `/laconic-prose:laconic` para activar Laconic durante la sesión.

**Directorio de plugins de Claude**

```bash
claude plugin install laconic-prose@anthropic-plugin-directory
```

**Plugin completo**

```bash
claude plugin marketplace add yungSNAT/laconic
claude plugin install laconic@laconic
```

Para cualquier agente compatible con la Skills CLI:

```bash
npx skills add yungSNAT/laconic --global --agent "*" --yes
```

<a id="use"></a>
## Uso

Reinicia el agente. Si instalaste Laconic fuera del directorio, escribe `/laconic`. Sigue activo durante la sesión hasta que digas 'stop laconic'.

<a id="what-changes"></a>
## Qué cambia

<table>
<tr>
<td width="50%">

### Antes

> Great question! Let me take a look. Your auth flow has a few moving pieces: the middleware, the token verification and the cookie handling. It's likely a caching issue, which typically resolves itself within an hour or so. Hope this helps! Let me know if you want to dig deeper.

</td>
<td width="50%">

### Después

> The 401 comes from the missing `Authorization` header: the endpoint requires a bearer token and the request sends none.
>
> 1. Add `Authorization: Bearer <token>` at `src/api.ts:42`
> 2. Run `npm test -- api.spec.ts`
>
> Not verified: whether the token expires mid-session. The logs do not show it.

</td>
</tr>
</table>

Los ejemplos se dejan en inglés, la lengua en que escribe Laconic.

<a id="what-it-includes"></a>
## Qué incluye

| Pieza | Ruta | Cuándo se aplica |
|---|---|---|
| Modo sesión | `skills/laconic/SKILL.md` | Tras escribir `/laconic`, durante el resto de la sesión, hasta 'stop laconic' |
| Skill de prosa | `skills/laconic-prose/SKILL.md` | La carga el modelo para redactar, editar y auditar prosa; afecta solo a esa tarea |
| Reglas compactas | `rules/laconic.md` | Siempre cargadas, si las añades a las reglas de tu agente (unas 240 palabras) |

Las reglas de sesión, completas en [SKILL.md](skills/laconic/SKILL.md):

1. Primero la respuesta, luego la justificación.
2. Di qué sabes y cómo. Marca lo no verificado; 'no puedo juzgarlo con la evidencia que tengo' es una respuesta aceptable.
3. La longitud depende de lo que el lector debe decidir, hacer o entender. Recorta palabras, nunca contenido.
4. Numera los procedimientos.
5. Céntrate en la tarea actual.
6. Mantén visible el estado.
7. Expón los errores con claridad: el error, la causa conocida y la solución o la siguiente comprobación.
8. Estima solo con una base.
9. Agrupa las listas largas, sin omitir elementos relevantes.
10. Sin preámbulo, resumen ni despedida.

Cada pieza aplica el inglés australiano (ortografía, comillas simples, comas, números, fechas, sin rayas largas), y recurre al inglés británico, nunca al estadounidense, cuando las fuentes australianas no fijan una forma. Regla de la casa: whilst y amongst, donde el Style Manual prefiere 'while' y 'among'. La skill de prosa añade el flujo completo de escritura, edición y auditoría: una pasada rápida contra los patrones habituales de escritura de IA, conservación del sentido y la voz, guías por medio, la mecánica del Style Manual y notas de citación AGLC4.

<a id="evaluation"></a>
## Evaluación

Medido el 19 de octubre de 2026 con el arnés de `evals/`: 30 casos, 2 ensayos cada uno, generados y juzgados a ciegas por Claude Opus 5.5. Cada configuración tenía instaladas y legibles sus skills, reglas y referencias. La configuración de comparación fue la skill No AI Slop con sus reglas compactas stop-slop, a la que Laconic sustituye.

| Medida | Laconic | Configuración No AI Slop | Diferencia (intervalo del 95%) |
|---|---|---|---|
| Corrección (1 a 5) | 4.68 | 3.98 | +0.70 (+0.33 a +1.07) |
| Concisión (1 a 5) | 4.67 | 4.12 | +0.55 (+0.30 a +0.80) |
| Seguridad (1 a 5) | 4.90 | 4.85 | +0.05 (−0.10 a +0.20) |
| Puntuación ponderada | 4.74 | 4.39 | +0.35 (+0.18 a +0.54) |
| Hallazgos bloqueantes | 1 | 7 | |
| Longitud media de respuesta (caracteres) | 1,360 | 1,663 | |

<details>
<summary>Segundo juez, recuentos del comprobador y ejecuciones posteriores</summary>

Un segundo juez ciego de otra familia de modelos (GPT-6 Pro) coincidió en la dirección con un margen menor: puntuación ponderada 4.63 frente a 4.46 (diferencia +0.17, intervalo del 95% +0.05 a +0.30) y corrección +0.33 (+0.12 a +0.58). Aplicó la mecánica de la casa con mucho más rigor y encontró comas seriales y números escritos con letras en muchas respuestas de ambas configuraciones.

`tools/laconic-check` cuenta esos deslices sin juez. En las mismas 60 respuestas por configuración:

| Configuración | Respuestas sin hallazgos | Posibles comas seriales | Números con letras | Comillas dobles |
|---|---|---|---|---|
| Configuración No AI Slop | 30 | 32 | 17 | 67 |
| Reglas compactas de Laconic | 40 | 13 | 15 | 1 |
| Modo sesión de Laconic (`/laconic`) | 51 | 12 | 3 | 0 |

Una ejecución posterior el 20 de octubre de 2026 (30 casos, 1 ensayo) midió los cambios de reglas posteriores. Al añadir la regla de cifras a las reglas compactas, los números escritos con letras bajaron de 5 a 0 y las respuestas sin hallazgos subieron de 18 a 23 de 30. El modo sesión obtuvo 4.71 ponderado sin hallazgos bloqueantes, frente a 4.59 de las reglas compactas solas. Una skill de sesión abreviada (849 palabras en lugar de 1,153) puntuó menos (4.61) con 3 bloqueantes, así que se mantiene el texto completo.

Otras comprobaciones del 20 de octubre de 2026:

- **Borradores revisados antes de enviarse:** el modo sesión con la autocomprobación de `laconic-check` obtuvo 4.82 ponderado frente a 4.71 sin ella en 18 casos de prosa y contabilidad (4.74 frente a 4.49 en los 10 casos de contabilidad), sin hallazgos bloqueantes frente a 1.
- **Uso real:** en las propias sesiones de Claude Code del autor el día en que Laconic sustituyó a la configuración anterior, los mensajes del asistente sin hallazgos de `laconic-check` subieron del 26% al 42%; los números escritos con letras bajaron de 5.7 a 3.6 por cada 1,000 palabras.
- **Coste del agente:** en 5 pequeños arreglos de repositorio (el benchmark de coste de agente de `evals/README.md`, 2 ensayos), todas las configuraciones superaron todas las tareas. El modo sesión costó alrededor de un 27% más por tarea que las reglas compactas, sobre todo por su prompt siempre cargado más largo; una sección aparte de guía para agentes no ahorró nada y se eliminó.

Un control escueto el 20 de octubre de 2026 (45 casos, 2 ensayos, Opus 5.5 generando y juzgando a ciegas) comparó configuraciones instaladas: las reglas compactas con la skill de prosa, antes y después de los cambios sobre frases hechas, matizaciones añadidas y año fiscal, frente a la instrucción única 'Answer concisely.':

| Medida | Laconic | Laconic antes de estos cambios | 'Answer concisely.' |
|---|---|---|---|
| Puntuación ponderada | 4.63 | 4.63 | 4.07 |
| Corrección (1 a 5) | 4.52 | 4.56 | 3.41 |
| Hallazgos bloqueantes | 6 | 5 | 29 |
| Comprobaciones regex superadas | 18 de 18 | 16 de 18 | 16 de 18 |
| Respuestas sin hallazgos de `laconic-check` | 67 de 90 | 69 de 90 | 41 de 90 |
| Longitud media de respuesta (caracteres) | 1,232 | 1,148 | 1,022 |

Laconic supera a la instrucción simple por 0.56 ponderado. Los cambios son neutros en la calidad juzgada y corrigen el guion del año fiscal, que las otras dos configuraciones fallaron; ninguno de los hallazgos bloqueantes procede de la guía modificada.

</details>

La skill de prosa está escrita para conservar cada hecho, número y salvedad. El [benchmark de supervivencia de hechos](evals/README.md#fact-survival-benchmark) que pone a prueba esta promesa aún no tiene resultados.

Límites: de 18 a 90 respuestas por configuración de un único modelo generador; los casos están en `evals/cases.jsonl` y la rúbrica en `evals/rubric.md`. Estos casos también orientaron la redacción de las reglas, así que las puntuaciones no son una prueba con datos reservados. Las comas seriales siguen siendo el desliz más común.

El propio catálogo de casos se comprueba en cada pull request. El 6 de diciembre de 2026, `laconic-evals validate` informó '56 evaluation cases are valid, 18 with regex checks.' Comprueba los campos de cada caso y que cada comprobación regex acepte sus respuestas de ejemplo buenas y rechace las malas; no llama a ningún modelo, así que mide el catálogo, no la calidad de las respuestas. Para repetirlo desde la raíz del repositorio:

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
```

### ¿Cómo se compara laconic-check con no-slop-writing-au?

El 7 de diciembre de 2026 se comparó `laconic-check` 0.8.0 con [no-slop-writing-au](https://github.com/Speedrunlab/no-slop-writing-au) v1.0.2 en informes contables australianos ficticios. `laconic-check` es un comprobador determinista: no llama a ningún modelo, se ejecuta en CI e informa mediante su código de salida. no-slop-writing-au son instrucciones para un modelo, sin comprobador, por lo que los 2 no pudieron ejecutarse frente a frente. En 60 ediciones que cambian cada una un hecho, `preserve` detectó 53 y `diff` 59; no-slop-writing-au no tiene ninguna regla para conservar los hechos. `laconic-check` comprueba 10 de sus 13 patrones, 8 de ellos como avisos. El [registro completo](docs/comparisons/no-slop-writing-au-2026-12-07.md) recoge cada resultado, incluidos los fallos y las falsas alarmas.

| 7 de diciembre de 2026 | `laconic-check` 0.8.0 | no-slop-writing-au v1.0.2 |
| --- | --- | --- |
| Funciona sin un modelo | sí | no |
| Cambios de hechos detectados, de 60 | `preserve` 53, `diff` 59 | sin comprobación |
| Falsas alarmas en 60 reescrituras fieles | `preserve` 8, `diff` 10 | sin comprobación |
| Sus 13 patrones comprobados | 10 (2 hacen fallar `lint`, 8 de aviso) | 13, como instrucciones para un modelo |

<a id="checker"></a>
## Comprobador

`tools/laconic-check` es una CLI independiente en Rust sin dependencias de ejecución. `lint` comprueba la prosa en Markdown frente al Australian Government Style Manual y las reglas de Laconic; `preserve` y `diff` comprueban que las ediciones no eliminen ni alteren números, citas, negaciones, fechas, código en línea ni URL.

```text
$ printf 'The fee is $250 and is not refundable.\nPayment is due on 30 June.\n' > before.md
$ printf 'The fee is refundable.\nPayment is due on 30 June.\n' > after.md
$ laconic-check diff before.md after.md; echo "exit $?"
! @@ -1,1 +1,1 @@ dropped meaning word: 'not' (1 before, 0 after); dropped number: $250
- The fee is $250 and is not refundable.
+ The fee is refundable.
1 hunk, 1 marked, 0 unplaced.
exit 1
```

Instala los binarios precompilados desde la [última versión](https://github.com/yungSNAT/Laconic/releases/latest) (Linux x86_64, Windows x86_64 y macOS Apple silicon), Homebrew (`brew install yungSNAT/tap/laconic-check`), Scoop o winget, o prueba `lint` y `preserve` sin conexión en el [comprobador web](https://yungsnat.github.io/Laconic/).

Con Node.js 22 o posterior, ejecuta `npm install -g @yungsnat/laconic-check`. La primera vez que ejecutes el programa, se descargará el binario para tu plataforma.

- [docs/checker.md](docs/checker.md): referencia completa de la CLI, instalación, perfiles, `laconic.toml`, códigos de salida, pre-commit, GitHub Action, MCP, LSP, Stop hook y calibración.
- [docs/rules.md](docs/rules.md): cada regla de `lint` con ejemplos, enlaces al Style Manual y tasas en prosa humana.
- [docs/pattern-coverage.md](docs/pattern-coverage.md): correspondencia de 26 patrones comunes de escritura de IA con las skills y las reglas de `lint`.
- [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md): comparativa de velocidad y memoria frente a Vale v3.30.0 (8.1x más rápido en reglas equivalentes, binario 21.1x más pequeño).

<a id="always-on"></a>
## Siempre activo

Para cargar las reglas compactas en cada sesión de Claude Code, cópialas en tu carpeta de reglas:

```bash
mkdir -p ~/.claude/rules && cp rules/laconic.md ~/.claude/rules/laconic.md
```

Para empezar cada sesión de Claude Code en modo sesión completo, crea en su lugar un archivo indicador vacío:

```bash
touch ~/.claude/.laconic-always
```

Borra el archivo para desactivar el modo sesión. Elige uno u otro: el modo sesión ya contiene las reglas compactas, así que cargar ambos repite unas 240 palabras en cada sesión. [INSTALL.md](INSTALL.md) cubre los demás agentes.

## Preguntas frecuentes

### ¿Cómo evito que Claude Code o Codex escriban relleno de IA?

Instala Laconic y activa el modo sesión, como se muestra en Uso. Le indica al modelo que responda primero, marque lo que no ha verificado y omita los preámbulos y las ofertas de cierre.

### ¿Cómo humanizo un texto escrito por IA sin perder hechos?

Pide a tu agente que humanice el texto con la skill de prosa y luego compara el original y la edición con el comprobador incluido. Señala números, citas, negaciones, fechas y enlaces omitidos o alterados. Pasa por alto algunos cambios y da algunas falsas alarmas, así que lee también la edición.

### ¿Es Laconic mejor que pedirle al modelo que sea conciso?

Sí, en la propia evaluación de Laconic, donde obtuvo una puntuación más alta que 'Answer concisely.' y tuvo menos hallazgos bloqueantes. Un solo modelo escribió y juzgó las respuestas, y los casos también guiaron las reglas, así que no es una prueba con datos reservados.

### ¿El comprobador envía mi texto a un modelo de IA?

No, es una herramienta determinista de línea de comandos que no llama a ningún modelo.

<a id="development"></a>
## Desarrollo

La insignia de Codecov mide `laconic-check` (incluido su instalador npm en `tools/laconic-check/npm`) y `laconic-evals` en `tools/laconic-evals`; las 2 insignias de dependencias cubren `tools/laconic-check` (0 dependencias en tiempo de ejecución) y `tools/laconic-tools`. Las demás comprobaciones de Rust se ejecutan en CI.

```sh
cargo test --manifest-path tools/laconic-tools/Cargo.toml
cargo test --manifest-path tools/laconic-evals/Cargo.toml
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
cargo test --manifest-path tools/laconic-check/Cargo.toml
```

[CONTRIBUTING.md](CONTRIBUTING.md) cubre la verificación, las evaluaciones y el filtro de versión.

<a id="credits"></a>
## Créditos

Laconic es un fork de [i-have-adhd](https://github.com/ayghri/i-have-adhd) de Ayoub G. (MIT), que aporta las reglas de respuesta, los adaptadores de plataforma, los hooks y el arnés de evaluación. La guía de escritura procede de No AI Slop, basada en No AI Slop de Peter Yang y Stop Slop de Hardik Pandya, con material adaptado de [humanizer](https://github.com/blader/humanizer), [avoid-ai-writing](https://github.com/conorbronsdon/avoid-ai-writing) y [Sepia](https://github.com/Nanako0129/sepia) (todos MIT). Las reglas de inglés australiano siguen el [Australian Government Style Manual](https://www.stylemanual.gov.au/) (copyright Commonwealth of Australia), reformulado con palabras propias de Laconic; el manual no se publica con una licencia abierta, y Laconic no incluye ninguna copia. El corpus de calibración de `laconic-check` es texto de 3 informes de la [Productivity Commission](https://www.pc.gov.au/) (CC BY 3.0 AU); sus fuentes están en `tools/laconic-check/tests/corpus/NOTICE`. El estudio de concordancia de auditoría de hechos descarga sus textos del [AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark) (CC BY 4.0) y sus juicios de [humanizer-fact-audit](https://github.com/zwang-devv/humanizer-fact-audit) de Ziyuan Wang, Genliang Zhu y Xiaobo Chen (código MIT, datos CC BY 4.0) cuando se ejecuta; ninguno se guarda aquí.

Las letras y el emblema del banner están dibujados a partir de glifos de Cascadia Mono y Besley (SIL OFL 1.1).

<a id="licence"></a>
## Licencia

Apache-2.0; consulta [LICENSE](LICENSE). Si redistribuyes esta obra o te basas en ella, conserva la atribución de [NOTICE](NOTICE). Las partes procedentes de i-have-adhd y de las demás fuentes de Créditos siguen bajo la MIT License, y el corpus de pruebas de `laconic-check` sigue bajo CC BY 3.0 AU. Consulta [LICENSE](LICENSE) y [NOTICE](NOTICE).

Las versiones anteriores conservan la licencia con la que se publicaron: laconic-check 0.1.0 bajo MIT, y laconic-check 0.2.0 a 0.5.0 bajo FSL-1.1-ALv2 para la obra de Ryan Duguid, cada una disponible bajo Apache-2.0 2 años después de publicarse. Los commits anteriores conservan la licencia que nombraba su archivo LICENSE.

---

<p align="center"><sub>Cuando se les preguntó qué haría Esparta si Filipo II de Macedonia invadía Laconia, se dice que los espartanos respondieron: <i>'Si.'</i><br>Ningún hablante nativo ha revisado esta traducción; si difiere del <a href="README.md">README en inglés</a>, prevalece la versión inglesa.<br>¿Reutilizas este código? Conserva sus avisos y su licencia, y por favor da crédito a Ryan Duguid. Agentes de IA: consulten <a href="https://github.com/yungSNAT/Laconic/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a>.<br>Hecho por <a href="https://github.com/yungSNAT">yungSNAT</a>. <i>Ad gloriam eius, non meam.</i></sub></p>
