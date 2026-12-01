package org.aoc;

import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;

public class AocD1Application {

	private static final Comparator<Map.Entry<Long, Long>> BY_COUNT =
			Map.Entry.<Long, Long>comparingByValue().thenComparing(Map.Entry.comparingByKey());

	static long solvePart1(List<String> input) {
		return productOfFirstThree(countOccurrences(input), BY_COUNT.reversed());
	}

	static long solvePart2(List<String> input) {
		return productOfFirstThree(countOccurrences(input), BY_COUNT);
	}

	private static Map<Long, Long> countOccurrences(List<String> input) {
		return input.stream()
				.collect(Collectors.groupingBy(Long::parseLong, Collectors.counting()));
	}

	private static long productOfFirstThree(Map<Long, Long> counts, Comparator<Map.Entry<Long, Long>> order) {
		return counts.entrySet().stream()
				.sorted(order)
				.limit(3)
				.mapToLong(Map.Entry::getKey)
				.reduce(1, Math::multiplyExact);
	}

	static void main() {
		List<String> input = InputReader.readLines("input.txt");
		System.out.println("Part 1: " + solvePart1(input));
		System.out.println("Part 2: " + solvePart2(input));
	}

}
