mod file_reader;

fn is_safe(report: &Vec<i32>) -> bool {
    let mut iter = report.iter().peekable();

    let initial_orientation: bool = report.get(0) < report.get(1); // True is ascending

    while let Some(current) = iter.next() {
        if let Some(next) = iter.peek() {
            if current == *next {
                return false;
            }
            if current.abs_diff(**next) > 3 {
                return false;
            }
            if (*current < **next) != initial_orientation {
                return false;
            }
        }
    }
    true
}

fn check_for_out_of_range_steps(report: &Vec<i32>) -> bool {
    let mut iter = report.iter().peekable();
    while let Some(current) = iter.next() {
        if let Some(next) = iter.peek() {
            if current.abs_diff(**next) > 3 {
                return true;
            }
        }
    }

    false
}

fn check_for_duplicates(report: &Vec<i32>) -> bool {
    let mut copy = report.clone();
    copy.sort();
    let mut iter = copy.iter().peekable();
    while let Some(current) = iter.next() {
        if let Some(next) = iter.peek() {
            if current == *next {
                return false;
            }
        }
    }
    true
}

fn is_safe_with_dampener(report: &Vec<i32>) -> bool {
    if is_safe(report) {
        return true;
    }
    let original_vec = report.clone();
    if check_for_out_of_range_steps(report) {
        return false;
    }
    let mut is_corrected: bool = false;
    let mut safe: bool = false;
    let initial_orientation: Orientation = orientation(report);
    let mut corrected_unsafe_report = report.clone();

    if initial_orientation == Orientation::Unordered {
        corrected_unsafe_report = correct_orientation(report);
        let orientation_after_correction = orientation(&corrected_unsafe_report);
        safe = orientation_after_correction != Orientation::Unordered;
        is_corrected = true;
    }
    let mut iter = corrected_unsafe_report.iter().peekable();
    while let Some(current) = iter.next() {
        if let Some(next) = iter.peek() {
            if current == *next {
                if is_corrected {
                    return false;
                }
                let corrected_unsafe_report_with_duplicates = remove_duplicate_pair(report);
                println!(
                    "corrected_duplicate {:?}",
                    corrected_unsafe_report_with_duplicates
                );
                safe = check_for_duplicates(&corrected_unsafe_report_with_duplicates);
            }
        }
    }

    if !safe {
        println!("original  {:?}", original_vec);
        println!("corrected {:?}", corrected_unsafe_report);
        println!("is_c {:?}", is_corrected);
        println!("safe {:?}", safe);
    }
    safe
}

#[derive(Debug, PartialEq, Eq)]
enum Orientation {
    Ascending,
    Descending,
    Unordered,
}

fn orientation(vec: &[i32]) -> Orientation {
    if vec.is_sorted() {
        Orientation::Ascending
    } else if vec.iter().rev().is_sorted() {
        Orientation::Descending
    } else {
        Orientation::Unordered
    }
}

fn correct_orientation(unsafe_report: &Vec<i32>) -> Vec<i32> {
    let mut copy = unsafe_report.clone();
    let mut initial_orientation = orientation(&copy[..3]);

    if initial_orientation == Orientation::Unordered {
        let last_two = &copy[copy.len() - 2..];
        initial_orientation = orientation(last_two);
    }

    fn violates_orientation(
        current: i32,
        next: i32,
        orientation: &Orientation,
    ) -> bool {
        match orientation {
            Orientation::Ascending => current > next,
            Orientation::Descending => current < next,
            _ => false,
        }
    }

    let mut level: Option<usize> = None;
    for i in 0..unsafe_report.len() - 1 {
        let current = unsafe_report[i];
        let next = unsafe_report[i + 1];

        if violates_orientation(current, next, &initial_orientation) {
            level = Some(if i == 0 { i } else { i + 1 });
            break;
        }
    }

    // Remove the level if found
    if let Some(level) = level {
        copy.remove(level);
    }

    copy
}

fn remove_duplicate_pair(unsafe_report: &Vec<i32>) -> Vec<i32> {
    let mut level: Option<usize> = None;
    let mut copy = unsafe_report.clone();
    for i in 0..unsafe_report.len() - 1 {
        let current = unsafe_report.get(i).unwrap();
        let next = unsafe_report.get(i + 1).unwrap();
        if current == next {
            level = Some(i);
            break;
        }
    }
    if level.is_some() {
        copy.remove(level.unwrap());
    }

    copy
}

fn part1(path_to_puzzle_input: &str) -> u32 {
    match file_reader::read_file_as_lists_of_i32(path_to_puzzle_input) {
        Ok(reports) => reports
            .into_iter()
            .filter(|report| is_safe(&report))
            .count() as u32,
        Err(err) => {
            eprintln!("Error reading file: {}", err);
            0
        }
    }
}

fn part2(path_to_puzzle_input: &str) -> u32 {
    match file_reader::read_file_as_lists_of_i32(path_to_puzzle_input) {
        Ok(reports) => reports
            .into_iter()
            .filter(|report| is_safe_with_dampener(&report))
            .count() as u32,
        Err(err) => {
            eprintln!("Error reading file: {}", err);
            0
        }
    }
}

