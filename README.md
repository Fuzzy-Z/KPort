# Sherex AMD

**O motor da VODKA 0.6.3 rodando em placa AMD.** A VODKA ([skuza-oss/vodka](https://github.com/skuza-oss/vodka)) é um fork do
larp feito só para NVIDIA; em placa AMD ela cai. O Sherex AMD junta o **motor da VODKA** (a parte de processador, de onde vêm os
ganhos dela) com o **tradutor de shaders do canal AMD do larp** e corrige a trava que a VODKA tem em placa AMD.

**Versão atual: Sherex AMD 1.16.28, base VODKA 0.6.3**. Anterior: **Sherex AMD 1.15.28** (0.5.5), **1.14.28**, **1.13.28**, **1.12.28**, **1.11.28**, **1.10.28** e **1.9.28** (0.5.5) e **1.7.28** (0.5.4). Versão de teste: **Sherex RDNA 1.13.28**, a edição para placas AMD mais antigas (antes: Sherex AMD 1.8.28 e Sherex RDNA 1.8.28 de teste) (antes: 1.6.28 e 1.5.28 também sobre a 0.5.4, 1.4.28 e 1.3.28 também sobre a 0.5.2, 1.2.28 sobre a VODKA 0.5.1, 0.1.28 sobre a 0.5.0, 0.28 sobre a 0.4.14).
O "28" do fim é o nome do Sherex e nunca muda: as versões seguem 1.3.28, 1.4.28, 1.5.28...

Feito e jogado numa **RX 6600 8 GB** (Ryzen 5 5600G, 16 GB de RAM, Windows 11, sem SAM/ReBAR), console Series S, 1080p com FSR 4.

**Este repositório não tem nenhum arquivo do jogo** (nem código, nem dados, nem saves, nem caches). Use a sua própria cópia.

## Versões de teste e Sherex RDNA

- **Canal de atualização**: no menu lateral do launcher, escolha **Estável** (o padrão, só as versões principais) ou **Teste** (as versões de teste também, publicadas como *pre-release*).
- **Versões**: o botão no menu lateral lista todas as versões, com as de teste marcadas. Instale qualquer uma, inclusive as **mais antigas**, para voltar atrás. O pacote é conferido por SHA-256, e as configurações, saves e cache ficam.
- **Sherex RDNA**: edição separada para placas AMD mais antigas (RX 5000, RX 580/570/480 e anteriores, Vega).
  - Ela é publicada à parte (tags `rdna-<versão>`, pacote `Sherex-RDNA-<versão>-win64.zip`), com as mesmas pastas e arquivos.
  - O launcher dela só atualiza para versões RDNA.
  - O launcher principal indica o Sherex RDNA como a versão ideal quando reconhece uma dessas placas, mas **nunca troca de edição sozinho**: você escolhe em Versões.
  - Ainda está em teste: os objetos que o jogo desenha com mesh shaders ainda não aparecem nessas placas, e o ray tracing em hardware fica desligado.

## Novo na 1.16.28

Testada numa RX 6600 8 GB + Ryzen 5 5600G + 16 GB num dia inteiro de partidas (31 testes, com live). O foco: **a VRAM parar de
encher e derrubar o jogo**, menos travadas e menos textura "massinha".

- **Base VODKA 0.6.3** (antes 0.5.5): 0.6.0 (streaming de texturas), 0.6.1 (menos travadas ao mirar e em tiroteio), 0.6.2 (texturas
  descomprimidas reaproveitadas) e 0.6.3 (o primeiro menu aceita teclado, mouse e controle enquanto os pipelines compilam).
- **A VRAM não enche mais e volta sozinha**:
  - **Válvula da VRAM**: quando a placa chega no limite que o Windows dá ao jogo, as texturas **distantes** afinam um ou dois níveis por
    alguns segundos, em vez de o Windows jogar a memória do jogo para a RAM (o "swap" que derrubava o fps e não voltava mais). Elas
    voltam ao normal quando sobra memória. Num assalto com a placa estourada, ela voltou de 7,4 para 6,5 GB em ~45 s.
  - **Heaps próprios do ray tracing** (blocos menores): o RT parou de prender a memória das outras partes (1.314 → 692 MB num teste).
  - **Reserva de memória da placa** para o jogo (`SetVideoMemoryReservation`, 85% do orçamento).
- **Padrões novos para placas de 8 GB** (a configuração medida na RX 6600):
  - orçamento de streaming do jogo **2800 MB** (era 2500: o próprio jogo baixava a resolução das texturas; 3200 estourava em Vice City);
  - folga da placa de **6500 MB** em placa de 8 GB;
  - textura **Completo** no preset Médio (com a válvula, as de perto ficam inteiras e só as de longe afinam);
  - sem a cópia de 1,5 GB do DirectStorage na RAM em PC de 16 GB (era ela que fazia o jogo parar 1–3 s a cada área nova).
- **Carregamento mais rápido**: a VODKA 0.6.2 lia e descomprimia as texturas com **só 2 threads** em processador de 6 núcleos/12 threads;
  agora o launcher usa **metade das threads do PC** (6 num Ryzen 5 5600G). Menos massinha andando rápido e menos paradas do jogo
  "segurando você" até a área carregar.
- **Fases pesadas primeiro** (do Port Gellhorn 0.8.5): as threads que gravam os comandos de desenho pegam primeiro as fases mais pesadas do
  quadro (a iluminação começava ~17 ms depois e segurava o quadro). Ajuda onde o processador é o limite, como em Vice City. Não muda a imagem.
- **"Desativar ray tracing" volta, EXPERIMENTAL**: o motor traça contra uma instância a 10 mil km (nenhum raio acerta), em vez da estrutura
  vazia que travava a AMD. Rodou sem travar numa RX 6600, mas ainda está em teste: se a tela congelar, reinicie o PC e desligue a opção.
- **Kerosene incluído** (menu de mods do modo história, MIT, [ACDevkit/Kerosene](https://github.com/ACDevkit/Kerosene)): opção
  **"Kerosene (menu de mods)"** na aba Game, desligada por padrão. No jogo: controle RB + seta para a esquerda, ou F4. Um Kerosene instalado à
  mão continua como está.
- **Ícones dos botões**: nova opção na página de controles: Automático, **PlayStation** (para quem usa DualShock pelo DS4Windows ou pelo Steam,
  que aparece como controle de Xbox), Xbox ou Teclado.
- **Logs que ajudam**: a cada 10 s o log diz como está o carregamento (leituras, tempo de disco, descompressão e BCPack, espera na fila), e
  quando a válvula da VRAM age (`streaming pressure ... card_past`).
- **Ainda em aberto**: os gatilhos do DualShock 4 num exercício do jogo (mande o log se acontecer com você) e paradas curtas para carregar
  em Vice City, onde o processador fica no limite.

## Novo na 1.15.28

- **FSR 3x e 4x (experimental)**: o FSR gera o quadro do meio e o Sherex monta os outros a partir dos vetores de movimento do jogo. Pode aparecer borrão ou "fantasma" na borda do que se mexe rápido. Se o passo do Sherex falhar, volta sozinho para 2x.
- **3x e 4x com qualquer gerador**, e trocar de gerador não derruba mais para 2x. O XeSS continua em 2x em placa AMD (limite da biblioteca da Intel).
- **Menos engasgos**: o motor não joga mais fora as texturas guardadas a cada quadro e guarda menos quando a memória de vídeo estoura (~32 MB no lugar de ~256 MB). A varredura de memória feita para o cache de shaders da NVIDIA não roda mais em AMD (levava até 16 s por minuto nos primeiros minutos de jogo e causava engasgos).
- **Placas de 16 GB** (como a RX 9070 XT): as texturas distantes baixam 1 nível só quando a memória de vídeo estoura, e voltam quando sobra memória.
- **Fim do travamento com "Desativar ray tracing"**: em placa AMD a GPU parava (erro 0x887A0006) uns 10 s depois de entrar no mundo. A opção saiu do launcher e, em placa AMD, o motor mantém o ray tracing ligado, também pelo JOGAR-sem-launcher.cmd e em configurações antigas.
- **Nova opção "Corrigir brilhos na água e no vidro"** (desligada por padrão): tira as manchas verdes e os brilhos coloridos na água, nos vidros e nos carros, usando cerca de 800 MB a mais da placa. Em placas de 8 GB, o jogo baixa sozinho as texturas mais distantes para caber.
- **Relatório de crash**: quando o jogo cai, o console do launcher mostra a causa, a placa, o FPS e a memória de vídeo antes da queda, os erros e dicas para AMD. O relatório fica salvo em `logs\crashes`, com um .zip pronto para mandar, e o botão **Relatório de crash** abre a pasta.
- **Menu F10 em português**, no idioma do launcher.

## Novo na 1.14.28

- **Tela cheia sem bordas pretas** quando a resolução é menor ou de outro formato que o monitor. Nova opção **"Preencher a tela"** na aba Graphics:
  - **Esticar** (padrão): cobre o monitor inteiro, na tela cheia em janela e na exclusiva (RSR). A imagem fica um pouco esticada se o formato for outro.
  - **Cortar**: amplia sem esticar até cobrir o monitor e corta o que passa das bordas (pode cortar um pouco do HUD). Só na tela cheia em janela.
  - **Bordas pretas**: mantém o formato e completa com faixas pretas, como antes.
- Dica: uma resolução no mesmo formato do monitor (1600x900 ou 1280x720 num 1920x1080) cobre a tela sem esticar nem cortar.

## Novo na 1.13.28

- **Fim da tela preta e das luzes estouradas** ao entrar no mundo ou depois de menus e cortes de câmera: a pausa do ray tracing na entrada dura no máximo uns 10 segundos, qualquer que seja o FPS (antes podia passar de 40 s com FPS baixo), e só se repete depois de 3 s sem ray tracing.
- **VRAM que não estoura em placas de 8 GB** (quedas bruscas de FPS, principalmente com OBS aberto):
  - Em placas com menos de 10 GB o limite de sobreposição do alias pool fica desligado, como na 1.11.28 (cerca de 900 MB a menos). Alguns brilhos coloridos em vidros podem voltar quando a tela muda.
  - A redução automática de textura parte do nível que você escolheu e desce mais um nível quando a placa passa do limite de verdade.
- Opção **"Economia de VRAM (alias pool)"**: em placas com menos de 10 GB já vem ligada sozinha; nas maiores continua opcional.

## Novo na 1.12.28

- **Presets gráficos Ultra / Alto / Médio / Baixo** (quadro "Qualidade gráfica" na tela inicial): cada um define a qualidade exata do F10 para o poder do PC.
  - O launcher indica o preset certo pela VRAM: 15 GB ou mais, Ultra; 10 GB, Alto; 7 GB, Médio; menos, Baixo. AMD antigas ficam no Baixo.
  - Na primeira abertura, só as opções do F10 que você nunca mexeu recebem o preset recomendado; o que você já ajustou fica como está.
- **Fim das texturas brilhando ao mudar de tela** (contornos vermelhos, azuis e roxos): o limite de sobreposição do alias pool (`LARP_ALIAS_OVERLAP_LIMIT`) volta ligado em todas as placas.
  - Em placas de 8 GB isso usa mais VRAM. Se faltar memória, a opção **"Economia de VRAM (alias pool)"** desliga o limite (economiza VRAM, mas o brilho pode voltar).
- **Menos micro travamentos ao mirar**: os presets Médio e Baixo desligam a profundidade de campo (o desfoque ao mirar).
- **Catálogo de versões** não fica mais só com a tela borrada.
- **Atalho na área de trabalho**: criado na primeira vez que o launcher abre depois de extrair o zip. Para tirar, desmarque **"Atalho na área de trabalho"** no menu lateral; se você apagar o atalho, ele não volta.
- **Jogar sem launcher (.cmd)**: quando o jogo fecha com erro, mostra um diagnóstico em português com a causa provável e quais arquivos enviar.
- **[COLABORADORES.md](COLABORADORES.md)**: guia para quem for atualizar o Sherex, com o foco em desempenho, qualidade e ganho de fps, as regras do projeto e ideias para tirar stuttering.

## Novo na 1.11.28

- **Limpeza total** (no cartão de versão do menu lateral e no catálogo de versões): para quem está com bugs, apaga de uma vez todas as pastas do Sherex.
  - Apaga o cache de shaders e pipelines, os logs, as configurações do launcher (a pasta do jogo continua configurada), o `settings.ini` do jogo, os arquivos temporários e os restos de versões antigas (logs, cache, `jogo.txt`, `.bak`).
  - **Os saves ficam**, a não ser que você desmarque "Manter meus saves". O programa e os arquivos do jogo nunca são apagados.
  - Pede confirmação, não roda com o jogo aberto, e no fim oferece reiniciar o launcher. Depois é só instalar a versão que quiser pelo catálogo, para um download limpo.
- **Catálogo de versões**: um pop-up com todas as versões em cartões (filtros Estáveis / Teste / RDNA, data, tamanho, novidades), com download e instalação **direto pelo launcher**, sem abrir o GitHub.
- **Cartão de versão no menu lateral**: ao passar o mouse aparecem a versão, a atualização disponível e as opções de atualização.
- **Fim do erro "HTTP 403 Forbidden"** na lista de versões:
  - A API do GitHub permite 60 consultas por hora. O launcher agora guarda a lista e só pergunta se ela mudou (ETag), o que não conta no limite.
  - Se o limite estourar mesmo assim, usa a lista guardada e o feed público de releases.
- **Abas do launcher** mais espaçadas e **tradução completa** (mais 273 textos e 114 mensagens de progresso em português).
- **Desativar ray tracing** continua só uma opção (vem desligada). Ao religar, as suas configurações de ray tracing de antes voltam.
- **Menos VRAM em placa AMD** (de jaxe AMD e clancy-larp): as cópias pequenas de buffers do jogo vão quatro a quatro para blocos de 256 KiB, em vez de um bloco de 256 KiB cada. Medido por eles numa RX 6600 XT de 8 GB: cerca de 430 MB a menos. Não muda o fps (`LARP_PACK_COPIES=0` desliga).
- **Quadros mais regulares com o FSR Frame Generation** (de clancy-larp): um quadro começa pelo menos um intervalo depois do anterior, sem correr para compensar. Sem custo de fps (`LARP_EVEN_PACING=0` desliga, `1` liga sempre).
- **Heaps próprios para os tiles** das estruturas de ray tracing e da geometria do streaming: menos memória presa na placa (`LARP_TILE_HEAPS=0` desliga).
- **RX 6000: crash na primeira cutscene e com efeitos de dano** (de clancy-larp): os índices de heap do programa `3e28ebd6128bd351` são marcados como não uniformes, só em RDNA 2. Só esse shader é traduzido de novo; os outros shaders já preparados continuam valendo (`LARP_HEAP_NONUNIFORM=0` desliga).

## Novo na 1.10.28

- **Crash ao abrir "Game Assertion (0x80000003)" consertado** (o da tela "Windows ran out of memory", que dava mesmo com espaço livre no disco):
  - O motor reservava a memória de vídeo do console (6,1 GB) de uma vez no limite de commit do Windows. Num PC de 16 GB com arquivo de paginação pequeno ou ainda crescendo, sobrava pouco, e uma alocação do próprio jogo falhava logo em seguida (STATUS_NO_MEMORY).
  - Agora ela só é reservada inteira quando o limite de commit tem folga (10 GB depois dela). Sem folga, as páginas são commitadas quando o jogo as usa, e o motor tenta de novo por alguns segundos enquanto o arquivo de paginação cresce. `LARP_COMMIT_WHOLE=1` / `0` força um ou outro.
- **Os pipelines preparados no launcher valem no jogo:**
  - O manifesto de pipelines da 0.5.5 levava todas as variáveis `LARP_` em conta. A preparação rodava com variáveis diferentes das do jogo, então o jogo descartava o manifesto e "montava" os ~100 mil pipelines de novo no menu (e a preparação seguinte refazia o que o jogo fez).
  - Agora a preparação roda com o mesmo ambiente do jogo, e o manifesto ignora as variáveis do launcher que não mudam um pipeline (pastas, overlay, controle, Anti-Lag, envio enquanto prepara etc.).
  - Na preparação (sem o jogo aberto), PCs de 16 GB compilam 6 pipelines de uma vez (antes 4) e os de 24 GB 8 (antes 6). A trava de memória baixa continua valendo.
- **Padrão para placa AMD com menos de 10 GB** (a configuração medida na RX 6600 8 GB):
  - Alias pool em 512 MB sem prioridade alta (`LARP_ALIAS_OVERLAP_LIMIT=0`, `LARP_RESIDENCY_ALIAS_POOL=0`): a placa não estoura.
  - Orçamento de streaming 2500 MB quando você não escolheu outro.
  - Envio enquanto prepara ligado (`LARP_SEND_AS_PREPARED=1`, corte 256): +1,5 fps.
  - As opções do F10 que você **não** escolheu recebem as testadas (FSR qualidade, texturas 1 nível abaixo, sombras médias, reflexos/partículas/espelhos baixos, grama 0,5 etc.). O que você escolheu no F10 não muda.
- **Desativar ray tracing** (Configurações): `LARP_RT=off` no jogo inteiro (libera 600 a 960 MB da placa) e as opções de ray tracing do F10 no mínimo.
- **JOGAR-sem-launcher.cmd** não fecha mais ao abrir:
  - Estava com quebras de linha LF, que o cmd.exe lê errado.
  - Agora acha a pasta do jogo pelo launcher e, se não achar, pergunta.
  - Usa a mesma configuração do launcher e mostra o fim do log se o jogo fechar com erro.

## Novo na 1.9.28

- **VODKA 0.5.5 no motor**, aplicada com o `.sherex\merge-upstream.ps1 -From v0.5.4 -To v0.5.5`:
  - **Abertura rápida (warm pipeline manifest)**: o `warm-manifest-v1.bin`, ao lado dos pipelines no cache, guarda quais pipelines já foram feitos.
    - Da segunda abertura em diante o menu não traduz nem monta de novo o que já está no disco (`LARP_WARM_MANIFEST=0` desliga).
  - Idioma do jogo (`LARP_GAME_LANGUAGE`), esconder a barra "Compiling pipelines" (`LARP_HIDE_PIPELINE_BANNER=1`), resoluções 16:10, e `frame_generator = xess` do `settings.ini` respeitado.
- **Tradutor de shaders sem mudança**: o conserto da fumaça e das explosões vermelhas da 0.5.5 é no tradutor da VODKA (`narrow_guarded_selects`), que o Sherex não usa.
  - O tradutor do canal AMD do larp não tem essa função, então os shaders e os pipelines já preparados continuam valendo.
- **O launcher ficou o da 1.8.28.** As mudanças do launcher da VODKA 0.5.5 (12 idiomas, minimizar ao jogar, cache de texturas na tela) conflitam com o PT/EN do Sherex e ficaram para uma próxima versão do launcher.
- **Placa de 8 GB: dica medida numa RX 6600** (vale desde a 1.5.28, VODKA 0.5.3):
  - O `LARP_ALIAS_OVERLAP_LIMIT` (ligado por padrão; conserta o contorno vermelho e azul na água) faz o alias pool (os alvos de desenho do jogo) ir de 512 para 1.330 MB na placa.
  - Numa RX 6600 isso passou o orçamento da placa em 1,1 a 2,3 GB, e as cenas médias caíram para 10–13 fps.
  - A 1.3.28, que não tinha esse limite nem a prioridade alta no alias pool em placa de 8 GB, deu na mesma RX 6600 24 / 21 / 19 / 17 fps (<4 / 4–6 / 6–8 / 8+ mil desenhos), sem cair, por 80 minutos.
  - Para voltar a esse uso de memória: `LARP_ALIAS_OVERLAP_LIMIT=0` e `LARP_RESIDENCY_ALIAS_POOL=0` (o contorno na água pode voltar). Ainda não medido na 1.9.28.

## Novo na 1.8.28 (teste)

- **AMD Radeon Super Resolution**: opção **"Tela cheia exclusiva (AMD Super Resolution)"** em Configurações → Gráficos, desligada por padrão (`LARP_DISPLAY_MODE=exclusive`).
  - O RSR do Adrenalin só funciona em tela cheia exclusiva, numa resolução menor que a do monitor; em tela sem bordas o driver não reconhece o jogo.
  - Com a opção ligada, a tela passa para a resolução do jogo, na maior taxa de atualização disponível. Ligue o RSR no Adrenalin e escolha no jogo uma resolução menor que a do monitor.
  - Alt+Tab sai e volta sozinho; Alt+Enter liga e desliga.

## Novo na 1.7.28

- **Canal de teste, lista de versões e Sherex RDNA** (acima).
- **Preparar shaders também monta os pipelines do jogo.** Shader não é a mesma coisa que pipeline:
  - O jogo tem cerca de 26 mil shaders (programas).
  - Com eles, cria cerca de 96 mil pipelines (cada shader com o estado de desenho). É isso que o contador "Compiling pipelines X / 96230" conta.
  - A preparação monta antes do jogo os pipelines que as sessões anteriores listaram, e grava o cache deles. Depois de uma atualização ou de um driver novo, o menu não compila tudo de novo.
- **Crash ao abrir** (`0x80000003` em `+0x19f4f58`, `r11 = 0xC0000017`): a causa era o Windows recusando memória enquanto aumenta o arquivo de paginação (PCs de 16 GB), não a janela.
  - O motor tenta de novo por ~7 s e registra no log.
  - O launcher explica o arquivo de paginação se a memória acabar de vez.
- **Aba Save**: os saves aparecem à medida que são encontrados e podem ser usados durante a busca.

## Novo na 1.6.28

- **AMD Anti-Lag 2**: menos atraso entre o controle ou o mouse e a tela. O Sherex usa o SDK do Anti-Lag 2 da AMD: o driver segura o
  jogo logo antes de ele ler a entrada (no mesmo ponto em que o Reflex da NVIDIA atua), em vez de só atrasar dentro do driver como o
  Anti-Lag do Adrenalin sozinho. Ligado por padrão; fica de lado enquanto a geração de quadros roda. Desliga em Configurações →
  Gráficos → "AMD Anti-Lag 2" (`LARP_ANTILAG=0`). Precisa do Adrenalin 24 ou mais novo; testado na RX 6600.
- **Stream budget automático**: o padrão volta a ser o do motor (um terço da memória da placa abaixo de 10 GB, sem limite acima). Os
  2500 MB fixos seguravam placas de 12 e 16 GB no streaming de uma placa de 8 GB. Quem estava com 2500 (o padrão antigo) passa para o
  automático uma vez; quem escolheu outro valor continua com ele.
- **Jogabilidade**: na aba Jogar, escolha entre **Controle** e **Mouse e teclado** com um clique (vale a partir da próxima vez que o
  jogo abrir).

## Novo na 1.5.28

- **VODKA 0.5.4** (passando pela 0.5.3): mouse mais suave, a maquiagem do espelho sem o rosto escuro, correções de crash da GPU,
  DLSS-G corrigido em placas de 8 GB, compilação ao abrir mais rápida e uma trava de RAM na compilação (PCs de 32 GB compilam no
  máximo 8 ao mesmo tempo e desaceleram quando a RAM livre cai abaixo de 2 GB). O que é do Sherex continua: async compute desligado
  na AMD, no máximo 8 compilações de uma vez em placa AMD, o vidro que travava o compilador da AMD.
- **Preparar shaders muito mais rápido**: a busca lia duas vezes todo arquivo do jogo de até 2 GB (46 GB na RX 6600) numa thread só, e
  traduzia o cache de outro port instalado dentro da pasta do jogo (19 mil shaders que não são do jogo). Agora cada arquivo é lido uma
  vez, até 4 de uma vez; os pacotes de textura e mapa (`.ttpf`, 37 GB, nenhum shader) e as pastas de cache e de outros ports ficam de
  fora; e o `prepare-index.tsv` (ao lado do cache) lembra os arquivos sem shader. A busca caiu de minutos para ~4 s, achando os mesmos
  25.985 shaders (`LARP_PREPARE_ALL=1` lê tudo). A preparação roda com prioridade normal em todos os núcleos menos um.
- **Aba Save**: acha os saves do jogo em todos os discos (as versões antigas guardavam o save na pasta do próprio port, onde o
  launcher não procurava), mostra o save em uso e a pasta do último save encontrado, junta todos numa **biblioteca de saves** local
  (`saves-biblioteca`, sem repetir) e troca o save atual com dois cliques, guardando antes o atual na biblioteca. O save é regravado
  no formato que o port lê, então saves de versões antigas (outra pasta de usuário/configuração, nome de pasta diferente, formato antigo)
  também entram.
- **Atualizações**: o launcher procura versão nova a cada 10 minutos (antes, a cada 3 horas).

Como o tradutor de shaders da VODKA mudou, a primeira preparação depois de atualizar traduz tudo de novo.

## Novo na 1.4.28

- **Preparar shaders vira uma aba**: o launcher não fica mais travado atrás de uma janela. A aba "Shaders" aparece no menu durante a
  preparação, com a porcentagem ao lado, e dá para usar as outras abas. A barra enche também na busca dos shaders (GB dos arquivos
  do jogo lidos, com o tempo restante) e o `vodka.exe` da preparação roda com prioridade abaixo do normal.
- **Português e inglês**: o launcher segue o idioma do Windows (português em qualquer `pt-*`, inglês nos outros); dá para escolher
  no menu lateral, em "Idioma".
- **Melhor versão para o seu PC**: o launcher lê o [`sherex-compat.json`](sherex-compat.json) deste repositório, que diz qual versão
  combina com cada placa/VRAM/RAM e por quê, e oferece essa versão (uma mais antiga que a instalada só entra com um clique). As
  regras mudam aqui conforme as versões forem testadas em mais PCs, sem launcher novo. Por enquanto todas apontam para a mais nova.
- **Logs por sessão**: cada sessão de jogo ou de preparação fica em `logs\sessoes\` (as 30 últimas). Preparado para enviar o log e um
  resumo do PC (placa, VRAM, RAM, threads, Windows, driver, versão, como terminou) ao desenvolvedor, sem nome de usuário nem nome do
  PC, quando o `sherex-compat.json` tiver um `logWebhook`; **por enquanto ele está vazio e nada é enviado**. A opção "Enviar logs ao
  desenvolvedor" no menu lateral desliga o envio.
- **RAM**: o cache de texturas do DirectStorage fica também na RAM (1,5 GB num PC de 16 GB, 6 GB num de 32 GB, sempre deixando 6 GB
  livres; `LARP_DSTORAGE_RAM_MB` muda, `0` desliga) e as páginas guardadas para reuso sobem para 512 MB / 1 GB / 2 GB / 4 GB (16 / 24 /
  32 / 48+ GB).
- **Janela do jogo**: quando o Windows recusa criar a janela logo na abertura (crash `0x80000003`), o Sherex tenta de novo por ~5 s.
- **FSR**: pré-exposição protegida como no DLSS (sem quadros estourados depois de um valor ruim).
- **Log**: mostra a placa de verdade (nome, fabricante, VRAM) em vez de "RX 6600" em toda placa AMD.

## Novo na 1.3.28

- **Motor da VODKA 0.5.2**: clima corrigido, VSync, correção de uso de memória liberada no COM, compactação das estruturas de ray
  tracing, folga de VRAM reservada para o upscaler (512 MB numa placa de 8 GB), "Preparando shaders" em lotes com um único device, e
  o motor volta para o shader original quando o driver recusa um pipeline de substituição. A opção de desligar o ray tracing saiu do
  launcher (como na VODKA). As proteções AMD seguem iguais e a auditoria de shaders da VODKA agora olha a lista AMD.
- **RAM por tamanho do PC** (o motor lê a RAM instalada):

  | RAM | Compiladores de pipeline ao mesmo tempo | Páginas de memória guardadas para reuso |
  |---|---|---|
  | 16 GB | 4 (cada um ocupa 400–600 MB) | 64 MB |
  | 24 GB | 6 | 256 MB |
  | 32 GB | 8 (o limite da AMD) | 256 MB |
  | 48 GB ou mais | 8 (o limite da AMD) | 512 MB |

  Vale também para o "Preparando shaders". `LARP_PIPELINE_WORKERS` / `LARP_PRELOAD_THREADS` e `LARP_ARENA_KEEP` continuam mandando
  quando definidos.
- **VRAM**: além da textura adaptativa da 1.2.28 e da folga do upscaler, placas com menos de 7 GB guardam 128 MB de mips (em vez de
  256 MB). O launcher continua ligando `LARP_MEM_LOG=1`.
- **Atualiza sozinho junto com a VODKA** (abaixo).

## Atualização automática junto com a VODKA

O workflow `.github/workflows/sherex-vodka-sync.yml` olha a cada 6 horas a última release de
[skuza-oss/vodka](https://github.com/skuza-oss/vodka/releases). Quando sai uma VODKA nova:

1. `.sherex/merge-upstream.ps1` aplica só a diferença entre a VODKA anterior (`.sherex/upstream.txt`) e a nova por cima do Sherex
   (junção de três vias): tudo que é do Sherex fica (tradutor AMD, shaders AMD, proteções AMD, launcher, otimizações de VRAM/RAM). O
   `.github/`, os `scripts/` da VODKA (pacote NVIDIA) e os arquivos de versão do launcher ficam de fora.
2. `.sherex/version.ps1 -Next` sobe a versão mantendo o **.28** (1.3.28 → 1.4.28).
3. Roda os testes do motor e do launcher, compila do mesmo jeito que as releases da VODKA (LTO completo, AVX2) e `.sherex/package.ps1`
   monta o pacote (confere que todos os shaders AMD estão lá; D3D12, FSR e licenças vêm da release anterior).
4. Faz o commit, cria a release com o zip completo, o zip de update e o `SHA256SUMS.txt`; o launcher de quem joga pega sozinho.

**Se a VODKA nova mexer num arquivo que o Sherex também mudou (conflito) ou trocar a versão do Agility SDK, nada é publicado**: abre
uma issue "VODKA vX precisa de revisao" para resolver à mão, para nunca sair uma versão que quebre na AMD. Também roda na hora em
**Actions → Sherex segue a VODKA → Run workflow**. Com a variável do repositório `SHEREX_DRAFT` = `true`, as releases saem como
rascunho para testar antes de publicar.
## Novo na 1.2.28

- **Motor da VODKA 0.5.1**: áudio sem estalos (o mixer do jogo volta a ter prioridade de tempo real), frame pacing suave a 30/40/60
  fps, espera de fence de 25 ms (sem acordar a CPU a cada 1 ms). As proteções AMD do Sherex seguem iguais; os shaders da tabela AMD
  saem iguais byte a byte aos da 0.1.28 (o cache de pipelines continua valendo).
- **Placas de 8 GB: textura adaptativa** (`crates/larp-gpu/src/cardmem.rs`, `pressure_second`). Numa placa com orçamento abaixo de
  10 GB, quando o uso da VRAM fica 5 s acima da meta do motor (os caches já foram descartados e não bastou), as texturas do streaming
  descem um nível (no máximo dois, 30 s entre passos); voltam um nível quando sobra espaço por 2 minutos. É o caminho do Detalhe de
  textura do menu: o jogo transmite os níveis pela própria escolha, então a VRAM e a RAM diminuem juntas; nada vai para a RAM.
  `LARP_AUTO_TEXTURES=0` desliga. O launcher liga `LARP_MEM_LOG=1`: o log mostra a VRAM por parte a cada 10 s.
- **Launcher**:
  - **Janela "Preparando shaders"** no Play: se o motor, os shaders AMD, o jogo ou o driver mudaram desde a última preparação
    completa, prepara antes de abrir (barra, X de Y, tempo restante); **Cancelar e jogar** abre na hora. Depois, o Play vai direto.
  - **Atualização pelo GitHub** (painel no pé da barra lateral): **Procurar atualização** / **Atualizar para vX**, chave
    **Atualização automática** (ligada por padrão: instala sozinho ao abrir e a cada 3 h, esperando o jogo fechar) e o link das
    releases. Baixa só das releases deste repositório, confere o SHA-256, troca só os arquivos do programa e apaga os que a versão nova
    não tem mais (`sherex-files.txt`); configurações, saves, logs e cache ficam. Sem a API do GitHub quando ela recusa (limite de
    60 consultas por hora).
- **Versão renomeada para 1.2.28** (a numeração 0.1.x fica para trás; a 1.2.28 conta como mais nova para o atualizador).

## Novo na 0.1.28

- **Motor da VODKA 0.5.0**: o pacote de CPU da cidade (listas de comando traduzidas em threads próprias, caminhos sem trava,
  agendador para 6 núcleos), XeSS 3.0.2, o limite de memória de compromisso ao compilar pipelines, a correção da luz do sol vazando em
  interiores, a tela que não apaga com controle, e o resto da 0.5.0 que não depende do tradutor dela.
- **Mantido do Sherex**: o tradutor do larp AMD, os shaders da tabela AMD (os 87 `.dxil` saem iguais byte a byte aos da 0.28) e todas
  as proteções AMD do motor (abaixo).
- **Async compute desligado na AMD** (`crates/larp-gpu/src/queues.rs`): a fila de compute assíncrona é ligada por padrão na VODKA 0.5.0
  e só foi medida em NVIDIA; numa placa AMD ela fica desligada a menos que `LARP_ASYNC_COMPUTE=1`. A detecção da placa AMD passou para
  antes da criação das filas (`crates/larp-gpu/src/host.rs`), para a fila já nascer do tipo certo.
- **Compiladores de pipeline**: `LARP_PIPELINE_WORKERS` (VODKA 0.5.0) e `LARP_PRELOAD_THREADS` (larp AMD) valem os dois; sem nenhum,
  no máximo 8 numa AMD.
- **Fica de fora da 0.5.0**: as mudanças no tradutor da VODKA (`opt.rs`: diamantes, CFG, a correção das cutscenes brancas da RTX 50),
  porque o tradutor é o do larp AMD.
- **Launcher de volta** (`launcher/`): o da VODKA 0.5.0, adaptado para o Sherex:
  - sem atualização automática (as versões da VODKA são de NVIDIA e trocariam o motor AMD);
  - só usa `shader-replace-amd-wide` (nunca os shaders da VODKA nem os do código-fonte);
  - baixa o Agility SDK 1.621.0 (o que o motor pede) em vez do 1.620.2;
  - passa a configuração testada na AMD (a mesma do launcher em script da 0.28: FSR 4, `LARP_RT_HOLD_FRAMES=300`, sem os caminhos
    da VODKA que mudam o trabalho da placa);
  - opções novas: **Teclado e mouse no jogo** (desligado = o controle Xbox/XInput fica com o slot do jogador e funciona no jogo, não só
    no F10), **Listas diferidas**, **Async compute (experimental na AMD)**, **Segurar ray tracing ao entrar no mundo**;
  - esconde o que é só da NVIDIA (DLSS, Ray Reconstruction, MFG-Unlocker, Reflex) e os efeitos de tela que dependem do tradutor da VODKA;
  - marca Sherex (nome, ícone), sem o botão de apoio da VODKA; mostra a versão do Sherex e a base VODKA;
  - se acha sozinho quando a pasta é movida; save, configurações e cache em `%LOCALAPPDATA%\sherex-amd`.

## O que mudou em relação à VODKA, e por quê

1. **Tradutor de shaders trocado** (`crates/larp-shader`): é o do canal AMD do larp (larp 1.2.3-amd.2, `dfb8574`, com o patch do
   [port-gellhorn](https://github.com/luannzin/port-gellhorn) v0.10.0), mais `emit/vodka_compat.rs`, que dá ao motor da VODKA os nomes
   que ele pede (nada ali muda uma tradução). O tradutor da própria VODKA gera uma família inteira de shaders grandes de compute que
   derruba o compilador de shaders do driver AMD (`amdxc64.dll+0xd5aab0`, ainda no menu); o do larp AMD compila os mesmos.
2. **Shaders de substituição para a tabela de descritores da AMD** (`shaders/replace-amd/` + `apps/larp/build.rs`): **esta era a trava
   na entrada do mundo.** Na AMD o motor faz a tabela de descritores com 2.097.152 posições (na NVIDIA, 1.000.000), e os shaders de
   substituição acham as posições reservadas por um tamanho fixo na hora de compilar (`LARP_VIEW_HEAP_SIZE`). A VODKA carrega uma versão
   só, a de 1.000.000: numa RX 6600 o `CS_FormulaOperation` (`0aa7934094794dbf`) lia descritores errados, ficava em laço e a placa
   travava ~5 s depois de entrar no mundo (achado com DRED). O build gera `target/shader-replace-amd-wide/`, os shaders do larp
   AMD compilados para 2.097.152, que é o que o launcher usa.
3. **Proteções AMD do canal AMD do larp no motor**: detecção de placa AMD (`set_host_amd`), ray tracing segurado nos primeiros quadros
   que traçam (`LARP_RT_HOLD_FRAMES`, 60 por padrão na AMD; o launcher usa 300), estruturas de ray tracing em memória inteira
   (`LARP_WHOLE`), no máximo 8 compiladores de pipeline ao mesmo tempo, o pipeline do vidro que derruba o compilador AMD deixado de fora
   (`LARP_AMD_GLASS_PREPASS=1` devolve), FSR forçado por versão (`LARP_FSR_VERSION`), Agility SDK 1.621 (`apps/larp/src/agility.rs`),
   e (0.1.28) async compute desligado na AMD.
4. Dois shaders de substituição da VODKA (`d3c330847c597f3c`, `ecbdc68c0c21db6f`) com a variável `matrix` renomeada: o `dxc` do Windows
   SDK 22621 não aceita esse nome.
5. `prepare-shaders` com opções de diagnóstico (`LARP_PREPARE_CS_ONLY`, `_TRACE`, `_ONLY`, `_DUMP`, `_SKIP`): foi assim que os shaders
   que derrubavam o compilador foram achados sem abrir o jogo.
6. **Tirados**: os `scripts/` da VODKA (empacotam a versão dela e baixam DLSS, Streamline, MFG-Unlocker) e o `.github/` dela.

Os dois primeiros commits deste repositório são a VODKA 0.4.14 como veio do zip e o Sherex 0.28 sobre ela; o da 0.1.28 traz a VODKA
0.5.0 com as mudanças do Sherex por cima (junção de três vias com a 0.4.14 como base); o da 1.2.28, a VODKA 0.5.1 (junção do
`v0.5.1` do upstream sobre a 0.1.28, sem conflito no motor); o da 1.3.28, a VODKA 0.5.2 (cinco conflitos resolvidos à mão, mantendo as proteções AMD).

**Não tem**: DLSS, Streamline e geração de quadros da NVIDIA; os efeitos de tela desligáveis da VODKA (vinheta, desfoque, bordas
escuras, distorção de calor), que dependem do tradutor dela. Geração de quadros: a do FSR (F11), a do XeSS, ou o Lossless Scaling por
cima.

**Medido na 0.28** (RX 6600, com o DRED ligado, que custa uns 4–5 fps): 25,2 / 18,1 / 16,9 fps com <4 / 4–6 / 6–8 mil desenhos por
quadro. Conhecido: o motor da VODKA ocupa quase toda a memória da placa (7,2 GB numa de 8) e joga o resto para a RAM; com OBS e outros
programas abertos, **Card VRAM Budget** = 6144 no launcher (ou `--card-budget=6144` no `vodka.exe run`, ainda em teste) faz ele mirar
em ~5,8 GB.

## Baixar e jogar (release)

Na página **[Releases](https://github.com/lyrio4148-code/Sherex-AMD/releases)** deste repositório, cada versão tem:

| Arquivo | Para quê |
|---|---|
| `Sherex-AMD-<versão>-win64.zip` | **Instalação nova**: extraia numa pasta nova (fora da do jogo). |
| `Sherex-AMD-<versão>-update.zip` | **Atualizar à mão** uma instalação que você já tem (ou vir da 0.1.28, que não se atualizava): extraia **dentro** da pasta do Sherex, substituindo tudo. |
| `SHA256SUMS.txt` | Os hashes dos dois: `Get-FileHash -Algorithm SHA256 .\Sherex-AMD-<versão>-win64.zip` |

O zip já traz o `vodka.exe` compilado deste repositório, o `sherex-launcher.exe`, os shaders da tabela AMD, o Agility SDK 1.621.0
(Microsoft) e o FidelityFX SDK 2.4.0 (AMD); não precisa da VODKA nem de mais nada. Abra o **`sherex-launcher.exe`**: na primeira vez,
aponte a pasta do jogo (a que tem o `game_scarlett_master.exe`), ajuste o que quiser e clique em **Play**. Sem o launcher:
`JOGAR-sem-launcher.cmd "<pasta do jogo>"`.

**Atualizar**: a partir da 1.2.28 o próprio launcher atualiza (painel no pé da barra lateral; automático por padrão). Nenhum dos dois
zips traz configuração: o launcher guarda as dele em `%APPDATA%\app.sherex.amd` (ou `launcher-config.json` ao lado do exe), e save,
F10, cache e logs ficam em `%LOCALAPPDATA%\sherex-amd`. Cada pacote leva um `sherex-files.txt` com a lista dos seus arquivos: ao
atualizar (pelo launcher ou extraindo por cima), o que a versão antiga tinha em `shader-replace-amd-wide\` e `licencas\` e a nova não
tem é apagado, então nunca sobra arquivo de versão velha.

### Publicar uma atualização à mão (mantenedor)

Normalmente o workflow acima faz tudo. À mão, no PC (Windows PowerShell):

```powershell
.\.sherex\merge-upstream.ps1 -From v0.5.2 -To v0.5.3     # 0 = limpo, 2 = conflitos para resolver, 3 = Agility novo
.\.sherex\version.ps1 -Next -VodkaBase 0.5.3              # ou -Version 1.4.28; recusa o que não termina em .28
# grave v0.5.3 em .sherex\upstream.txt, compile (abaixo) com VODKA_BUILD_ID=sherex-amd-<base>-<commit>
.\.sherex\package.ps1 -Version 1.4.28 -VodkaBase 0.5.3 -Runtimes <pasta da versão anterior> -Out <pasta vazia>
```

Crie a release com a **tag igual à versão, sem "v"** e os três arquivos que o `package.ps1` gera. O atualizador baixa o `-win64.zip`
exato da versão e confere o hash.
## Compilar

Precisa de: Rust (o `rust-toolchain.toml` pede o 1.98.1), Visual Studio Build Tools com C++ e o Windows SDK (o `dxc.exe` dele compila
os shaders de substituição; outro `dxc` pode ser apontado em `DXC`). Para o launcher: Node.js, pnpm e o WebView2.

```powershell
# motor
$env:DXC = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\dxc.exe'
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release -p larp

# launcher
cd launcher
pnpm install
pnpm tauri build --no-bundle
```

Sai `target\release\vodka.exe`, `target\shader-replace\` (os shaders da VODKA, não usados) e `target\shader-replace-amd-wide\` (os do
larp AMD para a tabela da AMD), e `launcher\src-tauri\target\release\sherex-launcher.exe`. A CPU precisa de AVX2 (x86-64-v3).

## Arquivos de runtime (não vêm no repositório)

Ao lado do `vodka.exe`:

- `D3D12\D3D12Core.dll` e `D3D12\d3d12SDKLayers.dll`: **Microsoft Direct3D 12 Agility SDK 1.621.0** (pacote NuGet
  `Microsoft.Direct3D.D3D12` 1.621.0, pasta `build/native/bin/x64`). Tem que ser a 1.621: o exe pede essa versão. O launcher baixa
  e confere (página Runtimes).
- `fsr\amd_fidelityfx_loader_dx12.dll`, `fsr\amd_fidelityfx_upscaler_dx12.dll`, `fsr\amd_fidelityfx_framegeneration_dx12.dll`:
  **AMD FidelityFX SDK 2.4.0** (pasta `signedbin`). O launcher também baixa e confere.
- `shader-replace-amd-wide\`: copie o `target\shader-replace-amd-wide\` do build.

## Jogar (compilado do repositório)

Ponha o `sherex-launcher.exe`, o `vodka.exe`, o `shader-replace-amd-wide\` e os runtimes numa pasta **fora** do repositório (o motor
não grava nada dentro da árvore do código) e abra o launcher. O launcher em script da 0.28 continua funcionando direto do checkout
(acha `target\release\vodka.exe` e `target\shader-replace-amd-wide`):

```
JOGAR-Sherex-AMD.cmd
```

Save, cache e log ficam em `%LOCALAPPDATA%\sherex-amd`. **F10** é o menu (resolução, FSR, detalhe; o que muda lá fica salvo), **F9** o
painel de desempenho. Na primeira vez o launcher prepara os shaders antes de abrir o jogo (janela "Preparando shaders"; pode levar
vários minutos); "Cancelar e jogar" abre na hora e o jogo faz o que faltar, com algumas travadas.
Se a placa cair ("device removed"), reinicie o PC antes de abrir de novo. Feche navegador e Discord antes de jogar: numa placa de 8 GB
cada MB conta.

## English

Sherex AMD 1.6.28 is the VODKA 0.5.4 engine (an NVIDIA-only fork of larp) running on AMD cards: VODKA's engine with the larp AMD
channel's shader translator (VODKA's own translator emits compute shaders that crash `amdxc64.dll`), the larp AMD replacement shaders
built for AMD's 2,097,152-descriptor view heap (VODKA loads builds made for 1,000,000, which read the wrong descriptors and hung the GPU
on entering the world), and the larp AMD channel's AMD safeguards in the engine; VODKA's async compute queue is off on AMD unless
`LARP_ASYNC_COMPUTE=1`. New in 1.10.28: the start crash at +0x19f4f58 (STATUS_NO_MEMORY, with free disk space) fixed: the console memory section is committed whole only with 10 GB of commit left after it, else committed as mapped with retries while the pagefile grows; shader preparation runs with the game's environment and the warm manifest ignores the launcher's path/presentation/input variables, so the game passes over what the preparation made; AMD cards under 10 GB default to the RX 6600 configuration (alias pool limit and HIGH residency off, 2500 MB stream budget, send-as-prepared on, the tested F10 values for options the player has not set); a Disable ray tracing option (`LARP_RT=off`); JOGAR-sem-launcher.cmd fixed (CRLF, finds the game folder). New in 1.9.28: VODKA 0.5.5 in the engine (the warm pipeline manifest, so a start after the first skips what is already on disk; game language; hide the pipeline banner; 16:10; `frame_generator = xess` honoured); the shader translator is unchanged (0.5.5's red smoke fix is in VODKA's own translator, `narrow_guarded_selects`, which the larp AMD translator does not have), so prepared shaders and pipelines stay valid; the launcher stays 1.8.28's (VODKA 0.5.5's launcher changes conflict with Sherex's PT/EN and are left for a launcher release). On 8 GB cards: `LARP_ALIAS_OVERLAP_LIMIT` (on since 1.5.28, the water outline fix) takes the alias pool from 512 to 1,330 MB of VRAM; on an RX 6600 that went 1.1-2.3 GB over budget (10-13 fps in mid scenes), where 1.3.28 held 24 / 21 / 19 / 17 fps for 80 minutes; `LARP_ALIAS_OVERLAP_LIMIT=0` and `LARP_RESIDENCY_ALIAS_POOL=0` go back to that memory use (not yet measured on 1.9.28). New in 1.7.28: an update channel (Stable / Test, test releases are GitHub pre-releases) and a version list that installs any release, older ones included; Sherex RDNA, a separate edition for older AMD cards (RX 5000, RX 400/500, Vega) with its own releases (`rdna-<version>`), suggested by the main launcher for those cards but never installed by itself (in test: mesh-shader geometry does not show on those cards yet, no hardware ray tracing); Prepare Shaders also builds the game's own pipelines earlier runs listed (~96,000 shader and draw-state combinations from ~26,000 shaders), so the menu does not compile them again after an update or a new driver; the start crash at +0x19f4f58 (r11 = 0xC0000017) was a memory commit refused while the pagefile grows, now tried again for ~7 s; saves listed as they are found. New in 1.8.28 (test): exclusive fullscreen at the game's resolution so the driver's Radeon Super Resolution can scale it (off by default, `LARP_DISPLAY_MODE=exclusive`). New in 1.6.28: AMD Anti-Lag 2 through AMD's SDK (the driver's wait just before the game reads the input, where NVIDIA Reflex sleeps; on by default, aside while frame generation runs, `LARP_ANTILAG=0` turns it off), the automatic stream budget back as the default (2500 MB held 12/16 GB cards back; configs holding the old default move to automatic once), and a Controller / Mouse & keyboard switch on the Play page. New in 1.5.28: VODKA 0.5.4 (smoother mouse, mirror makeup fix, GPU crash fixes, 8 GB DLSS-G hotfix, 32 GB compile RAM guard); Prepare Shaders reads each game file once on up to four threads, skipping the texture packs (.ttpf, no shaders), caches and other ports' folders, and remembers files without shaders (the scan went from minutes to ~4 s), at normal priority leaving one logical processor free; a Save tab that finds the game's saves on every drive, keeps them in a local library and swaps the current save in two clicks (rewritten in the layout the port reads, so old versions' saves load); and an update check every 10 minutes. New in 1.4.28: shader preparation is a launcher tab instead of a blocking window (its bar also fills while the game files are read; vodka.exe runs below normal priority), the launcher in Portuguese or English (the Windows language, or picked in the rail), the best release for each PC read from `sherex-compat.json` in this repository, per-session logs in `logs\sessoes\` ready to be sent to the developer with no user or PC name once `sherex-compat.json` names a webhook (empty for now: nothing is sent; a rail switch turns it off), the DirectStorage cache kept in RAM too (1.5 GB on 16 GB, 6 GB on 32 GB, always 6 GB left free), and a retry when Windows refuses the game window at start. New in 1.3.28: VODKA 0.5.2; pipeline compilers and kept arena pages sized by system RAM (16 GB: 4 and 64 MB; 24 GB: 6 and 256 MB; 32 GB: 8, the AMD cap, and 256 MB); a smaller mip cache on cards under 7 GB; and a GitHub Actions workflow that follows each VODKA release (three-way merge keeping every AMD change, version bumped keeping the ".28", tests, build, release), opening an issue instead of publishing when a release conflicts. New in 1.2.28: VODKA 0.5.1 (no audio crackle, smooth frame pacing), adaptive streamed-texture detail on cards
under 10 GB (one or two levels coarser only while VRAM stays over target; `LARP_AUTO_TEXTURES=0` turns it off), a "Preparing shaders"
window before Play, and self-update from this repository's releases (button and an on-by-default auto-update switch in the rail;
SHA-256 checked, only program files replaced, files an older version shipped removed, settings/saves/cache kept). Tested on an RX 6600
8 GB. No game files are included. Download `Sherex-AMD-<version>-win64.zip` (new install) or `Sherex-AMD-<version>-update.zip` (extract
into an existing install) from the Releases page; or build with `cargo build --release -p larp` (Rust 1.98.1, MSVC, Windows SDK `dxc`)
and `pnpm tauri build` in `launcher/`.

## Licença e créditos

**GPL-3.0-or-later** (`LICENSE`), como tudo de onde ele vem. Modificado em dezembro de 2026 a partir de:

- **VODKA** 0.5.4 (1.5.28), 0.5.2 (1.3.28 e 1.4.28), 0.5.1 (1.2.28), 0.5.0 (0.1.28) e 0.4.14 (0.28), por **skuza** e quem ela credita (`README-VODKA.md`, `CHANGELOG.md`):
  [skuza-oss/vodka](https://github.com/skuza-oss/vodka). O launcher (`launcher/`) é o da VODKA 0.5.4, modificado.
- **larp** e o canal AMD do **LarpCity** ([larpcity/larp](https://github.com/larpcity/larp)), via [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)
  (`dfb8574`, larp 1.2.3-amd.2): o tradutor de shaders e os shaders de substituição AMD.
- **port-gellhorn**, por **luannzin** ([luannzin/port-gellhorn](https://github.com/luannzin/port-gellhorn)) v0.10.0: o patch sobre o larp.
- **Anti-Lag 2 SDK**, da AMD ([GPUOpen-LibrariesAndSDKs/AntiLag2-SDK](https://github.com/GPUOpen-LibrariesAndSDKs/AntiLag2-SDK), MIT): a
  interface do driver que `crates/larp-gpu/src/antilag.rs` reproduz.
- **VIctory** e todos os projetos que esses créditam.

O código-fonte completo do que este repositório gera é ele mesmo.
