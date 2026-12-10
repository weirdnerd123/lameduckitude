mod boards;
use boards::{PieceColor, PieceType, Position, PrintBitboard};

fn main() {
    let starting = Position::create_from_fen(String::from(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    ));
    (Position::knight_attacks_mask(starting[PieceType::Knight] & starting[PieceColor::White])
        & !starting[PieceColor::White])
        .print_bitboard();
}
