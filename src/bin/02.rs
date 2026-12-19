advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut result = 0;
    let mut position = 0;
    let colors = "roygbv";   

    for c in input.trim().chars() {
        let target = colors.find(c)?;
        result += (target + 5 - position) % 6 + 1;
        position = target;
    }

    return Some(result as u64);
} 

pub fn part_two(input: &str) -> Option<u64> {
    let colors = "roygbv";
    let mut left = [0u64; 6];
    for c in input.trim().chars() {
        left[colors.find(c)?] += 1;
    }

    let mut position = 0;
    let mut result = 0;
    for _ in 0..left.iter().sum::<u64>() {
        for step in (1..=6).rev() {
            let target: usize = (position + step) % 6;
            if left[target] > 0 {
                left[target] -= 1;
                result += step as u64;
                position = target;
                break;
            }
        }
    }
    Some(result)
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
}
