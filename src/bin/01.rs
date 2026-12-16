advent_of_code::solution!(1);

type keyPairInt = Option<(u64, u64)>;
// Key, Value = x times

fn is_n_suit(a: keyPairInt, b: keyPairInt) -> i32 {
    let (_, a_value) = a.unwrap();
    let (_, b_value) = b.unwrap();

    if a_value > b_value {
        return -1;
    } else if a_value == b_value {
        return 0;
    }
    1
}

fn insert_into_result(result: &mut [keyPairInt; 3], value: [u64; 2], maximal: bool) {
    let mut i = 0;

    while i < result.len() && result[i].is_some() && 
        (((is_n_suit(result[i], Some((value[0], value[1])))) <= 0 && maximal)
        || (is_n_suit(result[i], Some((value[0], value[1]))) >= 0 && !maximal)) {
        i += 1;
    }   
    if i < result.len() {
        let mut buff = result[i];
        result[i] = Some((value[0], value[1]));

        while i + 1 < result.len() {
            let temp = result[i + 1];
            result[i + 1] = buff;
            buff = temp;
            i += 1;
        }
    }
}

fn get_result(input: &str, maximal: bool) -> Option<u64> {
    let mut _lines: Vec<u64> = input.lines().map(|line| line.parse::<u64>().ok()).collect::<Option<Vec<u64>>>()?;
    let mut result: [keyPairInt; 3] = [None; 3];

    _lines.sort(); 

    let mut i = 0;
    while i < (_lines.len()) {
        let mut count = 0;
        while i + count + 1 < _lines.len() && _lines[i + count + 1] == _lines[i] {
            count += 1;
        }

        insert_into_result(&mut result, [_lines[i], count as u64], maximal);
        i += count + 1;
    }

    let mut product: u64 = 1;
    for pair in result {
        if pair.is_none() {
            continue;
        }
        let (id, _) = pair.unwrap(); 
        product *= id;
    }
    Some(product)
}

pub fn part_one(input: &str) -> Option<u64> {
    get_result(input, true)
}

pub fn part_two(input: &str) -> Option<u64> {
    get_result(input, false)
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
