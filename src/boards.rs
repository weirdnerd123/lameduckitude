#![allow(dead_code)]
use self::{
    CastleType::*, Direction::*, Line::*, Move::*, PieceColor::*, PieceType::*, PositiveNegative::*,
};
use crate::squareiter::SquareIter;
use std::ops::{Index, IndexMut, Not};

// BitBoard type; each one of the 64 squares is on or off.
pub type BitBoard = u64;

#[derive(Clone)]
// A chess position.
pub struct Position {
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
    by_type: [BitBoard; 6],
}

macro_rules! indexed_enum {
    ($(pub enum $name:ident {
        $($var:ident),*
    })*) => {$(
        #[derive(Copy, Clone, Debug, PartialEq)]
        pub enum $name {
            $($var),*
        }

        impl $name {
            const NUM: usize = [$(Self::$var),*].len();

            pub fn try_index(index: usize) -> Option<Self> {
                match index {
                    $(x if x == Self::$var as usize => Some(Self::$var),)*
                    _ => None
                }
            }

            pub fn index(index: usize) -> Self {
                Self::try_index(index).unwrap()
            }
        }
    )*}
}

indexed_enum! {
// A square on a chess board.
pub enum Square {
    A1, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8
}

// Possible types of chess pieces.
pub enum PieceType {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn
}

// Colors of chess pieces.
pub enum PieceColor {
    White,
    Black
}
}

impl Not for PieceColor {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            White => Black,
            Black => White,
        }
    }
}

impl Square {
    pub fn from_rank_file(rank: usize, file: usize) -> Self {
        Self::index(((rank as usize) << 3) | file as usize)
    }
}

// A chess move.
#[derive(Clone, Debug)]
pub struct MoveQuiet {
    piece_type: PieceType,
    piece_color: PieceColor,
    from: Square,
    to: Square,
}

#[derive(Clone, Debug)]
pub struct MoveCapture {
    piece_type: PieceType,
    piece_color: PieceColor,
    cap_piece_type: PieceType,
    from: Square,
    to: Square,
    cap_square: Square,
}

#[derive(Clone, Debug)]
pub struct MovePromote {
    piece_type: PieceType,
    promote_type: PieceType,
    piece_color: PieceColor,
    from: Square,
    to: Square,
}

#[derive(Clone, Debug)]
pub struct MovePromoteCapture {
    piece_type: PieceType,
    promote_type: PieceType,
    piece_color: PieceColor,
    from: Square,
    to: Square,
    cap_square: Square,
    cap_piece_type: PieceType,
}

#[derive(Clone, PartialEq, Debug)]
pub enum CastleType {
    CastleKingside,
    CastleQueenside,
}

#[derive(Clone, Debug)]
pub struct MoveCastle {
    piece_color: PieceColor,
    from: Square,
    to: Square,
    castle_type: CastleType,
}

#[derive(Clone, Debug)]
pub enum Move {
    Quiet(MoveQuiet),
    DoublePawnPush(MoveQuiet),
    Castle(MoveCastle),
    Capture(MoveCapture),
    Promote(MovePromote),
    PromoteCapture(MovePromoteCapture),
}

// A direction.
#[derive(Clone)]
pub enum Direction {
    NoWe,
    Nort,
    NoEa,
    West,
    East,
    SoWe,
    Sout,
    SoEa,
}

pub enum Line {
    Rank,
    File,
    Diagonal,
    AntiDiagonal,
}

enum PositiveNegative {
    Positive,
    Negative,
}

impl Direction {
    fn get_ind(&self) -> i8 {
        // Get the bit-index offset of each direction.
        match self {
            NoWe => 7,
            Nort => 8,
            NoEa => 9,
            West => -1,
            East => 1,
            SoWe => -9,
            Sout => -8,
            SoEa => -7,
        }
    }
    fn get_negative_positive_line(&self) -> (PositiveNegative, Line) {
        // Get whether a direction is negative or positive, and what line it's a part of.
        match self {
            West => (Negative, Rank),
            East => (Positive, Rank),
            Nort => (Positive, File),
            Sout => (Negative, File),
            NoWe => (Positive, AntiDiagonal),
            SoEa => (Negative, AntiDiagonal),
            NoEa => (Positive, Diagonal),
            SoWe => (Negative, Diagonal),
        }
    }
}

