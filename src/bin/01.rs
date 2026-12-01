use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u32> {
    let result = input
        .bytes()
        .batching(|bytes| {
            bytes
                .take_while(|b| *b != b'\n')
                .fold(None, |n, b| Some(n.unwrap_or(0) * 10 + (b & 0xf) as usize))
        })
        .fold(vec![0u16; 1000], |mut counts, id| {
            counts[id] += 1;
            counts
        })
        .iter()
        .enumerate()
        .k_largest_by_key(3, |(_, count)| *count)
        .map(|(id, _)| id as u32)
        .product();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u32> {
    let result = input
        .bytes()
        .batching(|bytes| {
            bytes
                .take_while(|b| *b != b'\n')
                .fold(None, |n, b| Some(n.unwrap_or(0) * 10 + (b & 0xf) as usize))
        })
        .fold(vec![0u16; 1000], |mut counts, id| {
            counts[id] += 1;
            counts
        })
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .k_smallest_by_key(3, |(_, count)| *count)
        .map(|(id, _)| id as u32)
        .product();
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
