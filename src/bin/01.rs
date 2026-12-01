advent_of_code::solution!(1);

fn count_ids(input: &str) -> [(u64, u64); 1000] {
    let mut id_counts = std::array::from_fn(|i| (0, i as u64));
    for line in input.lines() {
        let id: u64 = line.parse().unwrap();
        id_counts[id as usize].0 += 1;
    }
    id_counts
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut id_counts = count_ids(input);
    id_counts.sort_unstable_by_key(|pair| pair.0);
    let first = id_counts[999].1;
    let second = id_counts[998].1;
    let third = id_counts[997].1;
    Some(first * second * third)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut id_counts = count_ids(input);
    id_counts.sort_unstable_by_key(|pair| pair.0);
    let mut id_counts_without_zeros = id_counts.iter().skip_while(|(n, _)| *n == 0);
    let first = id_counts_without_zeros.next().unwrap().1;
    let second = id_counts_without_zeros.next().unwrap().1;
    let third = id_counts_without_zeros.next().unwrap().1;
    Some(first * second * third)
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
