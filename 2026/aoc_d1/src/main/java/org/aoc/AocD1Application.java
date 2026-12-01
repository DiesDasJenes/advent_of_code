package org.aoc;

import java.util.*;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@SpringBootApplication
public class AocD1Application {

	static long solvePart1(List<String> input) {
		var map = new HashMap<Long, Long>();
		collectOccurrenceCounts(input, map);

		List<Map.Entry<Long, Long>> highestToLowest = map.entrySet().stream()
				.sorted(Map.Entry.<Long, Long>comparingByValue().reversed())
				.toList();


		return highestToLowest.get(0).getKey() * highestToLowest.get(1).getKey() * highestToLowest.get(2).getKey();
	}

	static long solvePart2(List<String> input) {
		var map = new HashMap<Long, Long>();
		collectOccurrenceCounts(input, map);

		List<Map.Entry<Long, Long>> lowestToHighest = map.entrySet().stream()
				.sorted(Map.Entry.comparingByValue())
				.toList();


		return lowestToHighest.get(0).getKey() * lowestToHighest.get(1).getKey() * lowestToHighest.get(2).getKey();
	}

	private static void collectOccurrenceCounts(List<String> input, HashMap<Long, Long> map) {
		for (String line : input) {
			Long n = Long.parseLong(line);
			map.merge(n, 1L, Long::sum);
		}
	}

	static void main(String[] args) {
		SpringApplication.run(AocD1Application.class, args);

		List<String> input = InputReader.readLines("riddle_input_part1.txt");
		System.out.println("Part 1: " + solvePart1(input));
		System.out.println("Part 2: " + solvePart2(input));
	}

}
