mod boards;
use boards::{Position, PrintBitboard, Square};

fn main() {
    let starting = Position::create_from_fen(String::from("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"));
    let m = Position::file_mask(Square::C2);
    m.print_bitboard();
}
