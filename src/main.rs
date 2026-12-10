mod boards;
use boards::{PieceColor, PieceType, Position, PrintBitboard, Square};

fn main() {
    let kings = Position::create_from_fen(String::from(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    ));
    (kings[PieceType::Pawn] & kings[PieceColor::White]).print_bitboard();
}
