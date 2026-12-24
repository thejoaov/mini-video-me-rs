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
- ⚙️ Tudo configurável em um arquivo JSON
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

Quando houver uma versão publicada, os instaladores ficam em
[Releases](https://github.com/thejoaov/mini-video-me-rs/releases). Para compilar você mesmo, você precisa do [Rust](https://rustup.rs) e dos
[pré-requisitos do Tauri](https://tauri.app/start/prerequisites/) para o seu sistema.

```sh
git clone https://github.com/thejoaov/mini-video-me-rs.git
cd mini-video-me-rs
rustup target add wasm32-unknown-unknown
cargo install tauri-cli --version "^2" --locked

cd crates/app
cargo tauri build
```

O instalador fica em `target/release/bundle`. Na primeira vez, o sistema pede permissão para usar a
câmera.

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

Abra o menu do ícone na bandeja e clique em `Settings`. O app reinicia sozinho quando você salva.

- **Borda:** em `themeOverrides`, `"borderWidth": "0"` remove a borda e `"10px"` a deixa mais grossa.
- **Formas:** cada item de `shapes` é um valor de
  [`clip-path`](https://developer.mozilla.org/pt-BR/docs/Web/CSS/clip-path). O
  [Clippy](https://bennettfeely.com/clippy/) ajuda a desenhar.
- **Tamanho:** `screen.initial` e `screen.large`.
- **Temas e idiomas:** adicione os seus em `customThemes` e `customLanguages`.

`Reset Settings`, no mesmo menu, volta tudo ao padrão.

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
instaladores dos três sistemas e só então cria a tag e a release:

```sh
gh workflow run release.yml                      # 4.0.2 → 4.0.3
gh workflow run release.yml -f increment=minor   # 4.0.2 → 4.1.0
gh workflow run release.yml -f dry_run=true      # só gera os instaladores, sem publicar
```

Para escolher o número, envie a tag: `git tag v5.0.0 && git push origin v5.0.0`.

## Licença

[MIT](LICENSE), a mesma do original, © Mayk Brito. O port é de
[João Victor](https://github.com/thejoaov).