fn main() {
    let puzzle_input_path = "resources/puzzle_input.txt";
    println!("Part 1: {}", part1(puzzle_input_path)); // 326
    println!("Part 2: {}", part2(puzzle_input_path)); // 374
}

#[cfg(test)]
mod test {
    use crate::{
        correct_orientation, is_safe, is_safe_with_dampener, part1, part2, remove_duplicate_pair,
    };
    use rstest::rstest;

    #[test]
    fn should_return_correct_sum_for_test_puzzle_input_part_one() {
        let some_result = part1("resources/test_part_1.txt");

        assert_eq!(some_result, 2);
    }

    #[test]
    fn should_return_safe_when_report_is_decreasing_within_limit() {
        let actual = is_safe(&vec![7, 6, 4, 2, 1]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_return_safe_when_report_is_ascending_within_limit() {
        let actual = is_safe(&vec![1, 3, 6, 7, 9]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_return_unsafe_when_ascending_step_is_higher_than_three() {
        let actual = is_safe(&vec![1, 2, 7, 8, 9]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_when_descending_step_is_higher_than_three() {
        let actual = is_safe(&vec![10, 9, 8, 7, 1]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_without_decrease_or_increase() {
        let actual = is_safe(&vec![19, 20, 19, 18, 16, 13, 16, 16]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_without_decrease_or_increase_from_the_start() {
        let actual = is_safe(&vec![7, 7, 4, 2, 1]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_without_decrease_and_increase_in_report() {
        let actual = is_safe(&vec![1, 3, 2, 4, 5]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_remove_second_level_as_its_same_as_next_level() {
        let actual = remove_duplicate_pair(&vec![1, 4, 4, 5, 6, 7]);

        assert_eq!(actual, vec![1, 4, 5, 6, 7]);
    }

    #[test]
    fn should_remove_first_level_as_its_same_as_next_level() {
        let actual = remove_duplicate_pair(&vec![4, 4, 5, 6, 7]);

        assert_eq!(actual, vec![4, 5, 6, 7]);
    }

    #[test]
    fn should_remove_level_as_its_changing_orientation_and_label_report_as_safe() {
        let actual = is_safe_with_dampener(&vec![1, 2, 4, 5, 3, 6]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_remove_second_level_as_its_changing_orientation_and_label_report_as_safe() {
        let actual = is_safe_with_dampener(&vec![1, 3, 2, 4, 5]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_remove_first_level_as_its_changing_orientation_and_label_report_as_safe() {
        let actual = is_safe_with_dampener(&vec![78, 76, 77, 79, 80, 81, 83, 86]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_report_as_unsafe_even_with_orientation_change_when_limit_is_breached() {
        let actual = is_safe_with_dampener(&vec![1, 2, 4, 5, 1, 6]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_report_as_safe_correcting_duplicate() {
        let actual = is_safe_with_dampener(&vec![1, 2, 4, 5, 5, 6]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_label_corrected_but_still_unsafe_report_as_unsafe() {
        let cases = vec![vec![1, 3, 3, 4, 5, 9], vec![1, 2, 3, 1, 5, 9]];

        for case in cases {
            let actual = is_safe_with_dampener(&case);

            assert_eq!(actual, false);
        }
    }

    #[test]
    fn should_correct_asc_orientation() {
        let actual = correct_orientation(&vec![1, 3, 4, 5, 9]);

        assert_eq!(actual, vec![1, 3, 4, 5, 9]);
    }

    #[test]
    fn should_correct_asc_orientation_end_of_vec() {
        let actual = correct_orientation(&vec![1, 2, 3, 5, 4]);

        assert_eq!(actual, vec![1, 2, 3, 5]);
    }

    #[test]
    fn should_correct_only_one_asc_orientation() {
        let actual = correct_orientation(&vec![1, 2, 3, 5, 4, 6, 4, 7]);

        assert_eq!(actual, vec![1, 2, 3, 5, 6, 4, 7]);
    }

    #[test]
    fn should_correct_desc_orientation() {
        let actual = correct_orientation(&vec![9, 8, 7, 6, 5, 10, 4, 3]);

        assert_eq!(actual, vec![9, 8, 7, 6, 5, 4, 3]);
    }

    #[test]
    fn should_correct_desc_orientation_end_of_vec() {
        let actual = correct_orientation(&vec![9, 8, 7, 6, 5, 10]);

        assert_eq!(actual, vec![9, 8, 7, 6, 5]);
    }

    #[test]
    fn should_correct_only_one_desc_orientation() {
        let actual = correct_orientation(&vec![9, 8, 7, 6, 5, 10, 3, 2, 10]);

        assert_eq!(actual, vec![9, 8, 7, 6, 5, 3, 2, 10]);
    }

    // #[test]
    // fn should_return_correct_sum_for_part_2 () {

    //     let sum_of_indexes_of_invalid_games = part2("resources/test_part_1.txt");

    //     assert_eq!(sum_of_indexes_of_invalid_games, 2286);
    // }
}
