<a id="readme-top"></a>

[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![Release][release-shield]][release-url]
[![License][license-shield]][license-url]

<br />
<div align="center">
  <a href="https://github.com/Nadizin/XCompactor">
    <img src="assets/logo.png" alt="Logo XCompactor" width="80" height="80">
  </a>

  <h3 align="center">XCompactor</h3>

  <p align="center">
    Compactador universal para vídeos, imagens, áudios, PDFs, documentos e arquivos, com versões para Windows, Linux e Android.
    <br />
    <a href="https://github.com/Nadizin/XCompactor/releases"><strong>Baixar releases »</strong></a>
    <br />
    <br />
    <a href="https://github.com/Nadizin/XCompactor/issues/new?labels=bug">Reportar Bug</a>
    &middot;
    <a href="https://github.com/Nadizin/XCompactor/issues/new?labels=enhancement">Sugerir Funcionalidade</a>
  </p>
</div>

<details>
  <summary>Índice</summary>
  <ol>
    <li>
      <a href="#sobre-o-projeto">Sobre o Projeto</a>
      <ul>
        <li><a href="#feito-com">Feito Com</a></li>
      </ul>
    </li>
    <li>
      <a href="#comecando">Começando</a>
      <ul>
        <li><a href="#pre-requisitos">Pré-requisitos</a></li>
        <li><a href="#instalacao">Instalação</a></li>
      </ul>
    </li>
    <li><a href="#uso">Uso</a></li>
    <li><a href="#estrutura-do-projeto">Estrutura do Projeto</a></li>
    <li><a href="#licenca">Licença</a></li>
    <li><a href="#contato">Contato</a></li>
  </ol>
</details>

## Sobre o Projeto

