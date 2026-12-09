// BitBoard type; each one of the 64 squares is on or off.
type BitBoard = u64;

// Possible types of chess pieces.
enum PieceType {
    QUEEN,
    ROOK,
    BISHOP,
    KNIGHT,
    PAWN
}

// Colors of chess pieces.
enum PieceColor {
    WHITE,
    BLACK
}

// A chess position.
struct Position {
    // Castling rights:
    // [ whether white can kingside castle, whether white can queenside castle, whether black
    // can kingside castle, whether black can queenside castle ].
    castle_rights: [bool; 4],
    // A file where en passant is possible; None if no such file exists.
    en_passant_file: Option<u8>,
    // Whose turn it is.
    turn: PieceColor,
    // A clock that increments after every move except captures and pawn moves.
    // When those happen, the counter is reset. This is used to enforce the fifty-move rule.
    half_move_clock: u8,
    // Bitboards by color.
    by_color: [BitBoard; 2],
    // Bitboards by piece type.
    by_type: [BitBoard; 6]
}

// Squares on a chessboard.
#[derive(Clone)]
enum Square {
    A1, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8
}

// Types of moves.
enum MoveType {
    Quiet,
    DoublePawnPush,
    KsideCastle,
    QsideCastle,
    Capture,
    EnPassantCapture,
    KnightPromote,
    BishopPromote,
    RookPromote,
    QueenPromote,
    KnightPromoteCapture,
    BishopPromoteCapture,
    RookPromoteCapture,
    QueenPromoteCapture
}

// A chess move.
struct Move {
    move_type: MoveType,
    from: Square,
    to: Square
}

// A direction.
enum Direction {
    nowe,
    nort,
    noea,
    west,
    east,
    sowe,
    sout,
    soea
}

enum Line {
    Rank,
    File,
    Diagonal,
    AntiDiagonal
}

enum PositiveNegative {
    Positive,
    Negative
}

impl Square {
    const NUM: usize = 64;
}

impl Direction {
    fn get_ind(&self) -> i8 {
        match self {
            Direction::nowe => 7,
            Direction::nort => 8,
            Direction::noea => 9,
            Direction::west => -1,
            Direction::east => 1,
            Direction::sowe => -9,
            Direction::sout => -8,
            Direction::soea => -7
        }
    }
    fn get_negative_positive_line(&self) -> (PositiveNegative, Line) {
        use self::{Line::*,PositiveNegative::*,Direction::*};
        match self {
            west => (Negative, Rank),
            east => (Positive, Rank),
            nort => (Positive, File),
            sout => (Negative, File),
            nowe => (Positive, AntiDiagonal),
            soea => (Negative, AntiDiagonal),
            noea => (Positive, Diagonal),
            sowe => (Negative, Diagonal)
        }
    }
}

impl Position {
    fn occupied(&self) -> BitBoard {
        self.by_color[PieceColor::WHITE as usize] | self.by_color[PieceColor::BLACK as usize]
    }
    fn rank_mask(sq: Square) -> BitBoard {
        (0xff as u64) << (sq as u8 & 56)
    }
    fn file_mask(sq: Square) -> BitBoard {
        (0x0101010101010101 as u64) << (sq as u8 & 7)
    }
    fn diag_mask(sq: Square) -> BitBoard {
        let maindia: u64 = 0x8040201008040201;
        let diag: i32 = (8 * (sq.clone() as u8 & 7) - (sq.clone() as u8 & 56)).into();
        let nort: i32 = -diag & (diag >> 31);
        let sout: i32 = diag & (-diag >> 31);
        (maindia >> sout) << nort
    }
    fn anti_diag_mask(sq: Square) -> BitBoard {
        let maindia: u64 = 0x0102040810204080;
        let diag: i32 = (56 - 8 * (sq.clone() as u8 & 7) - (sq.clone() as u8 & 56)).into();
        let nort: i32 = -diag & (diag >> 31);
        let sout: i32 = diag & (-diag >> 31);
        (maindia >> sout) << nort
    }
    fn line_mask(sq: Square, line: Line) -> BitBoard {
        match line {
            Line::Rank => Position::rank_mask(sq),
            Line::File => Position::file_mask(sq),
            Line::Diagonal => Position::diag_mask(sq),
            Line::AntiDiagonal => Position::diag_mask(sq)
        }
    }
    fn ray_mask(sq: Square, dir: Direction) -> BitBoard {
        let (negpos, line) = dir.get_negative_positive_line();
        let line_mask = Position::line_mask(sq.clone(), line);
        match negpos {
            PositiveNegative::Positive => line_mask & ((-2i64).cast_unsigned() << sq.clone() as u8),
            PositiveNegative::Negative => line_mask & ((1i64.cast_unsigned() << sq.clone() as u8) - 1)
        }
    }
}
