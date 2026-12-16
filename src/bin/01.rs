advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let _lines: Vec<&str> = input.lines().collect();
    let mut lookup: std::collections::HashMap<&str, u64> = std::collections::HashMap::new();
    for line in _lines {
        let parts: Vec<&str> = line.split(" ").collect();
        let key = parts[0];
        if lookup.contains_key(key) {
            let current_value = lookup.get(key).unwrap();
            lookup.insert(key, current_value + 1);
        } else {
            lookup.insert(key, 1);
        }
    }

    let mut max_three: [(&str, u64); 3] = [("", 0); 3];
    for (id, count) in lookup {
        if count > max_three[0].1 {
            max_three[2] = max_three[1];
            max_three[1] = max_three[0];
            max_three[0] = (id, count);
        } else if count > max_three[1].1 {
            max_three[2] = max_three[1];
            max_three[1] = (id, count);
        } else if count > max_three[2].1 {
            max_three[2] = (id, count);
        }
    }

    let mut product: u64 = 1;
    for (id, _count) in max_three {
        let number: u64 = id.parse().ok()?;
        product *= number;
    }
    Some(product)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
