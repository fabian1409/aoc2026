advent_of_code::solution!(2);

fn char_to_pos(ch: char) -> u8 {
    match ch {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn dist_to_char(dist: u64) -> char {
    let rem = dist % 6;
    match rem {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => unreachable!(),
    }
}

fn dist(chars: &[char]) -> u64 {
    let mut dist = 0;
    for ch in chars {
        let char_at_dist = dist_to_char(dist);
        let dist_to_char = (char_to_pos(*ch) + 6 - char_to_pos(char_at_dist)) % 6;
        dist += if dist_to_char != 0 {
            dist_to_char as u64
        } else {
            6
        }
    }
    dist
}

pub fn part_one(input: &str) -> Option<u64> {
    let chars = input.trim_end().chars().collect::<Vec<_>>();
    Some(dist(&chars))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut chars = input.trim_end().chars().collect::<Vec<_>>();
    chars.sort_unstable_by_key(|e| {
        let pos = char_to_pos(*e);
        if pos != 0 { pos } else { 6 }
    });
    chars.reverse();
    Some(dist(&chars))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_dist_to_char() {
        assert_eq!('r', dist_to_char(0));
        assert_eq!('o', dist_to_char(1));
        assert_eq!('y', dist_to_char(2));
        assert_eq!('g', dist_to_char(3));
        assert_eq!('b', dist_to_char(4));
        assert_eq!('v', dist_to_char(5));
        assert_eq!('r', dist_to_char(6));
        assert_eq!('o', dist_to_char(7));
        assert_eq!('y', dist_to_char(8));
        assert_eq!('g', dist_to_char(9));
        assert_eq!('b', dist_to_char(10));
        assert_eq!('v', dist_to_char(11));
        assert_eq!('r', dist_to_char(12));
        assert_eq!('o', dist_to_char(13));
        assert_eq!('y', dist_to_char(14));
        assert_eq!('g', dist_to_char(15));
        assert_eq!('b', dist_to_char(16));
        assert_eq!('v', dist_to_char(17));
    }
}
