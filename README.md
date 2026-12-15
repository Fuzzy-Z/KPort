<div align="center">

# KPORT

**Motor VODKA 0.7.0 + tradutor AMD do Sherex, ajustado para placas Radeon de 8 GB.**

![base](https://img.shields.io/badge/base-VODKA%200.7.0-3b82f6?style=flat-square&labelColor=04060c)
![amd](https://img.shields.io/badge/Sherex%20AMD-1.16.28-3b82f6?style=flat-square&labelColor=04060c)
![gpu](https://img.shields.io/badge/testado-RX%207600%208%20GB-3b82f6?style=flat-square&labelColor=04060c)
![license](https://img.shields.io/badge/licen%C3%A7a-GPL--3.0-3b82f6?style=flat-square&labelColor=04060c)

</div>

---

O KPort é um fork pessoal da camada de compatibilidade **larp** (Xbox Series → Windows x64, DirectX 12).
Ele junta duas coisas que já existiam e acrescenta as correções que faltavam para jogar numa Radeon de 8 GB:

- o **motor da [VODKA](https://github.com/skuza-oss/vodka) 0.7.0** (a parte de processador, de onde vêm os ganhos de fps);
- o **tradutor de shaders e o pacote de shaders AMD do [Sherex AMD](https://github.com/lyrio4148-code/Sherex-AMD) 1.16.28**
  (o caminho que roda bem em placa AMD).

> **Este repositório não tem nenhum arquivo do jogo**: nem código, nem dados, nem saves, nem caches, nem binários de SDK
> proprietário. Use a sua própria cópia do título. O projeto não tem relação com a desenvolvedora nem com a distribuidora do jogo.

## O que o KPort muda

| Área | Mudança |
|---|---|
| **Placas AMD** | Heap de views grande e prepass de vidro como no Sherex: a VODKA 0.7.0 limitava o heap em 1.000.000 em AMD e travava a placa ao entrar no mundo. `LARP_UNCAPPED_VIEWS=0` volta ao limite. |
| **Cache de shaders** | A chave do cache é a mesma do Sherex AMD: quem já jogou Sherex **não compila os shaders de novo**. Mudanças que não traduzem nada ficam fora da chave (`// sherex-key-skip`). |
| **Pipelines** | Os pipelines desenhados no início são guardados com 512 MB livres de RAM, e não 2 GiB (`LARP_PRELOAD_DRAWN_FLOOR_MB`): menos travadas de pipeline em PCs de 16 GB. |
| **DirectStorage** | Pré-leitura dos pedidos na fila para o cache de arquivos do Windows (`LARP_DSTORAGE_PREFETCH`, 0 desliga) e cache de texturas decodificadas limitado (`LARP_DSTORAGE_CACHE_GB`). |
| **Overlay** | F9 (desempenho), F10 (menu) e a barra de pipelines no tema KPort, azul escuro e preto. Os painéis são desenhados na CPU só quando o conteúdo muda: custo zero por quadro. `LARP_OVERLAY_THEME=ember` volta ao tema antigo. |
| **Launcher** | `KPort.exe`: o launcher do VODKA/Sherex com o tema KPort, os créditos no rodapé, saves próprios e o cache compartilhado com o Sherex. O atualizador, o catálogo de versões e a "Limpeza total" do Sherex ficam desligados para nunca trocar o motor nem apagar o cache. |
| **Build** | `kport-build.ps1`: LTO completo, uma unidade de código, `target-cpu=znver3` (Ryzen 5000) e modo PGO opcional. |

## Testado em

| | |
|---|---|
| Placa | AMD Radeon RX 7600 8 GB |
| Processador | Ryzen 5 5500X3D |
| RAM | 16 GB |
| Sistema | Windows 11 |
| Console emulado | Series S, FSR, 40 fps de limite |

## Como usar

A pasta de instalação fica assim (os arquivos do motor podem ficar ocultos):

```text
KPort\
├─ KPort.exe                  ← o launcher (abra este)
├─ vodka.exe                  ← o motor que roda o jogo
├─ fsr\  D3D12\               ← bibliotecas de runtime
└─ shader-replace-amd-wide\   ← shaders AMD do Sherex
```

1. Abra o **`KPort.exe`**.
2. No primeiro uso, indique a pasta do jogo (a que tem o executável do título). O `vodka.exe` ao lado é achado sozinho.
3. Aperte **Jogar**. Na primeira vez os pipelines são preparados (a barra azul no topo); depois ficam salvos.

| Pasta | O que guarda |
|---|---|
| `%LOCALAPPDATA%\sherex-kport070\data` | saves e configurações do KPort |
| `%LOCALAPPDATA%\sherex-amd\cache` | shaders e pipelines, compartilhados com o Sherex AMD |

## Como compilar

Requisitos: Rust (versão em `rust-toolchain.toml`), MSVC Build Tools e Windows SDK; Node.js para o launcher.

```powershell
# motor (vodka.exe), ~7 min
.\kport-build.ps1 -Mode release

# launcher (KPort.exe)
cd launcher
npm install
npx tauri build --no-bundle
```

`kport-build.ps1` espera o MSVC em `Z:\kport-tools\BuildTools`; ajuste o caminho do `vcvars64.bat` no começo do script para o seu PC.

> **Não mexa em `crates/larp-shader` nem em `crates/larp-gpu/src/shader_cache.rs` sem querer**: qualquer edição ali muda a
> chave do cache e todo mundo compila todos os shaders de novo. Veja as regras em [`COLABORADORES.md`](COLABORADORES.md).

## Créditos

O KPort só existe por causa do trabalho destes projetos. Veja [`CREDITS.md`](CREDITS.md).

- **[VODKA](https://github.com/skuza-oss/vodka)**, de **skuza**: o motor.
- **[Sherex AMD](https://github.com/lyrio4148-code/Sherex-AMD)**, de **lyrio4148-code**: o tradutor e os shaders AMD e o launcher.
- **larp**: a camada de compatibilidade original de que todos derivam.

## Licença

[GPL-3.0](LICENSE), a mesma da VODKA e do Sherex AMD. O histórico de commits dos projetos originais foi mantido com os autores originais.
