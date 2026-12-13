//! Sherex AMD: the settings menu over the game (F10) in Portuguese, where the player's language
//! is. The menu asks here for its own text ([`t`]), for the options' names and what they do (by
//! their key, [`SETTINGS`]), for the values it shows ([`value`]), for when a change takes effect
//! ([`when`]), for the bindings' names ([`control`]) and for the status lines other modules give
//! ([`status`]); what has no Portuguese here is shown in English. `settings.ini`, `bindings.ini`
//! and the log stay in English.
//!
//! The language: `LARP_MENU_LANG` (`pt` or `en`; the launcher passes the one it shows), else the
//! game's (`LARP_GAME_LANGUAGE`), else Windows' display language. The overlay's font has the
//! accented letters Portuguese needs (`larp_gpu::overlay`'s `font`).

use std::sync::OnceLock;

use larp_game::settings::{Setting, When};

/// Whether the menu speaks Portuguese.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let var = |name: &str| {
            std::env::var(name)
                .ok()
                .map(|value| value.trim().to_ascii_lowercase())
                .filter(|value| !value.is_empty() && !matches!(value.as_str(), "auto" | "default" | "system"))
        };
        let on = match var("LARP_MENU_LANG").or_else(|| var("LARP_GAME_LANGUAGE")) {
            Some(lang) => lang.starts_with("pt"),
            None => windows_portuguese(),
        };
        tracing::info!("settings menu: in {}", if on { "Portuguese" } else { "English" });
        on
    })
}

/// Whether Windows' display language is Portuguese.
#[cfg(windows)]
fn windows_portuguese() -> bool {
    const LANG_PORTUGUESE: u16 = 0x16;
    // SAFETY: takes nothing; gives the user's display language.
    let lang = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    lang & 0x3FF == LANG_PORTUGUESE
}

#[cfg(not(windows))]
fn windows_portuguese() -> bool {
    false
}

/// `en`, or `pt` while the menu speaks Portuguese.
pub fn t<'a>(en: &'a str, pt: &'a str) -> &'a str {
    if on() { pt } else { en }
}

/// An option's name and what it does, in the menu's language.
pub fn setting(def: &Setting) -> (&'static str, &'static str) {
    if on()
        && let Some(&(_, label, about)) = SETTINGS.iter().find(|(key, ..)| *key == def.key)
    {
        return (label, about);
    }
    (def.label, def.about)
}

/// A binding's name and what it does (`mnk::CONTROLS`, by its key), in the menu's language.
pub fn control(key: &str, label: &'static str, about: &'static str) -> (&'static str, &'static str) {
    if on()
        && let Some(&(_, label, about)) = CONTROLS.iter().find(|(k, ..)| *k == key)
    {
        return (label, about);
    }
    (label, about)
}

/// A value as the menu shows it: a choice's text, `default (…)`, `title (…)`, a control's.
pub fn value(text: &str) -> String {
    if on() { value_pt(text) } else { text.to_owned() }
}

fn value_pt(text: &str) -> String {
    if let Some(inner) = text.strip_prefix("default (").and_then(|rest| rest.strip_suffix(')')) {
        return format!("padrão ({})", word(inner));
    }
    if let Some(inner) = text.strip_prefix("title (").and_then(|rest| rest.strip_suffix(')')) {
        return format!("do jogo ({})", word(inner));
    }
    word(text).to_owned()
}

fn word(text: &str) -> &str {
    VALUES.iter().find(|(en, _)| *en == text).map_or(text, |(_, pt)| pt)
}

/// When a change takes effect, as the line under the option says it (`file::when`).
pub fn when(when: When) -> String {
    if !on() {
        return super::file::when(when);
    }
    match when {
        When::Now => "Vale na hora.".to_owned(),
        When::Reset => "Vale na hora: o jogo refaz os recursos do renderizador.".to_owned(),
        When::Start(why) => {
            let why = REASONS.iter().find(|(en, _)| *en == why).map_or(why, |(_, pt)| pt);
            format!("Vale no próximo início ({why}).")
        }
    }
}

/// A status line another module gives (`super::ours_status`), in the menu's language: whole, or
/// sentence by sentence, as [`STATUS`] has it; what it has not stays as it is.
pub fn status(text: &str) -> String {
    if on() { status_pt(text) } else { text.to_owned() }
}

