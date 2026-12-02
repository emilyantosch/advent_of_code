use std::collections::{BinaryHeap, HashMap};

advent_of_code::solution!(1);

#[derive(PartialEq, Eq, Debug, Clone)]
struct Id {
    id: u64,
    count: u64,
}

impl PartialOrd for Id {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Id {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.count.cmp(&self.count)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids: Vec<&str> = input.lines().collect();
    let mut map: HashMap<u64, u64> = HashMap::new();
    let mut vec = Vec::new();
    for id in ids {
        let id = id.parse::<u64>().expect("id unparseable");
        *map.entry(id).or_insert(0) += 1;
    }
    for (id, count) in map {
        let id = Id { id, count };
        vec.push(id);
    }
    vec.sort_unstable();

    let top_three = vec.iter().take(3).fold(1, |acc, id| acc * id.id);

    Some(top_three)
}

#[derive(PartialEq, Eq, Debug, Clone)]
struct ReverseId {
    id: u64,
    count: u64,
}

impl PartialOrd for ReverseId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ReverseId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids: Vec<&str> = input.lines().collect();
    let mut map: HashMap<u64, u64> = HashMap::new();
    let mut vec = Vec::new();
    for id in ids {
        let id = id.parse::<u64>().expect("id unparseable");
        *map.entry(id).or_insert(0) += 1;
    }
    for (id, count) in map {
        let id = ReverseId { id, count };
        vec.push(id);
    }
    vec.sort_unstable();

    let top_three = vec.iter().take(3).fold(1, |acc, id| acc * id.id);
    Some(top_three)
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
