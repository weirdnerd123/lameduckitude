mod boards;
use boards::{PieceColor, PieceType, Position, PrintBitboard, Square};

fn main() {
    let starting = Position::create_from_fen(String::from(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    ));
    let m = Square::index(
        ((starting[PieceType::King] & starting[PieceColor::White])
            .lowest_one()
            .unwrap()) as usize,
    );
    println!("{m:?}");
}
