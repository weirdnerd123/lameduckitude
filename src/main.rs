mod boards;

fn main() {
    let m = boards::Position::file_mask(boards::Square::C2);
    boards::print_bitboard(m);
}