impl Position {
    pub fn occupied(&self) -> BitBoard {
        // Get a bitboard of all occupied squares.
        self[White] | self[Black]
    }
    pub fn piece_type_mask(&self, t: PieceType) -> BitBoard {
        self.by_type[t as usize]
    }
    pub fn piece_color_mask(&self, c: PieceColor) -> BitBoard {
        self.by_color[c as usize]
    }
    pub fn rank_mask(sq: Square) -> BitBoard {
        // A mask that has everything in the same rank as a square.
        (0xff as u64) << (sq as u64 & 56)
    }
    pub fn file_mask(sq: Square) -> BitBoard {
        // A mask that has everything in the same file as a square.
        (0x0101010101010101 as u64) << (sq as u64 & 7)
    }
    pub fn diag_mask(sq: Square) -> BitBoard {
        // A mask that has everything in the same diagonal as a square.
        let maindia: u64 = 0x8040201008040201;
        let diag: i32 = (8 * (sq as u8 & 7) - (sq as u8 & 56)).into();
        let nort: i32 = -diag & (diag >> 31);
        let sout: i32 = diag & (-diag >> 31);
        (maindia >> sout) << nort
    }
    pub fn anti_diag_mask(sq: Square) -> BitBoard {
        // A mask that has everything in the same anti-diagonal as a square.
        let maindia: u64 = 0x0102040810204080;
        let diag: i32 = (56 - 8 * (sq as u8 & 7) - (sq as u8 & 56)).into();
        let nort: i32 = -diag & (diag >> 31);
        let sout: i32 = diag & (-diag >> 31);
        (maindia >> sout) << nort
    }
    pub fn line_mask(sq: Square, line: Line) -> BitBoard {
        // Uses the last few functions to mask different types of lines.
        match line {
            Line::Rank => Position::rank_mask(sq),
            Line::File => Position::file_mask(sq),
            Line::Diagonal => Position::diag_mask(sq),
            Line::AntiDiagonal => Position::diag_mask(sq),
        }
    }
    pub fn ray_mask(sq: Square, dir: Direction) -> BitBoard {
        // A mask that has everything in the same ray as a square (sq), with a direction (dir).
        let (negpos, line) = dir.get_negative_positive_line();
        let line_mask = Position::line_mask(sq, line);
        match negpos {
            PositiveNegative::Positive => line_mask & ((-2i64).cast_unsigned() << sq as u8),
            PositiveNegative::Negative => line_mask & ((1i64.cast_unsigned() << sq as u8) - 1),
        }
    }
    pub fn get_ray_attacks(&self, sq: Square, dir: Direction) -> BitBoard {
        // Find what rays are attacking, considering blockers.
        let mut attacks: BitBoard = Position::ray_mask(sq, dir.clone());
        let blockers: BitBoard = attacks & self.occupied();
        let (negpos, _) = dir.get_negative_positive_line();
        let maybe_blocker_square = match negpos {
            PositiveNegative::Positive => blockers.lowest_one(),
            PositiveNegative::Negative => blockers.highest_one(),
        };
        if let Some(blocker_square) = maybe_blocker_square {
            attacks ^= Position::ray_mask(Square::index(blocker_square as usize), dir.clone());
        }
        attacks
    }
    pub fn square_mask(sq: Square) -> BitBoard {
        (1 as u64) << (sq as u64)
    }
    pub fn square_masks(sqs: &[Square]) -> BitBoard {
        let mut out = 0;
        for i in sqs {
            out |= Self::square_mask(i.clone());
        }
        out
    }
    fn get_type_color_from_char(c: char) -> (PieceType, PieceColor) {
        let clr = c.is_lowercase();
        let pct = c.to_lowercase().collect::<Vec<char>>()[0];
        (
            match pct {
                'k' => King,
                'q' => Queen,
                'r' => Rook,
                'b' => Bishop,
                'n' => Knight,
                'p' => Pawn,
                _ => todo!(),
            },
            match clr {
                true => Black,
                false => White,
            },
        )
    }
    fn char_represents_piece(c: char) -> bool {
        "kqrbnpKQRBNP".contains(c)
    }
    pub fn new() -> Self {
        Position {
            castle_rights: [false; 4],
            en_passant_file: None,
            turn: White,
            half_move_clock: 0,
            by_color: [0; 2],
            by_type: [0; 6],
        }
    }
    pub fn create_from_fen(fen: String) -> Self {
        let mut position = Self::new();
        let fen_split: Vec<&str> = fen.split(' ').collect();
        let board: Vec<(usize, Vec<(usize, char)>)> = fen_split[0]
            .split('/')
            .rev()
            .into_iter()
            .map(|x| {
                x.chars()
                    .scan(0, |state, y| {
                        let cur_state = *state;
                        if let Some(inc) = y.to_digit(10) {
                            *state += inc;
                        } else {
                            *state += 1;
                        }
                        Some((cur_state as usize, y))
                    })
                    .collect()
            })
            .enumerate()
            .collect();
        for (ranki, rank) in board {
            for (filei, ch) in rank {
                let sq = Square::from_rank_file(ranki, filei);
                if Self::char_represents_piece(ch) {
                    let (t, c) = Self::get_type_color_from_char(ch);
                    position.by_color[c as usize] |= Self::square_mask(sq);
                    position.by_type[t as usize] |= Self::square_mask(sq);
                }
            }
        }
        position.turn = match fen_split[1].chars().next().unwrap() {
            'w' => White,
            'b' => Black,
            _ => panic!(),
        };
        for i in fen_split[2].chars() {
            match i {
                'K' => position.castle_rights[0] = true,
                'Q' => position.castle_rights[1] = true,
                'k' => position.castle_rights[2] = true,
                'q' => position.castle_rights[3] = true,
                _ => {}
            }
        }
        for i in fen_split[3].chars() {
            if let Some(x) = i.to_digit(10) {
                position.en_passant_file = Some((x as u8) - 1);
            }
        }
        position.half_move_clock = fen_split[4].parse::<u8>().unwrap();
        position
    }
    pub fn white_pawn_attack_mask(mask: BitBoard) -> BitBoard {
        mask.multi_copy_bitboard(&[NoWe, NoEa])
    }
    pub fn black_pawn_attack_mask(mask: BitBoard) -> BitBoard {
        mask.multi_copy_bitboard(&[SoWe, SoEa])
    }
    pub fn white_pawn_single_push_mask(mask: BitBoard) -> BitBoard {
        mask.move_bitboard(Nort)
    }
    pub fn black_pawn_single_push_mask(mask: BitBoard) -> BitBoard {
        mask.move_bitboard(Sout)
    }
    pub fn white_pawn_dbl_push_mask(mask: BitBoard) -> BitBoard {
        mask.multi_move_bitboard(&[Nort, Nort]) & 0x00000000FF000000
    }
    pub fn black_pawn_dbl_push_mask(mask: BitBoard) -> BitBoard {
        mask.multi_move_bitboard(&[Sout, Sout]) & 0x000000FF00000000
    }
    pub fn pawn_push_mask(mask: BitBoard, clr: PieceColor) -> BitBoard {
        match clr {
            White => Self::white_pawn_single_push_mask(mask) | Self::white_pawn_dbl_push_mask(mask),
            Black => Self::black_pawn_single_push_mask(mask) | Self::black_pawn_dbl_push_mask(mask),
        }
    }
    pub fn pawn_attack_mask(mask: BitBoard, clr: PieceColor) -> BitBoard {
        match clr {
            White => Self::white_pawn_attack_mask(mask),
            Black => Self::black_pawn_attack_mask(mask),
        }
    }
    pub fn knight_attacks_mask(mask: BitBoard) -> BitBoard {
        let l1 = (mask >> 1) & 0x7f7f7f7f7f7f7f7f;
        let l2 = (mask >> 2) & 0x3f3f3f3f3f3f3f3f;
        let r1 = (mask << 1) & 0xfefefefefefefefe;
        let r2 = (mask << 2) & 0xfcfcfcfcfcfcfcfc;
        let h1 = l1 | r1;
        let h2 = l2 | r2;
        (h1 << 16) | (h1 >> 16) | (h2 << 8) | (h2 >> 8)
    }
    pub fn king_attacks_mask(mut mask: BitBoard) -> BitBoard {
        let mut attacks = mask.multi_copy_bitboard(&[East, West]);
        mask |= attacks;
        attacks |= mask.multi_copy_bitboard(&[Nort, Sout]);
        attacks
    }
    pub fn get_castle_rights(&self, c: PieceColor, t: CastleType) -> bool {
        if c == White {
            if t == CastleKingside {
                self.castle_rights[0]
            } else {
                self.castle_rights[1]
            }
        } else {
            if t == CastleKingside {
                self.castle_rights[2]
            } else {
                self.castle_rights[3]
            }
        }
    }
    pub fn set_castle_rights(&mut self, c: PieceColor, kside: bool, qside: bool) {
        match c {
            White => {
                self.castle_rights[0] = kside;
                self.castle_rights[1] = qside;
            }
            Black => {
                self.castle_rights[2] = kside;
                self.castle_rights[3] = qside;
            }
        }
    }
    pub fn set_kside_castle_rights(&mut self, c: PieceColor, rights: bool) {
        self.set_castle_rights(c, rights, self.get_castle_rights(c, CastleQueenside));
    }
    pub fn set_qside_castle_rights(&mut self, c: PieceColor, rights: bool) {
        self.set_castle_rights(c, self.get_castle_rights(c, CastleKingside), rights);
    }
    pub fn move_square(&self, t: PieceType, c: PieceColor, fromsq: Square, tosq: Square) -> Self {
        let mut new_pos = self.clone();
        let from = Self::square_mask(fromsq);
        let to = Self::square_mask(tosq);
        let fromto = from ^ to;
        new_pos[t] ^= fromto;
        new_pos[c] ^= fromto;
        new_pos
    }
    pub fn after_quiet_move(&self, m: MoveQuiet) -> Self {
        let mut new_pos = self.clone();
        let from = Self::square_mask(m.from);
        let to = Self::square_mask(m.to);
        let fromto = from ^ to;
        new_pos[m.piece_type] ^= fromto;
        new_pos[m.piece_color] ^= fromto;
        if m.piece_type == Pawn {
            new_pos.half_move_clock = 0
        } else {
            new_pos.half_move_clock += 1
        }
        if m.piece_type == King {
            new_pos.set_castle_rights(m.piece_color, false, false);
        }
        if m.piece_type == Rook {
            let rank = match m.piece_color {
                White => 0,
                Black => 7,
            };
            if m.from == Square::from_rank_file(rank, 7) {
                new_pos.set_kside_castle_rights(m.piece_color, false);
            } else if m.from == Square::from_rank_file(rank, 1) {
                new_pos.set_qside_castle_rights(m.piece_color, false);
            }
        }
        new_pos
    }
    pub fn after_castle_move(&self, m: MoveCastle) -> Self {
        let mut new_pos = self.clone();
        let rank = match m.piece_color {
            White => 0,
            Black => 7,
        };
        let rookfile = match m.castle_type {
            CastleKingside => 7,
            CastleQueenside => 0,
        };
        let rook = Square::from_rank_file(rank, rookfile);
        let rooktofile = match m.castle_type {
            CastleKingside => 5,
            CastleQueenside => 3,
        };
        let rookto = Square::from_rank_file(rank, rooktofile);
        let kingfile = 4;
        let kingtofile = match m.castle_type {
            CastleKingside => 6,
            CastleQueenside => 2,
        };
        let king = Square::from_rank_file(rank, kingfile);
        let kingto = Square::from_rank_file(rank, kingtofile);
        new_pos = new_pos.move_square(Rook, m.piece_color, rook, rookto);
        new_pos = new_pos.move_square(King, m.piece_color, king, kingto);
        new_pos.set_castle_rights(m.piece_color, false, false);
        new_pos.half_move_clock += 1;
        new_pos
    }
    pub fn after_capture_move(&self, m: MoveCapture) -> Self {
        let mut new_pos = self.clone();
        let from = Self::square_mask(m.from);
        let to = Self::square_mask(m.to);
        let cap = Self::square_mask(m.cap_square);
        let fromto = from ^ to;
        new_pos.half_move_clock = 0;
        new_pos[m.piece_color] ^= fromto;
        new_pos[m.piece_type] ^= fromto;
        new_pos[m.cap_piece_type] ^= cap;
        new_pos[!m.piece_color] ^= cap;
        new_pos
    }
    pub fn after_promote_move(&self, m: MovePromote) -> Self {
        let mut new_pos = self.clone();
        let from = Self::square_mask(m.from);
        let to = Self::square_mask(m.to);
        let fromto = from ^ to;
        new_pos.half_move_clock = 0;
        new_pos[m.piece_type] ^= from;
        new_pos[m.piece_color] ^= fromto;
        new_pos[m.promote_type] ^= to;
        new_pos
    }
    pub fn after_promote_capture_move(&self, m: MovePromoteCapture) -> Self {
        let mut new_pos = self.clone();
        let from = Self::square_mask(m.from);
        let to = Self::square_mask(m.to);
        let cap = Self::square_mask(m.cap_square);
        let fromto = from ^ to;
        new_pos.half_move_clock = 0;
        new_pos[m.piece_type] ^= from;
        new_pos[m.piece_color] ^= fromto;
        new_pos[m.promote_type] ^= to;
        new_pos[m.cap_piece_type] ^= cap;
        new_pos[!m.piece_color] ^= cap;
        new_pos
    }
    pub fn after_move(&self, m: Move) -> Self {
        let mut new_pos = self.clone();
        new_pos.turn = !self.turn;
        new_pos.en_passant_file = None;
        match m {
            Quiet(x) => {
                new_pos = new_pos.after_quiet_move(x);
            }
            DoublePawnPush(x) => {
                new_pos.en_passant_file = Some(x.to as u8 & 7);
                new_pos = new_pos.after_quiet_move(x);
            }
            Castle(x) => {
                new_pos = new_pos.after_castle_move(x);
            }
            Capture(x) => {
                new_pos = new_pos.after_capture_move(x);
            }
            Promote(x) => new_pos = new_pos.after_promote_move(x),
            PromoteCapture(x) => {
                new_pos = new_pos.after_promote_capture_move(x);
            }
        }
        new_pos
    }
    fn find_piece(&self, sq: Square) -> (PieceColor, PieceType) {
        let mask = Self::square_mask(sq);
        let mut color = White;
        let mut pt = King;
        assert_ne!(
            self.occupied() & mask,
            0,
            "`find_piece` assumes that the square contains a piece."
        );
        for i in 0..=5 {
            if self.by_type[i] & mask != 0 {
                pt = PieceType::index(i);
                break;
            }
        }
        for i in 0..=2 {
            if self.by_color[i] & mask != 0 {
                color = PieceColor::index(i);
                break;
            }
        }
        (color, pt)
    }
    pub fn gen_pseudo_legal_moves(&self) -> Vec<Move> {
        let mut moves: Vec<Move> = Vec::new();
        let ours = self[self.turn];
        let theirs = self[!self.turn];
        let pawns = SquareIter::from(ours & self[Pawn]).filter_active();
        let knights = SquareIter::from(ours & self[Knight]).filter_active();
        for sq in pawns {
            let pushes = Self::pawn_push_mask(Self::square_mask(sq), self.turn) & !self.occupied();
            // TODO: Add en-passant.
            let attacks = Self::pawn_attack_mask(Self::square_mask(sq), self.turn) & theirs;
            let mut en_passant_attacks: BitBoard = 0;
            if let Some(x) = self.en_passant_file {
                let file_mask = 0x0101010101010101u64 >> x;
                en_passant_attacks =
                    Self::pawn_attack_mask(Self::square_mask(sq), self.turn) & file_mask;
            }
            moves.extend(SquareIter::from(pushes).filter_active().map(|x| {
                Quiet(MoveQuiet {
                    piece_type: Pawn,
                    piece_color: self.turn,
                    from: sq,
                    to: x,
                })
            }));
            moves.extend(SquareIter::from(attacks).filter_active().map(|x| {
                let (_, pt) = self.find_piece(x);
                Capture(MoveCapture {
                    piece_type: Pawn,
                    piece_color: self.turn,
                    cap_piece_type: pt,
                    from: sq,
                    to: x,
                    cap_square: x,
                })
            }));
            moves.extend(
                SquareIter::from(en_passant_attacks)
                    .filter_active()
                    .map(|x| {
                        Capture(MoveCapture {
                            piece_type: Pawn,
                            piece_color: self.turn,
                            cap_piece_type: Pawn,
                            from: sq,
                            to: x,
                            cap_square: x.push(!self.turn),
                        })
                    }),
            );
        }
        moves
    }
}

