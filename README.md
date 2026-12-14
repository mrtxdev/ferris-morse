<p align="center">
  <img src="assets/ferris-morse-logo.png" alt="Mascote Ferris Morse" width="300">
</p>

<h1 align="center">Ferris Morse v0.1.0</h1>

<p align="center">
  Um conversor desktop simples e direto para transformar texto em código Morse — e Morse em texto.
</p>

<p align="center">
  <a href="https://github.com/mrtxdev/ferris-morse/releases/tag/V0.1.0">Baixar Ferris Morse v0.1.0</a>
</p>

## Downloads

Baixe o executável correspondente ao seu sistema na página do release:

| Sistema | Arquivo |
| --- | --- |
| Linux | [`ferris-morse-linux`](https://github.com/mrtxdev/ferris-morse/releases/download/V0.1.0/ferris-morse-linux) |
| Windows 64-bit | [`ferris-morse-windows.exe`](https://github.com/mrtxdev/ferris-morse/releases/download/V0.1.0/ferris-morse-windows.exe) |

No Linux, depois de baixar, permita a execução e inicie o aplicativo:

```bash
chmod +x ./ferris-morse-linux
./ferris-morse-linux
```

No Windows, abra `ferris-morse-windows.exe`. Os executáveis são específicos para cada sistema operacional; o binário Windows é compilado para `x86_64-pc-windows-gnu`.

## O que o aplicativo faz

- Converte mensagens de texto para Morse e decodifica Morse para texto.
- Permite alternar a direção da conversão, copiar o resultado e limpar os campos.
- Mostra a contagem de caracteres da entrada.
- Funciona como aplicativo desktop nativo, com interface feita em Rust usando `egui` e `eframe`.

## Como usar

1. Abra o Ferris Morse.
2. Selecione **TEXTO > MORSE** ou **MORSE > TEXTO**.
3. Digite ou cole o conteúdo no campo de entrada.
4. Clique em **CONVERTER**.
5. Use **COPIAR** para copiar o resultado, **TROCAR** para inverter os campos e a direção, ou **LIMPAR** para começar de novo.

### Exemplos

| Texto | Código Morse |
| --- | --- |
| `SOS` | `... --- ...` |
| `HI HELLO` | `.... .. / .... . .-.. .-.. ---` |

Para decodificar, informe os símbolos separados por espaços. Use `/` para separar palavras:

```text
.... .. / .... . .-.. .-.. ---  →  HI HELLO
```

## Caracteres suportados

A tabela inclui:

- Letras de `A` a `Z`.
- Números de `0` a `9`.
- Letras `Á`, `Ä`, `É`, `Ñ`, `Ö`, `Ü` e `Ç`.
- Pontuação: `. , ? ' ! / ( ) & : ; = + - _ " $ @`.

Na codificação, o texto é convertido para maiúsculas e espaços entre palavras viram `/`. Caracteres sem correspondência e símbolos Morse desconhecidos são ignorados. A tabela é limitada e não cobre todos os caracteres ou convenções Morse.

## Executar a partir do código-fonte

### Requisitos

- Rust estável e Cargo, com suporte à edição Rust 2024.
- No Linux, as bibliotecas de sistema necessárias para abrir janelas nativas com `eframe`; os pacotes específicos dependem da distribuição.

Clone o repositório e inicie a interface:

```bash
git clone https://github.com/mrtxdev/ferris-morse.git
cd ferris-morse
cargo run --manifest-path gui/Cargo.toml
```

O primeiro build baixa as dependências declaradas no projeto.

## Testes

Execute os testes dos crates separadamente:

```bash
cargo test --manifest-path gui/Cargo.toml
cargo test --manifest-path codec/Cargo.toml
```

## Compilar executáveis

O script compila a GUI em modo release e grava os arquivos em `dist/`:

```bash
./build-release.sh
```

Para compilar também a versão Windows a partir do Linux, use:

```bash
./build-release.sh --windows
```

Essa compilação cruzada requer o target Rust `x86_64-pc-windows-gnu` e o MinGW-w64, com `x86_64-w64-mingw32-gcc` disponível no `PATH`. `--all` também compila para Linux e Windows.

Os binários gerados localmente ficam em:

```text
dist/
├── linux/ferris-morse-linux
└── windows/ferris-morse-windows.exe
```

`dist/` é ignorada pelo Git; os executáveis distribuídos aos usuários são anexados ao [release Ferris Morse v0.1.0](https://github.com/mrtxdev/ferris-morse/releases/tag/V0.1.0).

## Estrutura do projeto

```text
.
├── assets/
│   └── ferris-morse-logo.png
├── build-release.sh
├── codec/       # Tabela e lógica de conversão Morse
└── gui/         # Aplicativo desktop e interface
```

A GUI usa `codec` como dependência local. A interface trata `/` como separador de palavras durante a decodificação.
