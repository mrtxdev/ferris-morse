mod ui;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;

use codec::morse_codify::MorseCodify;
use eframe::egui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Encode,
    Decode,
}

impl Mode {
    fn input_label(self) -> &'static str {
        match self {
            Self::Encode => "ENTRADA DE TEXTO",
            Self::Decode => "ENTRADA MORSE",
        }
    }

    fn output_label(self) -> &'static str {
        match self {
            Self::Encode => "SAÍDA MORSE",
            Self::Decode => "SAÍDA DE TEXTO",
        }
    }

    fn placeholder(self) -> &'static str {
        match self {
            Self::Encode => "Digite uma mensagem...",
            Self::Decode => "Digite pontos e traços separados por espaços...",
        }
    }
}

pub(crate) struct MorseApp {
    mode: Mode,
    input: String,
    output: String,
    copied: bool,
}

impl Default for MorseApp {
    fn default() -> Self {
        Self {
            mode: Mode::Encode,
            input: String::new(),
            output: String::new(),
            copied: false,
        }
    }
}

impl MorseApp {
    fn convert(&mut self) {
        let codec = MorseCodify::new();
        self.output = match self.mode {
            Mode::Encode => codec.encode(&self.input),
            Mode::Decode => self
                .input
                .split_whitespace()
                .map(|symbol| {
                    if symbol == "/" {
                        " ".to_owned()
                    } else {
                        codec.decode(symbol)
                    }
                })
                .collect(),
        };
        self.copied = false;
    }

    fn swap(&mut self) {
        std::mem::swap(&mut self.input, &mut self.output);
        self.mode = match self.mode {
            Mode::Encode => Mode::Decode,
            Mode::Decode => Mode::Encode,
        };
        self.copied = false;
    }

    fn clear(&mut self) {
        self.input.clear();
        self.output.clear();
        self.copied = false;
    }
}

impl eframe::App for MorseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::render(self, ctx);
    }
}
