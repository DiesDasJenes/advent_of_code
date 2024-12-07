mod file_reader;

fn is_safe(report: &Vec<i32>) -> bool {
    let mut iter = report.iter().peekable();
    
    let initial_orientation:bool = report.get(0) < report.get(1);  // True is ascending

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

fn part1(path_to_puzzle_input: &str) -> u32 {
    match file_reader::read_file_as_lists_of_i32(path_to_puzzle_input) {
        Ok(reports) => reports.into_iter().filter(|report| is_safe(&report)).count() as u32,
        Err(err) => {
            eprintln!("Error reading file: {}", err);
            0
        }
    }
}

fn part2(_path_to_puzzle_input: &str) -> u32 {
    // Add your implementation for part 2 here
    // Return the result
    0
}

fn main() {
    let puzzle_input_path = "resources/puzzle_input.txt";
    println!("Part 1: {}", part1(puzzle_input_path));
    // Uncomment the line below when you have implemented part 2
    // println!("Part 2: {}", part2(puzzle_input_path));
}


#[cfg(test)]
mod test {
    
    use crate::{part1, part2, is_safe};
    
    #[test]
    fn should_return_correct_sum_for_test_puzzle_input_part_one () {
       
        let some_result = part1("resources/test_part_1.txt");
    
        assert_eq!(some_result, 2);
    }
    
    #[test]
    fn should_return_safe_when_report_is_decreasing_within_limit () {

        let actual = is_safe(&vec![7,6,4,2,1]);

        assert_eq!(actual, true);
    }

    #[test]
    fn should_return_safe_when_report_is_ascending_within_limit() {

        let actual = is_safe(&vec![1,3,6,7,9]);

        assert_eq!(actual, true);
    }
    
    
    #[test]
    fn should_return_unsafe_when_ascending_step_is_higher_than_three() {

        let actual = is_safe(&vec![1,2,7,8,9]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_when_descending_step_is_higher_than_three() {

        let actual = is_safe(&vec![10,9,8,7,1]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_without_decrease_or_increase () {

        let actual = is_safe(&vec![19,20,19,18,16,13,16,16]);

        assert_eq!(actual, false);
    }

    #[test]
    fn should_return_unsafe_without_decrease_or_increase_from_the_start () {

        let actual = is_safe(&vec![7,7,4,2,1]);

        assert_eq!(actual, false);
    }
    

    #[test]
    fn should_return_unsafe_without_decrease_and_increase_in_report () {

        let actual = is_safe(&vec![1,3,2,4,5]);

        assert_eq!(actual, false);
    }

    // #[test]
    // fn should_return_correct_sum_for_part_2 () {
       
    //     let sum_of_indexes_of_invalid_games = part2("resources/test_part_1.txt");

    //     assert_eq!(sum_of_indexes_of_invalid_games, 2286);
    // }
    

    
}
