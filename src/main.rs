// Hide the extra console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

const LINES: [[usize; 3]; 8] = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8],
    [0, 3, 6], [1, 4, 7], [2, 5, 8],
    [0, 4, 8], [2, 4, 6],
];

#[derive(Default)]
struct Game {
    board: [char; 9], // '\0' means empty
}

impl Game {
    fn has_won(board: &[char; 9], mark: char) -> bool {
        LINES.iter().any(|l| l.iter().all(|&i| board[i] == mark))
    }

    fn winning_move(&self, mark: char) -> Option<usize> {
        (0..9).filter(|&i| self.board[i] == '\0').find(|&i| {
            let mut copy = self.board;
            copy[i] = mark;
            Self::has_won(&copy, mark)
        })
    }

    fn is_over(&self) -> bool {
        Self::has_won(&self.board, 'X')
            || Self::has_won(&self.board, 'O')
            || !self.board.contains(&'\0')
    }

    fn play(&mut self, i: usize) {
        self.board[i] = 'X';
        if self.is_over() {
            return;
        }
        // Computer: win, block, then center, corners, sides.
        let choice = self
            .winning_move('O')
            .or_else(|| self.winning_move('X'))
            .or_else(|| {
                [4, 0, 2, 6, 8, 1, 3, 5, 7]
                    .into_iter()
                    .find(|&i| self.board[i] == '\0')
            });
        if let Some(j) = choice {
            self.board[j] = 'O';
        }
    }

    fn status(&self) -> &'static str {
        if Self::has_won(&self.board, 'X') {
            "You win!"
        } else if Self::has_won(&self.board, 'O') {
            "Computer wins!"
        } else if self.is_over() {
            "It's a draw."
        } else {
            "Your turn (X)"
        }
    }
}

impl eframe::App for Game {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(self.status());
            ui.add_space(10.0);

            egui::Grid::new("board").show(ui, |ui| {
                for i in 0..9 {
                    let mark = self.board[i];
                    let text = if mark == '\0' { String::new() } else { mark.to_string() };
                    let button = egui::Button::new(egui::RichText::new(text).size(40.0))
                        .min_size(egui::vec2(90.0, 90.0));
                    let enabled = mark == '\0' && !self.is_over();
                    if ui.add_enabled(enabled, button).clicked() {
                        self.play(i);
                    }
                    if i % 3 == 2 {
                        ui.end_row();
                    }
                }
            });

            ui.add_space(10.0);
            if ui.button("New game").clicked() {
                *self = Game::default();
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([310.0, 380.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Tic-Tac-Toe",
        options,
        Box::new(|_cc| Ok(Box::new(Game::default()))),
    )
}