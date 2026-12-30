# Clancy for GTX

**[Português (PT-BR)](#português-pt-br) | [English](#english)**

Fork focado em desempenho do [Clancy (`ka1qux/clancy-larp`)](https://github.com/ka1qux/clancy-larp) (versão **`v3.1.8`**, base upstream `v3.1.7`) com suporte em 1 clique, **VRS Tier 2 Adaptativo por Conteúdo (`RSSetShadingRateImage`)**, **Async Compute Turing sem deadlock**, **resgate inteligente de VRAM pós-load em 3 camadas**, **3 shaders GI rápidos sem Ray Tracing (opcionais)**, **`MEM_WRITE_WATCH`** e **8 proteções extras contra crash do motor** para placas **NVIDIA GeForce GTX série 16 (4 GB e 6 GB)** — mantendo placas de 8 GB+ no comportamento original do projeto.

> **Aviso legal / Disclaimer:** Nenhum arquivo, código ou asset do jogo está incluído neste repositório nem nos releases. Você precisa fornecer a sua própria cópia do jogo de Xbox Series (a pasta que contém `game_scarlett_master.exe`). / *No game files, code, or assets are included in this repository or its releases. You must supply your own copy of the Xbox Series title.*

> **Créditos e Licença (GPL-3.0-or-later):** Baseado em [ka1qux/clancy-larp](https://github.com/ka1qux/clancy-larp) (`v3.1.7`), no motor Clancy Native (`Darner` e colaboradores) e em melhorias de VRAM/estabilidade/qualidade portadas de [RecompDev/Tequila](https://github.com/RecompDev/Tequila) (PRs `#339`, `#347`, `#352`, `#359`, `#370` e `ef01cace`). Todos os avisos e licenças originais estão preservados em [LICENSE](LICENSE), [NOTICE](NOTICE) e [native/NOTICE.md](native/NOTICE.md).

---

## Português (PT-BR)

### Por que este fork existe

O Clancy original bloqueia artificialmente todas as placas GeForce GTX no launcher e calibra o renderizador D3D12 nativo para placas com 8 GB ou mais de VRAM. Porém, as placas **NVIDIA Turing GTX série 16** (GTX 1650 / 1650 SUPER de 4 GB e GTX 1660 / 1660 SUPER / 1660 Ti de 6 GB) possuem suporte de hardware completo a todos os recursos exigidos pelo DirectX 12 (Shader Model 6.6, Mesh Shaders, Resource Binding Tier 3, Tiled Resources Tier 2, Enhanced Barriers, **Variable Rate Shading Tier 2** e **Async Compute**) — faltando apenas Ray Tracing em hardware (DXR), que o motor nativo desativa automaticamente.

O **Clancy for GTX** desbloqueia as GTX Turing direto no launcher, oferece 4 presets de 1 clique (**GTX 4 GB 720p**, **GTX 4 GB 936p Qualidade**, **GTX 4 GB 1080p** e **GTX 6 GB 1080p**) e aplica otimizações inéditas de VRAM, CPU e GPU na `clancy_native.dll` sem exigir recompilação do `render.pack`.

### Novidades da versão `v3.1.8`

#### Fim das travadas de 2 s, fim das fisgadas de 60 s e resgate imediato de VRAM após carregar save
1. **Eliminação do deadlock de 2 s no `with_idle()` com Async Compute (`render/submit.rs`):**
   - Rastreia `Wait` pendente sem `Write` nos `Signals` entre filas gráfica e de compute. Se alguma fila tiver barreira cruzada em voo, `with_idle()` sai imediatamente em **0,001 ms** (zero congelamento!) sem queimar o cooldown e tenta novamente no quadro seguinte.
2. **Resgate inteligente de VRAM + prioridade WDDM em 3 camadas (`render/strayed.rs`, `textures.rs`, `hooks.rs`):**
   - **Sem fisgadas a cada 60 s** quando o jogo está estável (`STEADY_COOLDOWN = 180 s` em 4/6 GB).
   - **Resgate rápido pós-load (~8 s):** nunca desperdiça reclaim na tela de loading; detecta reentrada no mundo após carregar save ou salto brusco de despejo (`+128 MiB`) e promove os novos render targets ativos de volta à GDDR6 em segundos.
   - **Promoção ~3x mais rápida e precisa:** promove para `HIGH` apenas os RTs ativos dos últimos **30 quadros** em 4 GB (`60` em 6 GB), rebaixa intermediários para `NORMAL`, mantém frios/stale em `LOW` e **nunca promove `ray heaps` quando DXR está desligado**.
3. **Compactação mais forte em picos de fragmentação (`render/space.rs`):**
   - Libera até **48 heaps (`96 MiB`)** em uma única passada (cópia `< 0,25 ms` na GDDR6) quando houver fragmentação pesada (`>= 40` heaps pela metade, como logo após carregar um save).
4. **Tudo da `v3.1.7` preservado:**
   - **Turing VRS Tier 2 Adaptativo por Conteúdo (`render/vrs.rs` + `shaders/vrs_classify.hlsl`):** celular, textos 3D, placas, rostos e bordas em `1x1` nativo cristalino; céu/asfalto/paredes lisas em `2x1`/`1x2`/`2x2` (~0,04 ms).
   - **Clancy upstream `v3.1.5` + `v3.1.6` + `v3.1.7` integrado:** snapshots de textura de 4 MiB (`128f7a70`), `MEM_WRITE_WATCH` (`2ab16e27`), detecção de RTs de UI 4K stale (`a76a27fa`), tatuagens/decorações (`45a05dbc`), hotkeys remapeáveis com TrueKeys (`2c8ac9af` + `ed4944e7`) e fix RX 7000 `by_depth` (`656046a1`).
   - **Async Compute Turing nos presets GTX** (`CLANCY_SUBRENDER_WORKERS=5` + `async_compute_enabled = on`).
   - **3 Shaders GI rápidos sem Ray Tracing, opcionais via `CLANCY_GTX_FAST_GI=1` (`render/renewed.rs`, zero rebuild de `render.pack`):** `34fb51b8a0312e82.nort`, `2dc364df5d3278b8.nort` (-58,5%) e `940c2635dc1312f4.nort` (-62,2%), mais fast-FP em volumétricos para NVIDIA.
   - **Portes do Tequila (`PR #339`, `PR #359`, `ef01cace`):** 8 proteções extras contra crash do motor, vetores de movimento sanitizados para FSR/XeSS/DLSS FG e cabos limpos sob upscalers.
   - **4 presets de 1 clique no Launcher:** **GTX 4 GB (720p)**, **GTX 4 GB (936p)** (`1664x936` FSR Qualidade), **GTX 4 GB (1080p)** e **GTX 6 GB (1080p)**.

### Compatibilidade e presets recomendados

| Placa de vídeo | Status / Perfil | Preset recomendado |
|---|---|---|
| **GTX 1650 / 1650 SUPER (4 GB)** | Suportada (`Small4Gb`) | **Fluido:** `1280x720` FSR Qualidade · **Nítido:** `1664x936` FSR Qualidade · **Full HD:** `1920x1080` FSR Desempenho — todos com `FG 2x`, `VRS Adaptativo Tier 2`, `Async Compute ON` |
| **GTX 1660 / 1660 SUPER / 1660 Ti (6 GB)** | Suportada (`Medium6Gb`) | `1920x1080`, `FSR 3.1 Qualidade`, `FSR/XeSS FG 2x`, `Async Compute ON`, `1 nível abaixo`, `Series S`, `30 FPS`, `HDR/RT off` · tesselação de árvores/água ligada (`VRS Adaptativo` opcional) |
| **RTX 20/30/40/50, RX 6000+, Intel Arc** | Suportada (`Standard`) | Comportamento original preservado |
| **GTX 10xx (Pascal) e anteriores** | Não suportada | Limite de hardware (sem Mesh Shaders / Enhanced Barriers) |

- **Processador:** qualquer CPU x86-64 com AVX2 (`x86-64-v3`: Intel 4ª geração+ / AMD Ryzen 1000–9000).
- **Memória:** 16 GB de RAM + arquivo de paginação do Windows de 32 GB ou mais (40 GB+ combinados).

### Como instalar e jogar

#### Opção A: Instalação limpa do zero (ideal para enviar a amigos)
1. Baixe **`Clancy-3.1.8.zip`** em [Releases](https://github.com/Rafael-Lop/Clancy-for-GTX/releases/latest) e extraia em uma pasta limpa no SSD (ex.: `C:\Jogos\Clancy-GTX`).
2. **Obrigatório em placas NVIDIA (uma única vez):** clique com o botão direito em **`nvidia-shader-heap.cmd`** > **Executar como administrador**. Isso aumenta o heap de shaders do driver para 2048 MB e evita crashes `Device Lost (0x887A0005)`.
3. Abra **`Clancy Launcher.exe`**. Na primeira abertura, clique em **Sim** para baixar e verificar o **DirectX 12 Agility SDK** (Microsoft) e o **AMD FSR** (opcional: **Intel XeSS** para XeSS Frame Generation).
4. Em **Início**, selecione a pasta do seu jogo (`game_scarlett_master.exe`), escolha seu preset em **Gráficos** (**Aplicar GTX 4 GB (720p)**, **Aplicar GTX 4 GB (936p)**, **Aplicar GTX 4 GB (1080p)** ou **Aplicar GTX 6 GB (1080p)**) e aperte **JOGAR**.
   - A primeira execução prepara o `render.pack` e compila os shaders uma única vez (10 a 30 minutos). Depois disso, o jogo abre em segundos.

#### Opção B: Atualizar quem já tem Clancy `3.1.x` (mantém shaders e saves)
1. Baixe **`Clancy-for-GTX-3.1.8-Patch.zip`** em [Releases](https://github.com/Rafael-Lop/Clancy-for-GTX/releases/latest).
2. Extraia por cima da sua pasta atual do Clancy (atualiza `Clancy Launcher.exe`, `bin\native\clancy_native.dll`, `nvidia-shader-heap.cmd` e `VERSION`).
3. **Se ainda não fez:** clique com o botão direito em **`nvidia-shader-heap.cmd`** > **Executar como administrador** (uma única vez).
4. Abra **`Clancy Launcher.exe`**, aplique o preset desejado em **Gráficos** e clique em **JOGAR** — seu `render.pack`, pipelines compilados e saves são preservados!

### Variáveis avançadas (Clancy for GTX `v3.1.8`)
- `CLANCY_GTX_VRS=off|adaptive|performance|2x1|2x2` — controla o Hardware VRS Tier 2/1 (também disponível na interface do launcher).
- `CLANCY_SUBRENDER_WORKERS=5` — mantém 5 threads de gravação para ativar Async Compute (configurado automaticamente pelo toggle do launcher).
- `CLANCY_GTX_FAST_GI=1` — **opcional, desligado por padrão.** Ativa os 3 shaders GI rápidos (`34fb51b8`, `2dc364df`, `940c2635`), que zeram o GI difuso e causam tetos pretos e luz estourada/plana em áreas cobertas. Sem essa variável, os shaders GI completos do pack rodam.
- `CLANCY_GTX_SKIP_DEAD_RT=0` — mantém os 4 passes de sombra RT distantes mesmo sem DXR.
- `CLANCY_WRITE_WATCH=0` — desativa `MEM_WRITE_WATCH` nos dados persistentes de quadro.
- `CLANCY_NATIVE_GAME_GUARDS=0` — desativa as 8 proteções extras contra crash do motor.
- `CLANCY_SPACE_DIRECT_TAIL=0` — restaura a cópia RAM->RAM da cauda do frame heap sem ReBAR.
- `CLANCY_SPACE_COMPACT=0` — desativa a compactação ao vivo de heaps fragmentados em 4/6 GB.
- `CLANCY_GTX_RELEASE_STALE_RT=0` — desativa a liberação física de render targets sobrescritos.
- `CLANCY_DSTORAGE_CACHE_GB=6` — limita o cache de texturas no SSD (útil para SSDs com pouco espaço).

---

## English

### Why this fork exists

Upstream Clancy blocks all GeForce GTX GPUs in the launcher and tunes its native D3D12 renderer for cards with 8 GB+ of VRAM. However, **NVIDIA Turing GTX 16-series cards** (GTX 1650 / 1650 SUPER 4 GB and GTX 1660 / 1660 SUPER / 1660 Ti 6 GB) support every required hardware DirectX 12 feature (Shader Model 6.6, Mesh Shaders, Resource Binding Tier 3, Tiled Resources Tier 2, Enhanced Barriers, **Variable Rate Shading Tier 2**, and **Async Compute**) — they only lack hardware ray tracing (DXR), which the native engine disables automatically.

**Clancy for GTX** unlocks Turing GTX GPUs in the launcher, provides 4 one-click presets (**GTX 4 GB 720p**, **GTX 4 GB 936p Quality**, **GTX 4 GB 1080p**, and **GTX 6 GB 1080p**), and delivers original GPU, CPU, and VRAM optimizations in `clancy_native.dll` with zero `render.pack` rebuilds — while keeping 8 GB+ cards on untouched upstream behavior.

### What is new in `v3.1.8`

1. **Zero 2-second Async Compute `with_idle()` deadlocks (`render/submit.rs`):**
   - Tracks pending unsatisfied cross-queue/CPU `Wait` fences in `Signals`. If any queue is waiting on a signal not yet submitted, `with_idle()` bails in **0.001 ms** without burning cooldown and retries cleanly on the next frame.
2. **Smart post-save-load VRAM rescue & 3-tier WDDM residency (`render/strayed.rs`, `textures.rs`, `hooks.rs`):**
   - **No more 60-second hitches** during steady gameplay (`180 s` steady cooldown on 4/6 GB cards).
   - **Fast save-load & eviction-spike rescue (`8 s`):** never wastes a reclaim pass on loading screens; detects world re-entry after loading a save or `+128 MiB` eviction jumps and immediately promotes newly active scene render targets back into GDDR6.
   - **~3x faster, tighter promotion:** marks only truly active per-frame RTs (`<= 30` frames on 4 GB / `<= 60` on 6 GB) as `HIGH`, warm RTs as `NORMAL`, cold/stale RTs as `LOW`, and **skips unused `ray heaps` when DXR is off**.
3. **Stronger sparse heap compaction on heavy fragmentation (`render/space.rs`):**
   - Compacts up to **48 heaps (`96 MiB`)** in one pass (`< 0.25 ms` on GDDR6) when `>= 40` half-empty heaps accumulate (such as right after loading a save).
4. **Includes everything from `v3.1.7`:**
   - Content-Adaptive Hardware **VRS Tier 2** (`RSSetShadingRateImage`, crisp `1x1` phone & text), full upstream Clancy `v3.1.5`–`v3.1.7` (`4 MiB` snapshots, `MEM_WRITE_WATCH`, stale 4K UI RT detection, TrueKeys remappable hotkeys, tattoo fix), Turing **Async Compute**, **3 fast no-RT GI shaders**, Tequila crash guards / sanitized FG motion vectors / clean cables, and 4 one-click Launcher presets.

### Install and play

#### Option A: Fresh install
1. Download **`Clancy-3.1.8.zip`** from [Releases](https://github.com/Rafael-Lop/Clancy-for-GTX/releases/latest) and extract to a clean SSD folder (e.g. `C:\Games\Clancy-GTX`).
2. **NVIDIA required step (once):** Right-click **`nvidia-shader-heap.cmd`** > **Run as administrator** (raises the driver shader heap to 2048 MB and prevents `Device Lost 0x887A0005`).
3. Open **`Clancy Launcher.exe`**, allow DirectX 12 Agility SDK + AMD FSR (+ optional Intel XeSS) download, select your game folder (`game_scarlett_master.exe`), choose your preset in **Graphics**, and press **PLAY**.

#### Option B: Upgrade an existing Clancy `3.1.x` install (keeps shaders and saves)
1. Download **`Clancy-for-GTX-3.1.8-Patch.zip`** from [Releases](https://github.com/Rafael-Lop/Clancy-for-GTX/releases/latest).
2. Extract directly over your Clancy folder, run **`nvidia-shader-heap.cmd`** as Administrator once if you haven't yet, and click **PLAY** — your `render.pack`, compiled pipelines, and saves are preserved.

### Building from source

Requires Rust (`1.98.1`, see `rust-toolchain.toml`) and MSVC build tools on Windows:

```powershell
# Build Clancy Launcher (Fat LTO)
cargo build --release -p clancy-launcher

# Build clancy_native.dll + clancy-native.exe (Fat LTO + AVX2 / x86-64-v3)
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --manifest-path native/Cargo.toml --release -p clancy-native
```

### License

Licensed under **GPL-3.0-or-later**, matching upstream [ka1qux/clancy-larp](https://github.com/ka1qux/clancy-larp). See [LICENSE](LICENSE) and [NOTICE](NOTICE).
