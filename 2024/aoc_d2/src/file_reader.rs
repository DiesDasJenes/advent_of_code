use std::fs::File;
use std::io;
use std::io::BufRead;

pub(crate) fn _read_file_as_list_of_string(file_path: &str) -> io::Result<Vec<String>> {
    let file = File::open(file_path)?;
    let reader = io::BufReader::new(file);
    let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;
    Ok(lines)
}

pub(crate) fn read_file_as_lists_of_i32(file_path: &str) -> io::Result<Vec<Vec<i32>>> {
    let file = File::open(file_path)?;
    let reader = io::BufReader::new(file);

    let numbers: Vec<Vec<i32>> = reader
        .lines() 
        .map(|line| {
            line.unwrap() 
                .split_whitespace() 
                .filter_map(|num| num.parse::<i32>().ok()) 
                .collect() 
        })
        .collect(); 

    Ok(numbers)
}

#[cfg(test)]
mod test {

    use rstest::rstest;

    use super::*;

    #[test]
    fn should_read_lines_to_list_of_u32 () {

        let some_result = read_file_as_lists_of_i32("resources/test_part_1.txt");

        assert_eq!(some_result.unwrap(), vec![vec![7,6,4,2,1],vec![1,2,7,8,9],vec![9,7,6,2,1],vec![1,3,2,4,5],vec![8,6,4,4,1],vec![1,3,6,7,9]]);
    }
    
    // #[test]
    // fn should_return_correct_sum_for_part_2 () {

    //     let sum_of_indexes_of_invalid_games = part2("resources/test_part_1.txt");

    //     assert_eq!(sum_of_indexes_of_invalid_games, 2286);
    // }



}
