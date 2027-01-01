//! Orders photos into the timeline: newest first, a trip is one block between single days.

use std::collections::BTreeMap;

pub type AlbumId = u64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Photo {
    pub id: u64,
    /// Local days since 1970, already in the time zone of the picture.
    pub day: i32,
    /// Seconds within that day.
    pub second: u32,
    pub album: Option<AlbumId>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Day {
    pub day: i32,
    /// In the order they were taken.
    pub photos: Vec<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Block {
    /// Photos of one day that belong to no album.
    Single(Day),
    Trip {
        album: AlbumId,
        first: i32,
        last: i32,
        days: Vec<Day>,
    },
}

impl Block {
    /// A trip stands where it ended.
    fn position(&self) -> i32 {
        match self {
            Self::Single(day) => day.day,
            Self::Trip { last, .. } => *last,
        }
    }
}

pub fn timeline(photos: &[Photo]) -> Vec<Block> {
    let mut groups: BTreeMap<Option<AlbumId>, BTreeMap<i32, Vec<&Photo>>> = BTreeMap::new();
    for photo in photos {
        groups
            .entry(photo.album)
            .or_default()
            .entry(photo.day)
            .or_default()
            .push(photo);
    }
    let mut blocks = Vec::new();
    for (album, days) in groups {
        let days: Vec<Day> = days
            .into_iter()
            .map(|(day, photos)| Day {
                day,
                photos: in_order(photos),
            })
            .collect();
        match (
            album,
            days.first().map(|d| d.day),
            days.last().map(|d| d.day),
        ) {
            (Some(album), Some(first), Some(last)) => blocks.push(Block::Trip {
                album,
                first,
                last,
                days,
            }),
            _ => blocks.extend(days.into_iter().map(Block::Single)),
        }
    }
    // Stable: on the same day a trip stays below the single photos, always in the same order.
    blocks.sort_by_key(|b| std::cmp::Reverse(b.position()));
    blocks
}

fn in_order(mut photos: Vec<&Photo>) -> Vec<u64> {
    photos.sort_by_key(|p| (p.second, p.id));
    photos.into_iter().map(|p| p.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(id: u64, day: i32, second: u32, album: Option<AlbumId>) -> Photo {
        Photo {
            id,
            day,
            second,
            album,
        }
    }

    #[test]
    fn trip_is_one_block_at_its_last_day() {
        let blocks = timeline(&[
            photo(1, 10, 5, Some(9)),
            photo(2, 11, 0, None),
            photo(3, 12, 8, Some(9)),
            photo(4, 12, 3, Some(9)),
            photo(5, 13, 0, None),
        ]);
        assert_eq!(
            blocks,
            [
                Block::Single(Day {
                    day: 13,
                    photos: vec![5]
                }),
                Block::Trip {
                    album: 9,
                    first: 10,
                    last: 12,
                    days: vec![
                        Day {
                            day: 10,
                            photos: vec![1]
                        },
                        Day {
                            day: 12,
                            photos: vec![4, 3]
                        }
                    ],
                },
                Block::Single(Day {
                    day: 11,
                    photos: vec![2]
                }),
            ]
        );
    }

    #[test]
    fn same_result_whatever_the_order_of_arrival() {
        let mut photos: Vec<_> = (0..60)
            .map(|i| {
                photo(
                    i,
                    (i % 7) as i32,
                    (i % 3) as u32,
                    (i % 4 > 1).then_some(i % 4),
                )
            })
            .collect();
        let expected = timeline(&photos);
        photos.reverse();
        assert_eq!(timeline(&photos), expected);
        assert!(timeline(&[]).is_empty());
    }
}
