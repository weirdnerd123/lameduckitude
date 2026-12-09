mod boards;
use boards::{Position, PrintBitboard, Square};

fn main() {
    let m = Position::file_mask(Square::C2);
    m.print_bitboard();
}