impl Square {
    fn push(self, c: PieceColor) -> Self {
        match c {
            White => Self::index(self as usize + 8),
            Black => Self::index(self as usize - 8),
        }
    }
}

impl Index<PieceColor> for Position {
    type Output = BitBoard;

    fn index(&self, index: PieceColor) -> &Self::Output {
        &self.by_color[index as usize]
    }
}

impl IndexMut<PieceColor> for Position {
    fn index_mut(&mut self, index: PieceColor) -> &mut Self::Output {
        &mut self.by_color[index as usize]
    }
}

impl Index<PieceType> for Position {
    type Output = BitBoard;

    fn index(&self, index: PieceType) -> &Self::Output {
        &self.by_type[index as usize]
    }
}

impl IndexMut<PieceType> for Position {
    fn index_mut(&mut self, index: PieceType) -> &mut Self::Output {
        &mut self.by_type[index as usize]
    }
}

pub trait PrintBitboard {
    fn print_bitboard(self);
}

pub trait MoveBitBoard {
    fn move_bitboard(self, dir: Direction) -> Self;
    fn multi_move_bitboard(self, dirs: &[Direction]) -> Self;
    fn copy_multi_move_bitboard(self, dirs: &[Direction]) -> Self;
    fn multi_copy_bitboard(self, dirs: &[Direction]) -> Self;
    fn copy_bitboard(self, dir: Direction) -> Self;
}

impl MoveBitBoard for BitBoard {
    fn move_bitboard(self, dir: Direction) -> Self {
        match dir.get_ind().is_positive() {
            true => self << dir.get_ind(),
            false => self >> dir.get_ind().abs(),
        }
    }
    fn multi_move_bitboard(self, dir: &[Direction]) -> Self {
        let mut out = self;
        for i in dir {
            out = out.move_bitboard(i.clone());
        }
        out
    }
    fn copy_multi_move_bitboard(self, dirs: &[Direction]) -> Self {
        self | self.multi_move_bitboard(dirs)
    }
    fn multi_copy_bitboard(self, dirs: &[Direction]) -> Self {
        let mut out = 0;
        for i in dirs {
            out |= self.move_bitboard(i.clone());
        }
        out
    }
    fn copy_bitboard(self, dir: Direction) -> Self {
        self | self.move_bitboard(dir)
    }
}

impl PrintBitboard for BitBoard {
    fn print_bitboard(self) {
        let bytes = self.to_be_bytes();
        for byte in bytes {
            println!("{:08b}", byte.reverse_bits());
        }
    }
}
