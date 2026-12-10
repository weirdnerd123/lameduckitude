mod boards;
mod squareiter;
use boards::{Move, PieceColor, PieceType, Position, PrintBitboard, Square::*};

fn main() {
    let starting = Position::create_from_fen(String::from(
        "rnbqkbnr/ppp1pppp/8/2PpP3/8/8/PP1P1PPP/RNBQKBNR w KQkq d6 0 1",
    ));
    let moves = starting.gen_pseudo_legal_moves();
    for i in moves.clone() {
        if let Move::Capture(_) = i {
            println!("---");
            dbg!(i.clone());
            starting.after_move(i).occupied().print_bitboard();
            println!("---");
        }
    }
    println!("{}", moves.len());
    println!(
        "{:#018x}",
        Position::square_masks(&[C1, C2, C3, C4, C5, C6, C7, C8])
    )
    // 0x0000000000000060: White Kingside blockers.
    // 0x000000000000000e: White Queenside blockers.
    // 0x6000000000000000: Black Kingside blockers.
    // 0x0e00000000000000: Black Queenside blockers.
    // 0x0101010101010101: A-file
    // 0x0202020202020202: B-file
    // 0x0404040404040404: C-file
}
