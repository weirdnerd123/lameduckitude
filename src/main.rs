mod boards;
mod squareiter;
use boards::{PieceColor, PieceType, Position, PrintBitboard};

fn main() {
    let starting = Position::create_from_fen(String::from(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    ));
    starting.gen_pseudo_legal_moves();
    (Position::knight_attacks_mask(starting[PieceType::Knight] & starting[PieceColor::White])
        & !starting[PieceColor::White])
        .print_bitboard();
}
