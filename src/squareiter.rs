use crate::boards::{Square, BitBoard};
use std::iter::Iterator;

#[derive(Copy, Clone)]
pub struct SquareIter {
    data: BitBoard,
    cur: u8
}

impl Iterator for SquareIter {
    type Item = (Square, bool);

    fn next(&mut self) -> Option<Self::Item> {
        if self.cur < 63 {
            self.cur += 1;
            Some((Square::index(self.cur as usize), ((self.data << 63-self.cur) & 0x8000000000000000) > 0))
        } else {
            None
        }
    }
}

impl TryFrom<BitBoard> for SquareIter {
    type Error = ();
    fn try_from(value: BitBoard) -> Result<Self, Self::Error> {
        Ok(SquareIter {
            data: value,
            cur: 0
        })
    }
}