fn status_pt(text: &str) -> String {
    let text = text.trim();
    if let Some(said) = STATUS.iter().find_map(|(en, pt)| fill(en, pt, text)) {
        return said;
    }
    sentences(text)
        .into_iter()
        .map(|sentence| STATUS.iter().find_map(|(en, pt)| fill(en, pt, sentence)).unwrap_or_else(|| sentence.to_owned()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `text`'s sentences: each up to a `. ` (with its period).
fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(". ") {
        out.push(&rest[..=at]);
        rest = rest[at + 2..].trim_start();
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// `text` as `en` has it (`{}` for what varies; a `{}` takes one character at least), in `pt`'s
/// words with what varied in its `{}`, in the same order.
fn fill(en: &str, pt: &str, text: &str) -> Option<String> {
    let parts: Vec<&str> = en.split("{}").collect();
    let mut rest = text.strip_prefix(parts[0])?;
    if parts.len() == 1 {
        return rest.is_empty().then(|| pt.to_owned());
    }
    let mut caught = Vec::with_capacity(parts.len() - 1);
    for (i, part) in parts.iter().enumerate().skip(1) {
        let at = if i + 1 == parts.len() {
            if part.is_empty() { rest.len() } else { rest.strip_suffix(part)?.len() }
        } else {
            rest.find(part)?
        };
        if at == 0 {
            return None;
        }
        caught.push(&rest[..at]);
        rest = &rest[at + part.len()..];
    }
    let mut out = String::with_capacity(pt.len() + 16);
    let mut pieces = pt.split("{}");
    out.push_str(pieces.next().unwrap_or_default());
    for (piece, value) in pieces.zip(caught) {
        out.push_str(value);
        out.push_str(piece);
    }
    Some(out)
}

/// The values the menu shows: the choices' texts, the layer's defaults', the controls'.
const VALUES: &[(&str, &str)] = &[
    ("off", "desligado"),
    ("on", "ligado"),
    ("default", "padrão"),
    ("title", "do jogo"),
    ("low", "baixo"),
    ("medium", "médio"),
    ("high", "alto"),
    ("native", "nativo"),
    ("ultra quality", "ultra qualidade"),
    ("quality", "qualidade"),
    ("balanced", "equilibrado"),
    ("performance", "desempenho"),
    ("ultra performance", "ultra desempenho"),
    ("windowed", "janela"),
    ("borderless", "sem bordas"),
    ("full", "completo"),
    ("1 level down", "1 nível abaixo"),
    ("2 levels down", "2 níveis abaixo"),
    ("DLSS where the card has it, else FSR", "DLSS ou FSR"),
    ("auto (1.5s)", "auto (1,5 s)"),
    ("keys", "teclas"),
    ("tap", "toque"),
    ("hold", "segurar"),
    ("holda", "segurar A"),
    ("click", "clique"),
    ("(off)", "(desligado)"),
    ("(unbound)", "(sem tecla)"),
    ("none", "nenhuma"),
];

/// Why a change waits for the next start (`When::Start`).
const REASONS: &[(&str, &str)] = &[
    (
        "the title makes its window and back buffers at this size once, at start",
        "o jogo cria a janela e os buffers nesse tamanho uma vez, no início",
    ),
    (
        "a crash was reported after changing reflections during play",
        "um travamento foi relatado ao mudar os reflexos durante o jogo",
    ),
    ("the title queries HDR capability once at startup", "o jogo consulta o HDR uma vez, no início"),
    ("the title's code is patched for it once, before it runs", "o código do jogo é ajustado para isso uma vez, antes de rodar"),
    ("the title's shaders are translated with it once, at start", "os shaders do jogo são traduzidos com isso uma vez, no início"),
    (
        "no hook of the condition of the settings manager's update",
        "sem hook da atualização do gerenciador de configurações do jogo",
    ),
    (
        "none of DLSS, FSR and XeSS is there, or no hook of the title's frame reset",
        "sem DLSS, FSR ou XeSS, ou sem hook do reset de quadro do jogo",
    ),
];

/// The status lines' sentences (`super::ours_status`), the more particular first.
const STATUS: &[(&str, &str)] = &[
    ("Not there: {}.", "Indisponível: {}."),
    ("{} not there: {}.", "{} indisponível: {}."),
    ("Waits for the title's frame reset.", "Espera o reset de quadro do jogo."),
    ("Taken at the next start.", "Vale no próximo início."),
    ("DLSS answers.", "O DLSS responde."),
    ("FSR answers.", "O FSR responde."),
    ("FSR {} answers.", "O FSR {} responde."),
    ("XeSS answers.", "O XeSS responde."),
    ("XeSS {} answers.", "O XeSS {} responde."),
    ("Needs the layer's upscaler (DLSS or FSR) on.", "Precisa do upscaler do Sherex (DLSS ou FSR) ligado."),
    ("{}: taken at the title's next present.", "{}: vale no próximo quadro do jogo."),
    (
        "DLSS generates {} to each frame ({}x); Streamline shows and paces them.",
        "O DLSS gera {} para cada quadro ({}x); o Streamline mostra e cadencia.",
    ),
    ("FSR generates {} to each frame ({}x), by {}.", "O FSR gera {} para cada quadro ({}x), pela versão {}."),
    ("Its most is {}x.", "O máximo dele é {}x."),
    (
        "Intel XeSS {} {}x generates (chosen at startup){}; these entries count in a run without it.",
        "O Intel XeSS {} gera {}x (escolhido no início){}; estas opções valem numa sessão sem ele.",
    ),
    (
        "Intel XeSS frame generation is on (chosen at startup){}, waiting for the upscaler's frames; these entries count in a run without it.",
        "A geração de quadros Intel XeSS está ligada (escolhida no início){}, esperando os quadros do upscaler; estas opções valem numa sessão sem ele.",
    ),
    ("Active: HDR10 (paper white {} nits).", "Ativo: HDR10 (branco de papel {} nits)."),
    (
        "Requested, but Windows HDR is off on this display (running SDR).",
        "Pedido, mas o HDR do Windows está desligado neste monitor (rodando em SDR).",
    ),
    ("now: borderless fullscreen", "agora: tela cheia sem bordas"),
    ("now: windowed", "agora: em janela"),
    ("Paused while XeSS frame generation uses Intel XeLL.", "Pausado enquanto a geração de quadros XeSS usa o Intel XeLL."),
    ("Given to the driver at the title's next frame.", "Passado ao driver no próximo quadro do jogo."),
    ("The driver refused the mode.", "O driver recusou o modo."),
    (
        "Unavailable (NGX SuperSamplingDenoising missing; check bin/dlss/nvngx_dlssd.dll).",
        "Indisponível (falta o NGX SuperSamplingDenoising; confira bin/dlss/nvngx_dlssd.dll).",
    ),
    ("Fell back to DLSS SR after driver refusals.", "Voltou ao DLSS SR depois de recusas do driver."),
    ("Off (DLSS Super Resolution active).", "Desligado (DLSS Super Resolution ativo)."),
    ("Active ({} upscalings, {} SR fallbacks).", "Ativo ({} upscales, {} voltas ao SR)."),
    ("On (waiting for G-buffer pass).", "Ligado (esperando o passo do G-buffer)."),
    ("Off (DLSS filter: {}).", "Desligado (filtro do DLSS: {})."),
    ("{} on DLSS's picture ({}).", "{} na imagem do DLSS ({})."),
    ("{} on DLSS's picture.", "{} na imagem do DLSS."),
    ("FSR's own sharpening (RCAS).", "A nitidez do próprio FSR (RCAS)."),
    ("The title's own upscaler is not sharpened.", "O upscaler do próprio jogo não recebe nitidez."),
    ("{} failed: {}.", "{} falhou: {}."),
    (
        "not in effect: the title's band choice is not the layer's on this build",
        "sem efeito: nesta versão do jogo a escolha de nível não é a do Sherex",
    ),
    ("Crowd density hooks are unavailable for this build.", "Os hooks de densidade de pedestres não existem nesta versão do jogo."),
    ("Traffic density hooks are unavailable for this build.", "Os hooks de densidade de trânsito não existem nesta versão do jogo."),
];

/// The bindings (`mnk::CONTROLS`), by key: name (31 characters at most) and what it does.
const CONTROLS: &[(&str, &str, &str)] = &[
    ("MoveUp", "Andar / Acelerar (LS cima)", "Anda para frente a pé; acelera nos veículos com KeyboardDriving=1."),
    ("MoveDown", "Voltar / Frear (LS baixo)", "Anda para trás a pé; freia e dá ré nos veículos com KeyboardDriving=1."),
    ("MoveLeft", "Esquerda / Virar à esquerda", "Analógico esquerdo para a esquerda."),
    ("MoveRight", "Direita / Virar à direita", "Analógico esquerdo para a direita."),
    (
        "Sprint",
        "Correr automático (opcional)",
        "Tecla opcional só para correr enquanto anda (usa o SprintMode: tap/holda/click/hold). Padrão nenhuma, já que A = Shift, Enter.",
    ),
    ("RT", "Atirar / Gatilho direito", "Gatilho direito (atira a pé, acelera nas aeronaves)."),
    ("LT", "Mirar / Gatilho esquerdo", "Gatilho esquerdo (mira a pé, desacelera nas aeronaves)."),
    ("A", "Correr / Confirmar (A)", "Botão A do Xbox: correr, nadar mais rápido, confirmar nos menus (Shift + Enter por padrão)."),
    ("B", "Recarregar / Cancelar (B)", "Botão B do Xbox (recarregar, cancelar/voltar)."),
    (
        "X",
        "Pular / Corpo a corpo (X)",
        "Botão X do Xbox (pular, escalar, pulo do barco, Auto Drive, câmera 1/2/3 segurando baixo, troca de arma no drive-by).",
    ),
    ("Y", "Entrar / Sair do veículo (Y)", "Botão Y do Xbox."),
    ("LB", "Roda de armas / Kit (LB)", "Botão LB do Xbox."),
    ("RB", "Cobertura / Tiro do carro (RB)", "Botão RB do Xbox."),
    ("LS", "Agachar / Buzina (LS)", "Clique do analógico esquerdo (agacha a pé, buzina nos veículos, trem de pouso nas aeronaves)."),
    ("RS", "Olhar para trás (RS)", "Clique do analógico direito."),
    ("Focus", "Foco / Especial (LS+RS)", "Aperta LS + RS juntos com um botão só."),
    ("Menu", "Pausa / Menu (Start)", "Abre o menu de pausa."),
    ("View", "Câmera / Mapa (View)", "Troca a distância da câmera ou abre o mapa nas aeronaves."),
    ("DpadUp", "D-Pad cima (celular)", "D-Pad cima / celular."),
    ("DpadDown", "D-Pad baixo", "D-Pad baixo / navegação rápida."),
    ("DpadLeft", "D-Pad esquerda", "D-Pad esquerda / menu do veículo."),
    ("DpadRight", "D-Pad direita / Interagir", "D-Pad direita / interação / menu do parceiro."),
    (
        "Handbrake",
        "Freio de mão (A)",
        "Freio de mão dos veículos terrestres com KeyboardDriving=1 (os barcos mantêm Espaço=X para pular).",
    ),
    (
        "AircraftYawLeft",
        "Aeronave: guinada esq. (X)",
        "Guinada à esquerda nas aeronaves com KeyboardDriving=1 (Espaço aciona RB quando Q é a guinada).",
    ),
    ("AircraftYawRight", "Aeronave: guinada dir. (B)", "Guinada à direita nas aeronaves com KeyboardDriving=1 (padrão E; Delete desliga)."),
    (
        "Headlights",
        "Faróis do veículo (nativo)",
        "Liga e desliga os faróis nativos do PC nos carros sem abaixar (precisa de NativeActions=1).",
    ),
    (
        "QuickThrow",
        "Arremesso rápido / Detonar",
        "Arremesso rápido nativo do PC ao mirar, e detonar explosivos (precisa de NativeActions=1).",
    ),
    (
        "SwitchShoulder",
        "Trocar ombro (mirando)",
        "Troca o ombro da câmera ao mirar a pé, sem pular (precisa de NativeActions=1).",
    ),
    ("Dive", "Mergulhar (nativo)", "Tecla nativa do PC para mergulhar ao nadar (precisa de NativeActions=1)."),
    (
        "VehicleAim",
        "Mira no drive-by",
        "Mira nativa do PC no drive-by de carro ou barco, sem frear nem abrir a roda de armas (precisa de NativeActions=1).",
    ),
    (
        "RightStickMouse",
        "Mouse -> Analógico direito",
        "Segure com NativeAim=1 para um analógico direito firme de 360 graus com o mouse (ligação direta, fechaduras, pesca).",
    ),
    (
        "LookUp",
        "Analógico dir. cima (minigame)",
        "Analógico direito para cima pelo teclado (ligação direta, fechaduras; devolve W/S ao analógico esquerdo nos veículos).",
    ),
    ("LookDown", "Analógico dir. baixo (minigame)", "Analógico direito para baixo pelo teclado (ligação direta, fechaduras)."),
    ("LookLeft", "Analógico dir. esq. (minigame)", "Analógico direito para a esquerda pelo teclado (ligação direta, fechaduras)."),
    ("LookRight", "Analógico dir. dir. (minigame)", "Analógico direito para a direita pelo teclado (ligação direta, fechaduras)."),
];

/// The options (`larp_game::settings::SETTINGS`), by key: name (31 characters at most) and what it
/// does (four of the menu's rows at most). Made from the launcher's Portuguese for the same texts
/// (`launcher/src/i18n-pairs.json`), with shorter names where the menu has less room.
const SETTINGS: &[(&str, &str, &str)] = &[
    ("resolution", "Resolução", "Tamanho de saída em que o jogo renderiza: a janela, os back buffers e os alvos dimensionados pela saída (o tamanho de render é uma fração dele)."),
    ("display_mode", "Modo de janela", "Sem bordas: preenche todo o monitor com Direct Flip e Alt+Tab instantâneo (padrão). Janela: janela móvel comum com moldura. Alt+Enter alterna durante o jogo."),
    ("hdr", "HDR10", "Saída HDR10 (BT.2020 PQ). Precisa do HDR do Windows ligado no monitor; senão volta para SDR sem problemas."),
    ("frame_rate", "Limite de FPS", "Quadros por segundo que o jogo busca: o intervalo de quadro que ele pede e o menor passo do relógio do jogo."),
    ("upscaler", "Upscaler", "O que faz o upscale da imagem: NVIDIA DLSS ou AMD FSR (FSR 4 nas placas AMD que têm, senão FSR 3.1), no lugar do próprio do jogo, que renderiza a dois terços do tamanho de saída (desligado)."),
    ("upscaler_mode", "Modo do upscaler", "Tamanho de render com DLSS ou FSR, cada lado como parte do da saída: nativo 1.0 (DLAA no DLSS, Native AA no FSR; só Series X, usa mais VRAM), ultra qualidade 0.77, qualidade 0.667, equilibrado 0.58, desempenho 0.5, ultra desempenho 0.333."),
    ("upscaler_sharpening", "Nitidez do upscaler", "Força da nitidez da imagem com upscale (desligado até 1.0): usa AMD RCAS ou CAS no DLSS, o RCAS do próprio FSR no FSR, nenhuma com o upscaler do jogo."),
    ("upscaler_sharpener", "Nitidez do DLSS", "Filtro de nitidez usado com DLSS: AMD RCAS (anti-ringing + redução de ruído, padrão) ou AMD CAS (microcontraste adaptativo). Muda na hora."),
    ("ray_reconstruction", "Ray Reconstruction", "Usa o DLSS para remover ruído de reflexos e sombras com ray tracing. Requer nvngx_dlssd.dll. Os filtros espaciais do jogo são configurados no início."),
    ("frame_generation", "Geração de quadros", "Quadros gerados entre os do jogo: um, dois ou três para cada (2x a 4x; o FSR faz 2x, 3x e 4x com quadros que o Sherex cria dos vetores de movimento; o XeSS faz 2x em NVIDIA/AMD e até 4x na Intel Arc). Precisa de upscale DLSS, FSR ou XeSS."),
    ("frame_generator", "Gerador de quadros", "O que gera os quadros entre os do jogo: DLSS (NVIDIA RTX 40/50), AMD FSR (2x em qualquer placa; 3x e 4x com quadros que o Sherex cria) ou Intel XeSS (2x em NVIDIA/AMD, 2x a 4x na Intel Arc; libxess_fg.dll e libxell.dll na pasta xess; vale ao reiniciar)."),
    ("reflex", "NVIDIA Reflex", "O driver inicia o tick de jogo de cada quadro o mais tarde que a placa aguenta, então o que o controle faz aparece antes. Boost também mantém a placa no clock máximo. Placas NVIDIA."),
    ("texture_detail", "Detalhe das texturas", "Texturas transmitidas um ou dois níveis mais grosseiras do que o jogo pede, em qualquer distância: cada nível a menos tira cerca de três quartos da memória das texturas mais próximas na placa. Para placas cuja memória enche (a linha VRAM do painel, F9)."),
    ("depth_of_field", "Profundidade de campo", "Experimental. Desligado: sem desfoque de profundidade de campo, tudo fica em foco."),
    ("first_person", "Visão em primeira pessoa", "Muda para a visão do personagem a pé e dirigindo. F7 também alterna. Só na build 1.0.2.1 do jogo."),
    ("vignette", "Vinheta", "Experimental. Desligado: os cantos da imagem não escurecem (o passe final fica um pouco mais lento)."),
    ("aim_vignette", "Vinheta de mira e velocidade", "Experimental, só na versão 1.0.2.1 do jogo. Desligado: sem a vinheta escura ao mirar ou correr; a exposição também fica como está."),
    ("dark_edges", "Bordas escuras da tela", "Experimental, parcial: se aparecerem blocos quadrados, ligue de novo. Desligado: topo, base e laterais não escurecem."),
    ("heat_haze", "Distorção de calor", "Experimental. Desligado: pula a distorção de calor, mantendo céu e atmosfera intactos."),
    ("draw_scale", "Escala da distância de desenho", "Ajusta as distâncias de detalhe de objetos e grama e aumenta o descarte de objetos pequenos abaixo de 100% para cortar draw calls da CPU na hora."),
    ("crowd_density", "Densidade de pedestres", "Ajusta na hora a densidade de pedestres e cenários (0% a 150%) para cortar a carga de IA e desenho na CPU (1.0.2.1)."),
    ("traffic_density", "Densidade de tráfego", "Ajusta na hora a densidade de veículos na rua e estacionados (0% a 150%) para cortar a carga de simulação e desenho na CPU (1.0.2.1)."),
    ("scaling_mode", "Escala de render (do jogo)", "O tamanho de render do próprio jogo como parte do da saída; com upscale DLSS ou FSR vale o tamanho deles."),
    ("taa", "Anti-aliasing temporal", "O anti-aliasing temporal do jogo: 0 desliga, acima de 0 liga (1 é o padrão do jogo)."),
    ("motion_blur", "Desfoque de movimento", "O desfoque de movimento do jogo."),
    ("motion_blur_limit", "Limite do desfoque de movimento", "Desfoque mais longo, o limite do comprimento do desfoque de movimento (o padrão do jogo é 16)."),
    ("motion_blur_scale", "Escala do desfoque de movimento", "Força do desfoque de movimento, um fator sobre o comprimento (o padrão do jogo é 1)."),
    ("gamma", "Gama", "O gama da imagem, 2.4 no padrão do jogo de 15 (gama x 0.0533 + 1.6)."),
    ("sync_interval", "Intervalo de sync", "Atualizações da tela por quadro; só define a taxa de quadros com o limite de FPS em 0."),
    ("desired_fps", "Taxa de quadros desejada", "Uma taxa de quadros que o jogo guarda junto do limite; não foi encontrado nada que leia esse valor."),
    ("directional_shadow_quality", "Qualidade das sombras do sol", "Qualidade das sombras do sol."),
    ("global_illumination_quality", "Qualidade da iluminação global", "Qualidade da iluminação global."),
    ("graphics_quality_preset", "Predefinição gráfica", "O número da predefinição gráfica do jogo; não foi encontrado nada que leia esse valor."),
    ("lighting_quality", "Qualidade da iluminação", "Qualidade da iluminação."),
    ("local_shadow_quality", "Qualidade das sombras locais", "Qualidade das sombras das luzes locais."),
    ("mirror_quality", "Qualidade dos espelhos", "Qualidade dos reflexos nos espelhos."),
    ("particle_quality", "Qualidade das partículas", "Qualidade das partículas."),
    ("reflection_quality", "Qualidade dos reflexos", "Qualidade dos reflexos."),
    ("subsurface_scatter_quality", "Dispersão subsuperficial", "Qualidade da dispersão subsuperficial (pele e afins)."),
    ("tessellation", "Tesselação", "Nível de tesselação."),
    ("texture_quality", "Qualidade das texturas", "Qualidade das texturas; não foi encontrado nada que leia esse valor."),
    ("volumetrics_quality", "Qualidade dos volumétricos", "Qualidade dos efeitos volumétricos (neblina, feixes de luz)."),
    ("water_quality", "Qualidade da água", "Qualidade da água."),
    ("async_compute_enabled", "Computação assíncrona", "Deixa o jogo rodar trabalho na fila de computação assíncrona."),
    ("alpha_transmission", "Luz por superfícies finas", "Qualidade da luz através de superfícies finas (folhas, tecido)."),
    ("bvh_quality", "Qualidade das estruturas RT", "Qualidade das estruturas de ray tracing."),
    ("damage_models_enabled", "Modelos de dano", "Modelos de dano de veículos e objetos."),
    ("decal_quality", "Qualidade dos decalques", "Qualidade dos decalques."),
    ("decoration_resolution_shift", "Redução texturas de decoração", "Resolução das texturas de decoração, como redução em potências de dois."),
    ("deepsurface_quality", "Qualidade superfícies profundas", "Qualidade das superfícies profundas (neve, lama, areia que se deforma)."),
    ("directional_screen_space_shadow_quality", "Sombras do sol em screen-space", "Qualidade das sombras do sol em screen-space."),
    ("fur_display_quality", "Qualidade da pelagem", "Qualidade da pelagem."),
    ("grass_lod", "Distância de detalhe da grama", "Escala da distância de detalhe da grama."),
    ("hair_gpu_memory_budget", "Orçamento de memória do cabelo", "Orçamento de memória do cabelo na placa."),
    ("hair_simulation_quality", "Qualidade simulação de cabelo", "Qualidade da simulação de cabelo."),
    ("lod_scale", "Distância detalhe dos objetos", "Escala da distância de detalhe dos objetos."),
    ("tex_lod_scale_global", "Distância de texturas, todas", "Escala da distância de detalhe das texturas, todas as texturas."),
    ("tex_lod_scale_mat_high", "Dist. texturas, mat. alto", "Escala da distância de detalhe das texturas, materiais de alto detalhe."),
    ("tex_lod_scale_mat_med", "Dist. texturas, mat. médio", "Escala da distância de detalhe das texturas, materiais de detalhe médio."),
    ("tex_lod_scale_mat_low", "Dist. texturas, mat. baixo", "Escala da distância de detalhe das texturas, materiais de baixo detalhe."),
    ("tex_lod_scale_buildings", "Distância de texturas, prédios", "Escala da distância de detalhe das texturas, prédios."),
    ("tex_lod_scale_objects", "Distância de texturas, objetos", "Escala da distância de detalhe das texturas, objetos."),
    ("tex_lod_scale_hd", "Dist. texturas, modelos HD", "Escala da distância de detalhe das texturas, modelos de alto detalhe."),
    ("tex_lod_scale_orphan_hd", "Dist. texturas, HD avulsos", "Escala da distância de detalhe das texturas, modelos de alto detalhe sem modelo pai."),
    ("tex_lod_scale_lod", "Dist. texturas, distantes", "Escala da distância de detalhe das texturas, modelos distantes."),
    ("tex_lod_scale_slod1", "Distância de texturas, longe 1", "Escala da distância de detalhe das texturas, modelos afastados, nível 1."),
    ("tex_lod_scale_slod2", "Distância de texturas, longe 2", "Escala da distância de detalhe das texturas, modelos afastados, nível 2."),
    ("tex_lod_scale_slod3", "Distância de texturas, longe 3", "Escala da distância de detalhe das texturas, modelos afastados, nível 3."),
    ("tex_lod_scale_slod4", "Distância de texturas, longe 4", "Escala da distância de detalhe das texturas, modelos afastados, nível 4."),
    ("small_cull_threshold", "Descarte de objetos pequenos", "Tamanho abaixo do qual objetos pequenos não são desenhados."),
    ("max_tex_upgrades_per_frame", "Melhorias de textura por quadro", "Máximo de melhorias de detalhe de textura que o streaming faz por quadro."),
    ("texture_streaming_quality", "Qualidade streaming texturas", "Qualidade do streaming de texturas."),
    ("lens_flares_screen_res_div_exponent", "Redução resolução lens flare", "Resolução do lens flare, como divisão da tela em potências de dois."),
    ("ped_max_texture_quality", "Limite de textura das pessoas", "Qualidade máxima de textura das pessoas."),
    ("ped_prop_max_texture_quality", "Textura máx. acessórios pessoas", "Qualidade máxima de textura dos acessórios das pessoas."),
    ("pom_quality", "Qualidade oclusão paralaxe", "Qualidade do mapeamento de oclusão por paralaxe."),
    ("rt_directional_shadows", "Sombras do sol com ray tracing", "Sombras do sol com ray tracing."),
    ("rt_local_shadows", "Sombras locais com ray tracing", "Sombras das luzes locais com ray tracing."),
    ("rt_lod_light_shadows", "Luzes distantes com ray tracing", "Sombras das luzes distantes com ray tracing."),
    ("rt_dynamic_shadows", "Sombras móveis com ray tracing", "Sombras de objetos em movimento com ray tracing."),
    ("shadow_alpha_shadow_quality", "Sombras de transparências", "Qualidade das sombras de superfícies transparentes."),
    ("shadow_alpha_tinted_shadows", "Sombras transp. coloridas", "Sombras coloridas de superfícies transparentes."),
    ("shadow_grass_shadows", "Sombras da grama", "Qualidade das sombras da grama."),
    ("shadow_long_shadows", "Sombras longas", "Sombras longas."),
    ("shadow_particle_shadows", "Sombras de partículas", "Sombras das partículas."),
    ("shadow_soft_shadows", "Sombras suaves", "Sombras suaves."),
    ("sharpen_intensity", "Força da nitidez (avanç.)", "Uma segunda força de nitidez, da parte avançada; não foi encontrado nada que leia esse valor."),
    ("ssro_sample_count", "Amostras em screen-space", "Amostras dos reflexos e da oclusão em screen-space."),
    ("transfer_queues_enabled", "Filas de transferência", "Deixa o jogo usar as filas de transferência."),
    ("tree_quality", "Qualidade das árvores", "Qualidade das árvores."),
    ("tree_tessellation_enabled", "Tesselação das árvores", "Tesselação das árvores."),
    ("imposter_quality", "Qualidade dos impostores", "Qualidade dos impostores (substitutos planos de objetos distantes)."),
    ("vehicle_lod_bias", "Viés de detalhe dos veículos", "Viés de detalhe dos veículos."),
    ("vehicle_max_texture_quality", "Limite de textura dos veículos", "Qualidade máxima de textura dos veículos."),
    ("vehicle_hd_count", "Veículos em alto detalhe", "Veículos em alto detalhe ao mesmo tempo."),
    ("volumetrics_lighting_quality", "Iluminação volumétrica", "Qualidade da iluminação dos efeitos volumétricos."),
    ("volumetrics_raymarch_resolution_unclamped", "Volumétricos em resolução total", "Ray marching dos efeitos volumétricos em resolução sem limite."),
    ("water_lighting_quality", "Qualidade da iluminação da água", "Qualidade da iluminação da água."),
    ("water_reflection_res_x", "Largura do reflexo da água", "Largura do reflexo da água."),
    ("water_reflection_res_y", "Altura do reflexo da água", "Altura do reflexo da água."),
    ("water_reflection_ssr", "Reflexo em screen-space na água", "Reflexos em screen-space na água."),
    ("water_simulation_quality", "Qualidade da simulação da água", "Qualidade da simulação da água."),
    ("water_surface_wave_sim_quality", "Simulação de ondas da água", "Qualidade da simulação de ondas na superfície da água."),
    ("water_tessellation_quality", "Tesselação da água", "Tesselação da água."),
    ("weapon_max_texture_quality", "Limite de textura das armas", "Qualidade máxima de textura das armas."),
    ("world_height_shadow_quality", "Sombras do mapa de altura", "Qualidade das sombras do mapa de altura do mundo."),
    ("map_msaa", "Multisampling do mapa", "Multisampling do mapa."),
    ("vrs_enabled", "Sombreamento de taxa variável", "Sombreamento de taxa variável."),
    ("timecycle_quality", "Qualidade da hora do dia", "Qualidade dos efeitos de hora do dia."),
    ("manual_mip_bias", "Viés de nível de textura", "Viés de nível de textura definido à mão (abaixo de 0 mais nítido, acima de 0 mais borrado)."),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The characters the overlay's font draws besides printable ASCII.
    const ACCENTED: &str = "áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇºª°·";

    fn drawn(text: &str) -> bool {
        text.chars().all(|c| (' '..='~').contains(&c) || ACCENTED.contains(c))
    }

    fn rows(text: &str) -> usize {
        // As `super::super::menu`'s wrap: words, 74 characters a row.
        let mut rows = 1;
        let mut line = 0;
        for word in text.split_whitespace() {
            let n = word.chars().count();
            if line > 0 && line + 1 + n > 74 {
                rows += 1;
                line = n;
            } else {
                line += if line > 0 { 1 + n } else { n };
            }
        }
        rows
    }

    #[test]
    fn every_option_and_binding_fits_the_menu() {
        for (key, label, about) in SETTINGS {
            assert!(larp_game::settings::SETTINGS.iter().any(|s| s.key == *key), "{key}: no such option");
            assert!(label.chars().count() < 32, "{key}: {label}");
            assert!(rows(about) <= 4, "{key}: {about}");
            assert!(drawn(label) && drawn(about), "{key}: a character the font has not");
        }
        for (key, label, about) in CONTROLS {
            assert!(crate::modules::gameinput::mnk::CONTROLS.iter().any(|c| c.key == *key), "{key}: no such binding");
            assert!(label.chars().count() < 32, "{key}: {label}");
            assert!(rows(about) <= 2, "{key}: {about}");
            assert!(drawn(label) && drawn(about), "{key}: a character the font has not");
        }
        for (_, pt) in VALUES.iter().chain(REASONS).chain(STATUS) {
            assert!(drawn(pt), "{pt}");
        }
    }

    /// Every reason an option waits for the next start has its Portuguese.
    #[test]
    fn every_reason_to_wait_is_put_in_portuguese() {
        for def in larp_game::settings::SETTINGS {
            if let When::Start(why) = def.when {
                assert!(REASONS.iter().any(|(en, _)| *en == why), "{}: {why}", def.key);
            }
        }
    }

    #[test]
    fn values_are_put_in_portuguese() {
        assert_eq!(value_pt("off"), "desligado");
        assert_eq!(value_pt("default (DLSS where the card has it, else FSR)"), "padrão (DLSS ou FSR)");
        assert_eq!(value_pt("default (performance)"), "padrão (desempenho)");
        assert_eq!(value_pt("title (0.5)"), "do jogo (0.5)");
        assert_eq!(value_pt("1920x1080"), "1920x1080");
    }

    #[test]
    fn status_lines_are_put_in_portuguese() {
        assert_eq!(status_pt("FSR 3.1.6 answers."), "O FSR 3.1.6 responde.");
        assert_eq!(status_pt("FSR answers. Taken at the next start."), "O FSR responde. Vale no próximo início.");
        assert_eq!(
            status_pt("FSR generates 1 to each frame (2x), by 3.1.6."),
            "O FSR gera 1 para cada quadro (2x), pela versão 3.1.6."
        );
        assert_eq!(status_pt("Not there: no DLL."), "Indisponível: no DLL.");
        assert_eq!(status_pt("XeSS not there: libxess.dll did not load."), "XeSS indisponível: libxess.dll did not load.");
        assert_eq!(status_pt("now: windowed"), "agora: em janela");
        assert_eq!(status_pt("Something new."), "Something new.");
        assert_eq!(status_pt(""), "");
    }

    #[test]
    fn a_pattern_takes_what_varies() {
        assert_eq!(fill("{} on DLSS's picture ({}).", "{} na imagem do DLSS ({}).", "RCAS on DLSS's picture (SDR)."), Some("RCAS na imagem do DLSS (SDR).".to_owned()));
        assert_eq!(fill("FSR answers.", "O FSR responde.", "FSR answers. More."), None);
        assert_eq!(fill("FSR {} answers.", "O FSR {} responde.", "FSR answers."), None);
        assert_eq!(fill("Its most is {}x.", "O máximo dele é {}x.", "Its most is x."), None);
    }
}
