# Créditos

O KPort é um fork. Quase todo o código vem dos projetos abaixo, e os autores originais continuam no histórico de commits.

## Projetos de base

| Projeto | Autor | O que o KPort usa |
|---|---|---|
| [VODKA](https://github.com/skuza-oss/vodka) | **skuza** (skuza-oss, skuzadev) | O motor 0.7.0: CPU, memória, streaming, launcher e overlay. Veja [`README-VODKA.md`](README-VODKA.md). |
| [Sherex AMD](https://github.com/lyrio4148-code/Sherex-AMD) | **lyrio4148-code** e colaboradores | O tradutor de shaders AMD, o pacote `shader-replace-amd-wide`, o launcher em português e as regras de cache. Veja [`README-SHEREX.md`](README-SHEREX.md) e [`COLABORADORES.md`](COLABORADORES.md). |
| larp | autores do larp | A camada de compatibilidade Xbox Series → Windows de onde a VODKA e o Sherex derivam. |

## Código adaptado de outros forks

Marcado no código com `Adapted from ...` no ponto em que é usado:

- [larpcity/larp](https://github.com/larpcity/larp)
- iPixzl/larp
- VGLALALA/vodka-rdna
- OceanDrive, Tequila, dazacode, rinsrevenge, s3lverd

## Terceiros (em `third-party/`)

| Biblioteca | Licença |
|---|---|
| [Kerosene](https://github.com/ACDevkit/Kerosene) 0.10.1-alpha, de ACDevkit e colaboradores | MIT (`third-party/kerosene-0.10.1-alpha/licenses`) |
| [Opus](https://opus-codec.org) 1.5.2 | BSD-3-Clause |
| [libdeflate](https://github.com/ebiggers/libdeflate) 1.27 | MIT |
| Fonte Archivo (launcher) | SIL Open Font License (`launcher/src/fonts/OFL.txt`) |

## Licença

O KPort é distribuído sob a [GPL-3.0](LICENSE), a mesma da VODKA e do Sherex AMD. Quem redistribuir deve manter este
arquivo, a licença e os avisos de autoria.
