# Paridade com o original

"1:1" aqui não é impressão: é medido. O código do Mayk (submódulo `parity/original`, no commit da
v4.0.2) roda **sem nenhuma alteração** dentro de um Electron de mentira, com câmeras, monitores e
relógio falsos. O [`rust-anything`](https://github.com/erkamyaman/rust-anything) grava tudo o que ele
faz e repete os mesmos cenários no port.

| O que roda | O que é comparado |
| --- | --- |
| Processo principal inteiro (`src/main`) | cada movimento da janela, menu, atalho, mensagem e gravação da config, na ordem |
| Renderer inteiro (`src/renderer`, com React de verdade) | cada câmera aberta, texto, `transform`, variável CSS e cursor, depois de cada evento |
| `electron-store` + `lodash.merge` | os bytes do `config.json` depois de abrir o app |

```sh
git submodule update --init
cd parity
npm ci --ignore-scripts
npm install --global rust-anything@5.2.0
npm run record    # grava o original
npm run compare   # compara e passa pelo gate
npm run fuzz      # sorteia cenários novos
```

O CI faz isso a cada push.

## Manias que ficaram

São comportamentos do original que parecem estranhos e foram mantidos de propósito:

- A imagem começa espelhada com `flipHorizontal: false`, e sem espelho com `true`.
- Ao abrir, o app mostra "carregando" por cerca de um segundo: a primeira tentativa só pede a
  permissão, e a câmera abre na seguinte.
- `r` volta o zoom para `1`, não para o valor de `zoom` da config.
- Trocar de tamanho leva a janela para onde ela estava duas trocas atrás.
- O atalho global de tamanho não atualiza o item marcado no menu.
- Plugar ou desplugar qualquer dispositivo volta para a câmera padrão.
- Uma câmera que reconecta volta com o zoom e a posição iniciais.
- `shapes` com menos itens que o padrão é completado com as formas padrão.

## O que é diferente

- **As preferências têm uma janela.** No original, `Settings` abre o `config.json` no editor. Aqui abre
  uma janela que salva nesse mesmo arquivo e tem um botão para abri-lo. O que é salvo por ela vale na
  hora; editar o arquivo à mão continua reiniciando o app.
- **A versão é a do port**, que começou em 1.0.0. Na comparação, o original recebe esse mesmo número.
- **Sem Electron.** A página roda na webview do próprio sistema (WebKit no macOS e no Linux, WebView2
  no Windows), então pequenas diferenças de renderização entre motores são possíveis.
- Arrastar a janela é feito pela página, porque `-webkit-app-region` só existe no Electron. Por isso o
  duplo clique funciona na janela toda.
- As câmeras deixadas para trás são fechadas na hora; o original espera o coletor de lixo.
- Atalhos com teclas que o Tauri não conhece (teclas de mídia, por exemplo) são ignorados com um aviso
  no terminal.
- No Windows e no Linux, o menu mostra o nome do monitor em vez do número interno do Electron.
