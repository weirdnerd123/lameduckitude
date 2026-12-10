use crate::boards::{BitBoard, Square};
use std::iter::Iterator;

#[derive(Copy, Clone)]
pub struct SquareIter {
    data: BitBoard,
    cur: u8,
}

impl Iterator for SquareIter {
    type Item = (Square, bool);

    fn next(&mut self) -> Option<Self::Item> {
        if self.cur < 63 {
            self.cur += 1;
            Some((
                Square::index(self.cur as usize),
                ((self.data << 63 - self.cur) & 0x8000000000000000) > 0,
            ))
        } else {
            None
        }
    }
}

impl From<BitBoard> for SquareIter {
    fn from(value: BitBoard) -> Self {
        SquareIter {
            data: value,
            cur: 0,
        }
    }
}

impl SquareIter {
    pub fn filter_active(
        self,
    ) -> std::iter::Map<
        std::iter::Filter<SquareIter, impl FnMut(&(Square, bool)) -> bool>,
        impl FnMut((Square, bool)) -> Square,
    > {
        self.clone().filter(|x| x.1).map(|x| x.0)
    }
}
