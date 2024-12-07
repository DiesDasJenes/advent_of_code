mod file_reader;

fn is_safe(report: &Vec<i32>) -> bool {
    
    false
}

fn process_line(line: &Vec<i32>) -> u32 {
    0
}

fn part1(path_to_puzzle_input: &str) -> u32 {
    match file_reader::read_file_as_lists_of_i32(path_to_puzzle_input) {
        Ok(lines) => lines.into_iter().map(|line| process_line(&line)).sum(),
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
    
    use rstest::rstest;

    use crate::{part1, part2, is_safe};
    
    
    
    #[test]
    fn should_return_correct_sum_for_part_1 () {
       
        let some_result = part1("resources/test_part_1.txt");

        assert_eq!(some_result, 2);
    }

    #[test]
    fn should_return_true_when_report_is_safe () {

        let actual = is_safe(&vec![7,6,4,2,1]);

        assert_eq!(actual, true);
    }

    // #[test]
    // fn should_return_correct_sum_for_part_2 () {
       
    //     let sum_of_indexes_of_invalid_games = part2("resources/test_part_1.txt");

    //     assert_eq!(sum_of_indexes_of_invalid_games, 2286);
    // }
    

    
}
