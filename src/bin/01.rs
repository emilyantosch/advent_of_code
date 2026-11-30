advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut position = 50;
    let mut count = 0;
    let rotations: Vec<&str> = input.lines().collect();
    for rotation in rotations {
        let (direction, distance) = rotation.split_at(1);
        let distance = distance.parse::<i32>().expect("Distance unparseable");
        if direction == "R" {
            position = (position + distance).rem_euclid(100);
        } else {
            position = (position - distance).rem_euclid(100);
        }
        if position == 0 {
            count += 1;
        }
    }
    Some(count)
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
