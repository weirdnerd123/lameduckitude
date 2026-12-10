mod boards;
mod squareiter;
use boards::{PieceColor, PieceType, Position, PrintBitboard, Square::*};

fn main() {
    let starting = Position::create_from_fen(String::from(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    ));
    (Position::knight_attacks_mask(starting[PieceType::Knight] & starting[PieceColor::White])
        & !starting[PieceColor::White])
        .print_bitboard();
    println!("{:x}", Position::square_masks(&[F1, G1]))
}
