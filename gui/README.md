# Ferris Morse

Aplicativo desktop para codificar texto em Morse e decodificar mensagens Morse. A interface nativa usa `egui`/`eframe`; as regras de conversão ficam no crate Rust local `codec`.

## Funcionalidades

- Conversão nos dois sentidos: texto para Morse e Morse para texto.
- Campo de entrada com contador de caracteres e saída somente para leitura.
- Copiar o resultado, trocar entrada e saída ou limpar os campos.
- Tabela com letras, números, pontuação e um conjunto limitado de letras acentuadas.

## Requisitos

- Rust estável e Cargo, com suporte à edição 2024.
- Bibliotecas de sistema necessárias pelo `eframe` para compilar e executar uma janela nativa. Os pacotes necessários dependem da distribuição Linux.
- Para gerar o executável Windows a partir do Linux: `rustup` e MinGW-w64 com `x86_64-w64-mingw32-gcc` disponível no `PATH`.

## Executar

Execute a partir da pasta raiz do projeto:

```bash
cargo run --manifest-path gui/Cargo.toml
```

Ou entre em `gui/` e rode `cargo run`. O primeiro build baixa as dependências Rust declaradas no manifesto.

## Como usar

1. Escolha **TEXTO > MORSE** ou **MORSE > TEXTO**.
2. Digite ou cole o conteúdo no campo de entrada.
3. Selecione **CONVERTER** para gerar a saída.
4. Selecione **COPIAR** para enviar a saída à área de transferência.
5. Selecione **TROCAR** para inverter a direção e mover os conteúdos entre os campos.
6. Selecione **LIMPAR** para esvaziar os dois campos.

## Formato e caracteres

Na codificação, as letras são convertidas para maiúsculas. Cada símbolo Morse é separado por espaço e espaços entre palavras são representados por `/`. Na decodificação pela interface, informe um símbolo por token, separado por espaços, e use `/` como separador de palavras.

A tabela atual suporta A–Z, os números 0–9, pontuação selecionada e `Á`, `Ä`, `É`, `Ñ`, `Ö`, `Ü` e `Ç`. Não é uma tabela completa de todos os alfabetos ou sinais Morse. Caracteres sem correspondência e símbolos Morse desconhecidos são ignorados. O crate `codec` não interpreta `/` como espaço ao decodificar; esse tratamento de palavras é feito pela GUI.

Exemplos:

```text
Texto:  SOS
Morse:  ... --- ...

Morse:  .... .. / .... . .-.. .-.. ---
Texto:  HI HELLO
```

## Testes

Os crates têm manifests próprios. Na raiz, execute os testes da interface e do codificador separadamente:

```bash
cargo test --manifest-path gui/Cargo.toml
cargo test --manifest-path codec/Cargo.toml
```

## Compilar executáveis

O script de release cria os diretórios de saída e copia o executável compilado para `dist/`. Essa pasta é ignorada pelo Git; gere os binários localmente antes de anexá-los como assets de um GitHub Release:

```bash
./build-release.sh
```

O resultado Linux fica em `dist/linux/ferris-morse`. Também é possível compilar sem copiar o artefato:

```bash
cargo build --release --manifest-path gui/Cargo.toml
```

Para compilar para Windows em Linux, instale o target e o linker MinGW-w64 exigidos pelo script:

```bash
./build-release.sh --windows
```

O executável Windows fica em `dist/windows/ferris-morse.exe`. Para tentar gerar ambos os alvos, use `./build-release.sh --all`; essa opção compila Linux primeiro e falha caso o linker Windows não esteja instalado. O cross-build configurado é `x86_64-pc-windows-gnu`.

Artefatos já disponíveis, quando presentes, podem ser iniciados diretamente: `./dist/linux/ferris-morse` no Linux ou `dist\windows\ferris-morse.exe` no PowerShell. Os binários são específicos do sistema e da arquitetura para os quais foram compilados.

## Estrutura do projeto

```text
.
├── build-release.sh       Script para compilar e copiar os executáveis
├── codec/                 Biblioteca de tabela e conversão Morse
│   ├── src/
│   └── tests/
├── gui/                   Aplicativo desktop e testes da interface
│   ├── src/
│   └── Cargo.toml
└── dist/                  Executáveis de distribuição
    ├── linux/
    └── windows/
```

`gui` consome `codec` como dependência local via `../codec`. Como cada crate tem seu próprio `Cargo.toml`, os comandos de build, teste e formatação indicam explicitamente o manifesto correspondente.