use std::collections::HashSet;

advent_of_code::solution!(3);

/// A horizontal edge: (row, left column, right column).
type SquareEdge = (usize, usize, usize);

pub fn part_one(input: &str) -> Option<u64> {
    let mut edges: HashSet<SquareEdge> = HashSet::new();

    for (row, line) in input.lines().enumerate() {
        let trees: Vec<usize> = line
            .bytes()
            .enumerate()
            .filter(|(_, b)| *b == b'#')
            .map(|(col, _)| col)
            .collect();

        for (i, &left) in trees.iter().enumerate() {
            for &right in &trees[i + 1..] {
                edges.insert((row, left, right));
            }
        }
    }

    let mut count = 0;
    for &(row, left, right) in &edges {
        let size = right - left;
        if edges.contains(&(row + size, left, right)) {
            count += 1;
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let trees: Vec<(i64, i64)> = input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.bytes()
                .enumerate()
                .filter(|(_, b)| *b == b'#')
                .map(move |(col, _)| (row as i64, col as i64))
        })
        .collect();
    let lookup: HashSet<(i64, i64)> = trees.iter().copied().collect();

    let mut count = 0;
    for &(pr, pc) in &trees {
        for &(qr, qc) in &trees {
            if (pr, pc) == (qr, qc) {
                continue;
            }
            let (dr, dc) = (qr - pr, qc - pc);
            let (wr, wc) = (-dc, dr);
            if lookup.contains(&(pr + wr, pc + wc)) && lookup.contains(&(qr + wr, qc + wc)) {
                count += 1;
            }
        }
    }

    Some(count / 4)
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
    fn test_part_one_full_grid() {
        let grid = "#####\n#####\n#####\n#####\n#####\n";
        assert_eq!(part_one(grid), Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_rotated() {
        let grid = ".#...\n....#\n.....\n#....\n...#.\n";
        assert_eq!(part_two(grid), Some(1));
    }

    #[test]
    fn test_part_two_full_grid() {
        let grid = "#######\n".repeat(7);
        assert_eq!(part_two(&grid), Some(196));
    }
}
