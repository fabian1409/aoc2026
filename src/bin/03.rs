advent_of_code::solution!(3);

fn prase(input: &str) -> Vec<Vec<bool>> {
    let mut grid = Vec::new();
    for line in input.trim_end().lines() {
        let mut row = Vec::new();
        for ch in line.chars() {
            row.push(ch == '#');
        }
        grid.push(row);
    }
    grid
}

fn is_square(grid: &[Vec<bool>], row: usize, col: usize, len: usize) -> Option<bool> {
    Some(
        grid[row][col]
            && *grid.get(row + len)?.get(col)?
            && *grid.get(row)?.get(col + len)?
            && *grid.get(row + len)?.get(col + len)?,
    )
}

fn is_square_rotated(
    grid: &[Vec<bool>],
    row: usize,
    col: usize,
    len0: usize,
    len1: usize,
) -> Option<bool> {
    Some(
        grid[row][col]
            && *grid.get(row + len0)?.get(col + len1)?
            && *grid
                .get(row + len0 + len1)?
                .get((col + len1).checked_sub(len0)?)?
            && *grid.get(row + len1)?.get(col.checked_sub(len0)?)?,
    )
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = prase(input);
    let rows = grid.len();
    let cols = grid[0].len();
    let mut num_squares = 0;
    for row in 0..rows {
        for col in 0..cols {
            for len in 1..cols - col {
                if is_square(&grid, row, col, len).unwrap_or_default() {
                    num_squares += 1;
                }
            }
        }
    }
    Some(num_squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = prase(input);
    let rows = grid.len();
    let cols = grid[0].len();
    let mut num_squares = 0;
    for row in 0..rows {
        for col in 0..cols {
            for len0 in 1..rows - row {
                if is_square(&grid, row, col, len0).unwrap_or_default() {
                    num_squares += 1;
                }
                for len1 in 1..cols - col {
                    if is_square_rotated(&grid, row, col, len0, len1).unwrap_or_default() {
                        num_squares += 1;
                    }
                }
            }
        }
    }
    Some(num_squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
