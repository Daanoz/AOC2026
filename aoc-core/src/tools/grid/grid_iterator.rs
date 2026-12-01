use std::ops::{Add, RangeInclusive, Sub};

use num_traits::One;

#[derive(Clone)]
pub struct GridIterator<K> {
    x_range: RangeInclusive<K>,
    y_range: RangeInclusive<K>,
    head: Option<(K, K)>,
    tail: Option<(K, K)>,
}
impl<K> GridIterator<K>
where
    K: Copy + Ord + Add<Output = K> + One,
{
    pub(super) fn new(x_range: RangeInclusive<K>, y_range: RangeInclusive<K>) -> Self {
        Self {
            head: Some((*x_range.start(), *y_range.start())),
            tail: Some((*x_range.end(), *y_range.end())),
            x_range,
            y_range,
        }
    }

    pub fn get_one(&self) -> K {
        K::one()
    }

    pub fn x_iter(&self) -> Self {
        Self::new(self.x_range.clone(), K::one()..=K::one())
    }

    pub fn y_iter(&self) -> Self {
        Self::new(K::one()..=K::one(), self.y_range.clone())
    }
}

impl<K> Iterator for GridIterator<K>
where
    K: Copy + Ord + Add<Output = K> + One,
{
    type Item = (K, K);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let (mut x, mut y) = self.head?;
        if (x, y) == self.tail? {
            return std::mem::take(&mut self.head);
        }
        x = x.add(K::one());
        if x > *self.x_range.end() {
            x = *self.x_range.start();
            y = y.add(K::one());
        }
        self.head.replace((x, y))
    }
}

impl<K> DoubleEndedIterator for GridIterator<K>
where
    K: Copy + Ord + Add<Output = K> + Sub<Output = K> + One,
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let (mut x, mut y) = self.tail?;
        if (x, y) == self.head? {
            return std::mem::take(&mut self.tail);
        }
        if x < K::one() {
            x = *self.x_range.end();
            y = y.sub(K::one());
        } else {
            x = x.sub(K::one());
        }
        self.tail.replace((x, y))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_grid_iterator() {
        let grid = GridIterator::<u32>::new(0..=2, 0..=2);
        assert_eq!(
            grid.map(|(x, y)| (x, y)).collect::<Vec<_>>(),
            vec![
                (0, 0),
                (1, 0),
                (2, 0),
                (0, 1),
                (1, 1),
                (2, 1),
                (0, 2),
                (1, 2),
                (2, 2),
            ]
        );
    }

    #[test]
    fn test_grid_iterator_rev() {
        let grid = GridIterator::<u32>::new(0..=2, 0..=2);
        assert_eq!(
            grid.rev().map(|(x, y)| (x, y)).collect::<Vec<_>>(),
            vec![
                (2, 2),
                (1, 2),
                (0, 2),
                (2, 1),
                (1, 1),
                (0, 1),
                (2, 0),
                (1, 0),
                (0, 0),
            ]
        );
    }
}
