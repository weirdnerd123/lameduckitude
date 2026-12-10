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
    println!("{:#018x}", Position::square_masks(&[B8, C8, D8]))
    // 0x0000000000000060: White Kingside blockers.
    // 0x000000000000000e: White Queenside blockers.
    // 0x6000000000000000: Black Kingside blockers.
    // 0x0e00000000000000: Black Queenside blockers.
}
