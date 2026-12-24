<p align="center">
  <img src="crates/app/icons/icon.png" width="140" alt="Ícone do Mini Video Me" />
</p>

<h1 align="center">Mini Video Me RS</h1>

<p align="center">
  O <a href="https://github.com/maykbrito/mini-video-me">Mini Video Me</a> do Mayk Brito, portado 1:1 para Rust. Sem Electron.
</p>

<p align="center">
  <a href="https://github.com/thejoaov/mini-video-me-rs/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/thejoaov/mini-video-me-rs/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="./LICENSE"><img alt="Licença MIT" src="https://img.shields.io/badge/license-MIT-1C1E26?labelColor=1C1E26&color=FF79C6" /></a>
</p>

<p align="center">
  <img src=".github/preview.png" width="220" alt="A janela redonda do app, com a borda em degradê do tema padrão" />
</p>

## 💜 Obrigado, Mayk

Este repositório é uma inspiração, e ela tem nome: **[Mayk Brito](https://github.com/maykbrito)**.

Admiro muito o Mayk e o trabalho dele. Ele é uma das minhas inspirações pessoais, e tenho uma profunda
gratidão a ele. O Mini Video Me é criação dele: a ideia, o design, os temas, os atalhos e o ícone. O que
fiz aqui foi reescrever em Rust uma ferramenta que admiro, com todo o cuidado para que ela continuasse
sendo a mesma.

Se você gostou, passe primeiro no [projeto original](https://github.com/maykbrito/mini-video-me) e deixe
uma ⭐️ lá.

## O que é

Uma janelinha com a sua webcam, sempre por cima de tudo (até de apps em tela cheia), para usar em
gravações, aulas e lives.

- 👨‍🚀 Atalhos de teclado, inclusive globais
- ⚙️ Uma janela de preferências, que salva em um arquivo JSON
- 💅 12 temas, mais os seus
- 🔷 Qualquer forma que o `clip-path` do CSS desenhe
- 🌎 Português, inglês, espanhol e o idioma que você quiser adicionar

|  | Original | Este port |
| --- | --- | --- |
| Base | Electron 18 | [Tauri 2](https://tauri.app), com a webview do próprio sistema |
| Linguagem | TypeScript + React | Rust, inclusive a página (WebAssembly) |
| Tamanho do app no macOS | 191 MB | 7,9 MB |

## É 1:1 mesmo?

O código original roda, sem alterações, lado a lado com o port, e o
[`rust-anything`](https://github.com/erkamyaman/rust-anything) compara tudo o que os dois fazem: mais de
2 mil cenários gravados e outros milhares sorteados. Nenhuma diferença foi aceita. Como isso funciona, as
manias que mantive e o pouco que muda estão em [docs/PARITY.md](docs/PARITY.md).

O port usa o mesmo `config.json` do original, então suas preferências continuam valendo.

Ele foi testado de ponta a ponta no macOS. No Windows e no Linux o CI compila e testa a lógica, mas ainda
não usei o app no dia a dia. No Linux, a câmera depende de o WebKitGTK da sua distribuição ter sido
compilado com suporte a ela.

## Instalação

No macOS, com o [Homebrew](https://brew.sh):

```sh
brew install --cask thejoaov/tap/mini-video-me-rs
```

No Windows e no Linux, baixe o instalador em
[Releases](https://github.com/thejoaov/mini-video-me-rs/releases/latest). O ZIP para macOS também está lá,
assinado e notarizado pela Apple.

Na primeira vez, o sistema pede permissão para usar a câmera.

### Compilar

Você precisa do [Rust](https://rustup.rs) e dos
[pré-requisitos do Tauri](https://tauri.app/start/prerequisites/) para o seu sistema.

```sh
git clone https://github.com/thejoaov/mini-video-me-rs.git
cd mini-video-me-rs
rustup target add wasm32-unknown-unknown
cargo install tauri-cli --version "^2" --locked

cd crates/app
cargo tauri build
```

O app fica em `target/release/bundle`.

## Atalhos

| macOS | Linux / Windows | O que faz | Precisa de foco |
| --- | --- | --- | --- |
| <kbd>=</kbd> / <kbd>-</kbd> | <kbd>=</kbd> / <kbd>-</kbd> | Aproxima / afasta | Sim |
| <kbd>/</kbd> | <kbd>/</kbd> | Espelha a imagem | Sim |
| <kbd>o</kbd> | <kbd>o</kbd> | Troca a forma | Sim |
| <kbd>r</kbd> | <kbd>r</kbd> | Volta o zoom para 1 | Sim |
| <kbd>Backspace</kbd> | <kbd>Backspace</kbd> | Troca de câmera | Sim |
| <kbd>Espaço</kbd> | <kbd>Espaço</kbd> | Troca o tamanho (pequena / grande) | Sim |
| <kbd>⌘</kbd> <kbd>,</kbd> | <kbd>Ctrl</kbd> <kbd>,</kbd> | Abre as preferências | Sim |
| Setas | Setas | Ajusta a posição da imagem | Sim |
| <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>⌥</kbd> + setas | <kbd>Shift</kbd> <kbd>Alt</kbd> + setas | Leva a janela para outro canto da tela | Não |
| <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>⌥</kbd> <kbd>1</kbd> | <kbd>Shift</kbd> <kbd>Alt</kbd> <kbd>1</kbd> | Troca o tamanho | Não |
| <kbd>⌘</kbd> <kbd>⇧</kbd> <kbd>⌥</kbd> <kbd>2</kbd> | <kbd>Shift</kbd> <kbd>Alt</kbd> <kbd>2</kbd> | Mostra / esconde a janela | Não |

Para mover a janela, arraste. Dois cliques trocam o tamanho.

## Preferências

<p align="center">
  <img src=".github/settings.png" width="420" alt="A janela de preferências, com os temas para escolher" />
</p>

Clique em `Preferências` no menu do ícone, ou aperte <kbd>⌘</kbd> <kbd>,</kbd>. Dá para mudar idioma,
tema, borda, tamanhos, formas, câmera e atalhos, e o que você salva vale na hora.

- **Borda:** `0` remove a borda e `10px` a deixa mais grossa.
- **Formas:** cada uma é um valor de
  [`clip-path`](https://developer.mozilla.org/pt-BR/docs/Web/CSS/clip-path). O
  [Clippy](https://bennettfeely.com/clippy/) ajuda a desenhar.
- **Meus temas:** crie os seus, com qualquer cor ou degradê do CSS.

Tudo fica em um `config.json`, que o botão `Abrir JSON` mostra. Editar o arquivo à mão também funciona, e
é por ele que se adicionam idiomas, em `customLanguages`. `Resetar tudo` volta ao padrão.

## Por dentro

| Pasta | O que tem |
| --- | --- |
| `crates/core` | Todas as decisões do app, sem janela nem câmera: é o que se compara com o original |
| `crates/ui` | A página, em Rust compilado para WebAssembly |
| `crates/app` | O app Tauri: janela, bandeja, atalhos globais e o arquivo de preferências |
| `parity` | O original (submódulo) e o que é preciso para compará-lo com o port |

```sh
cargo xtask ui                        # compila a página
cargo run --package mini-video-me-rs  # abre o app
cargo test                            # testa o core
```

Com `MINI_VIDEO_ME_CONFIG=/caminho/config.json` o app usa outro arquivo de preferências, bom para
testar sem mexer no seu.

### Publicar uma versão

O workflow [Release](.github/workflows/release.yml) soma um à última tag, roda o CI, gera os
instaladores, assina e notariza o app para macOS e só então cria a tag, a release e atualiza o
[tap do Homebrew](https://github.com/thejoaov/homebrew-tap):

```sh
gh workflow run release.yml                      # 1.0.0 → 1.0.1
gh workflow run release.yml -f increment=minor   # 1.0.0 → 1.1.0
gh workflow run release.yml -f dry_run=true      # só gera os instaladores, sem assinar nem publicar
```

Para escolher o número, envie a tag: `git tag v2.0.0 && git push origin v2.0.0`.

As credenciais ficam no ambiente `release` do repositório:

| Tipo | Nome | O que é |
| --- | --- | --- |
| Segredo | `APPLE_CERTIFICATE` | O certificado Developer ID Application (`.p12`) em Base64 |
| Segredo | `APPLE_CERTIFICATE_PASSWORD` | A senha do `.p12` |
| Segredo | `APPLE_API_KEY_P8` | O conteúdo da chave `.p8` do App Store Connect |
| Segredo | `PAT` | Um token do GitHub que possa escrever em `homebrew-tap` |
| Variável | `APPLE_SIGNING_IDENTITY` | O nome completo do certificado |
| Variável | `APPLE_API_ISSUER` | O Issuer ID da chave |
| Variável | `APPLE_API_KEY` | O ID da chave |

## Licença

[MIT](LICENSE), a mesma do original, © Mayk Brito. O port é de
[João Victor](https://github.com/thejoaov).