[![XCompactor Desktop][product-screenshot]](https://github.com/Nadizin/XCompactor)

<p align="center">
  <img src="images/screenshot-mobile.png" alt="XCompactor Mobile" width="260">
</p>

O XCompactor junta em um único aplicativo a compressão de arquivos de mídia e documentos que normalmente exige várias ferramentas separadas. Todo o aplicativo — motor de compressão e interface — foi escrito em Rust puro. A interface nativa usa `egui`/`eframe`, sem Electron, sem Tauri, sem WebView, sem HTML/CSS/JavaScript e sem Node.js. O motor de processamento roda em paralelo para lidar com filas grandes sem travar a interface.

Na prática, ele cobre compressão sem perda, visualmente intacta, equilibrada, alta e agressiva. Cada categoria tem controles diretos para quem quer apenas escolher um modo e clicar em compactar, além de um painel de controles avançados para mexer em codec, CRF, resolução, FPS, aceleração de GPU, subsampling, nível de quantização ou algoritmo de empacotamento. O limite máximo de tamanho é um parâmetro global opcional dentro do painel de configuração, sempre visível em todos os formatos (vídeo, imagem, áudio, PDF, documentos e arquivos), com caixa de seleção, campo em MB e atalhos rápidos (8 MB Discord, 10 MB, 16 MB WhatsApp, 25 MB e-mail e 50 MB).

Formatos atendidos pelo motor atual:

- Vídeos em MP4, MKV, WebM, MOV, AVI e GIF com codecs H.264, H.265, AV1, VP9 ou cópia direta de fluxo (remux). Aceita NVENC, AMF, QSV e VAAPI quando disponíveis no FFmpeg do sistema, além de encoding em 2 passagens automático sempre que o limite máximo de tamanho é ativado e o arquivo final ultrapassa esse valor.
- Imagens em PNG (lossless via oxipng e opção Zopfli), PNG-8 quantizado, JPEG progressivo, WebP, AVIF (encoder ravif em Rust), QOI, TIFF, BMP e ICO, com redimensionamento Lanczos3, escala de cinza e remoção de metadados. Com o limite de tamanho ativo, o motor reduz qualidade e dimensões automaticamente até caber no valor definido.
- Áudios em Opus, MP3, AAC, FLAC, OGG Vorbis e WAV com ajuste de bitrate, canais e taxa de amostragem. Com o limite ativo, o bitrate é calculado pela duração do áudio e formatos sem perda passam para Opus quando necessário.
- PDFs com modo sem perda (limpeza de objetos e recompressão de streams Flate) ou modos com recompressão JPEG das imagens internas e redução de resolução, com recompressão progressiva adicional quando o limite de tamanho está ativo.
- Documentos Office e EPUB (DOCX, XLSX, PPTX, ODT, ODS, ODP, EPUB) recomprimindo imagens internas e reempacotando o ZIP, além de minificação de SVG e JSON, com redução progressiva das imagens internas para respeitar o limite de tamanho.
- Arquivos em geral com Zstandard (.zst), 7-Zip (.7z), ZIP (Deflate, BZip2, Zstd ou Store), XZ (.xz), Brotli (.br), Gzip (.gz), BZip2 (.bz2) e variantes TAR, tanto em arquivo individual quanto em pacote único ou extração.

Em janelas estreitas e no celular, a interface nativa muda para navegação inferior (Fila, Modos, Histórico e Ajustes) e mantém o controle de limite de tamanho visível em todos os formatos. O app oferece interface em português e inglês (PT/EN), tema claro e escuro, seletor nativo de arquivos/pastas, arrastar e soltar e abertura da pasta de saída.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

### Feito Com

* [![Rust][Rust-badge]][Rust-url]
* [![egui][egui-badge]][egui-url]
* [![FFmpeg][FFmpeg-badge]][FFmpeg-url]

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Começando

### Pré-requisitos

Para apenas usar os binários prontos, baixe a release correspondente ao seu sistema. Para comprimir vídeos, áudios e WebP com perda no desktop, o programa usa o FFmpeg instalado na máquina (ou um caminho configurado manualmente dentro da aba de Ajustes).

Para compilar a partir do código-fonte:

- Rust (toolchain estável) com Cargo — não há dependência de Node.js, npm, Electron ou Tauri
- No Windows, Build Tools do Visual Studio (MSVC)
- No Linux, bibliotecas de sistema para janela/OpenGL (`libx11-dev`, `libxcb1-dev`, `libxrandr-dev`, `libxi-dev`, `libxcursor-dev`, `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libwayland-dev`, `libgl1-mesa-dev`, `libegl1-mesa-dev`, `pkg-config`)
- Para gerar o APK Android: JDK 17, Android SDK/NDK e `cargo-apk`

### Instalação

Você pode baixar diretamente a versão pronta na página de [Releases](https://github.com/Nadizin/XCompactor/releases):

- Windows (portátil): `XCompactor_2.0.1_x64-portable.exe`
- Linux: `XCompactor_2.0.1_linux-x86_64.tar.gz` (extraia e execute `./xcompactor`)
- Android: `XCompactor_2.0.1_android-universal.apk`

Para rodar em modo de desenvolvimento local (interface nativa Rust):

```sh
git clone https://github.com/Nadizin/XCompactor.git
cd XCompactor
cargo run -p xcompactor-ui
```

Para executar os testes automatizados do motor de compressão em Rust:

```sh
cargo test -p xcompactor-core
```

Para gerar o build de produção:

```sh
cargo build --release -p xcompactor-ui
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Uso

1. Arraste vários arquivos para a janela ou clique em **Adicionar arquivos** (no desktop também há o botão **Pasta**).
2. Escolha um dos presets na faixa superior: Sem perda, Visual intacto, Equilibrado, Alta, Agressivo ou Manual.
3. Ajuste os parâmetros por categoria no painel lateral (ou na aba **Modos** no mobile). Para limitar o tamanho do arquivo, ative a caixa **Limite máximo de tamanho** nesse mesmo painel — ela aparece em todos os formatos, não só em vídeo — e informe o valor em MB ou escolha um dos atalhos rápidos. Para mudar apenas um arquivo específico da fila, clique em **Ajustar** dentro do cartão dele.
4. Clique em **Compactar**. A opção de manter o arquivo original caso o resultado não fique menor vem ativada por padrão quando o formato de saída não muda.
5. Ao terminar, use **Abrir pasta** direto no item concluído.

A interface é 100% nativa em Rust: não exige navegador, servidor de desenvolvimento, Electron ou WebView.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Estrutura do Projeto

```text
├── .github/workflows/release.yml   # Builds automáticos (Windows, Linux e Android)
├── assets/                         # Ícone vetorial SVG, logo PNG e ícone da janela
├── crates/xcompactor-core/         # Motor Rust de compressão e testes de integração
│   ├── src/
│   │   ├── archive_engine.rs       # Zstd, 7z, ZIP, XZ, Brotli, Gzip, BZip2 e extração
│   │   ├── batch.rs                # Fila assíncrona concorrente e cancelamento
│   │   ├── detect.rs               # Classificação por extensão e magic bytes
│   │   ├── document_engine.rs      # Office/EPUB, SVG e JSON
│   │   ├── ffmpeg.rs               # Descoberta de FFmpeg, hardware accel e progresso
│   │   ├── image_engine.rs         # oxipng, PNG-8, JPEG, WebP, AVIF, QOI, TIFF, BMP, ICO
│   │   ├── pdf_engine.rs           # Otimização lossless e recompressão de imagens em PDF
│   │   ├── presets.rs              # Definição dos presets globais
│   │   └── types.rs                # Estruturas e configurações serializáveis
│   └── tests/integration_tests.rs  # Testes com arquivos reais de cada categoria
├── crates/xcompactor-ui/           # Interface nativa 100% Rust com egui/eframe
│   ├── src/
│   │   ├── app.rs                  # Estado da fila, eventos, diálogos nativos e telas
│   │   ├── config_panel.rs         # Controles por categoria + limite máximo de tamanho
│   │   ├── i18n.rs                 # Textos PT-BR/EN, presets e formatação
│   │   ├── theme.rs                # Cores, estilos e temas claro/escuro
│   │   ├── lib.rs                  # Inicialização desktop/Android e ícone
│   │   └── main.rs                 # Binário desktop
└── images/                         # Screenshots desktop e mobile
```

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Licença

Distribuído sob a licença MIT. Consulte o arquivo [`LICENSE`](LICENSE) para os detalhes completos.

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

## Contato

Nadizin - [@Nadizin](https://github.com/Nadizin)

Link do projeto: [https://github.com/Nadizin/XCompactor](https://github.com/Nadizin/XCompactor)

<p align="right">(<a href="#readme-top">voltar ao topo</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[stars-shield]: https://img.shields.io/github/stars/Nadizin/XCompactor.svg?style=for-the-badge
[stars-url]: https://github.com/Nadizin/XCompactor/stargazers
[issues-shield]: https://img.shields.io/github/issues/Nadizin/XCompactor.svg?style=for-the-badge
[issues-url]: https://github.com/Nadizin/XCompactor/issues
[release-shield]: https://img.shields.io/github/v/release/Nadizin/XCompactor.svg?style=for-the-badge
[release-url]: https://github.com/Nadizin/XCompactor/releases
[license-shield]: https://img.shields.io/github/license/Nadizin/XCompactor.svg?style=for-the-badge
[license-url]: https://github.com/Nadizin/XCompactor/blob/main/LICENSE
[product-screenshot]: images/screenshot-desktop.png
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Rust-url]: https://www.rust-lang.org/
[egui-badge]: https://img.shields.io/badge/egui-0F172A?style=for-the-badge&logo=rust&logoColor=white
[egui-url]: https://github.com/emilk/egui
[FFmpeg-badge]: https://img.shields.io/badge/FFmpeg-007808?style=for-the-badge&logo=ffmpeg&logoColor=white
[FFmpeg-url]: https://ffmpeg.org/
