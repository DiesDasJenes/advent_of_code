package org.aoc;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;
import org.junit.jupiter.api.Test;

class AocD1ApplicationTests {

	// Counts: 5→4x, 3→3x, 7→2x, 2→2x, 11→1x
	// TODO: replace with the example input from the puzzle text and its expected answers
	private static final List<String> EXAMPLE = List.of(
			"5", "3", "7", "5", "2", "3", "5", "11", "7", "3", "2", "5");

	@Test
	void part1MultipliesTheThreeMostFrequentNumbers() {
		// 5 (4x), 3 (3x), then 7 beats 2 on the tie (2x each, higher number first when reversed)
		assertEquals(5 * 3 * 7, AocD1Application.solvePart1(EXAMPLE));
	}

	@Test
	void part2MultipliesTheThreeLeastFrequentNumbers() {
		// 11 (1x), then 2 beats 7 on the tie (2x each, lower number first)
		assertEquals(11 * 2 * 7, AocD1Application.solvePart2(EXAMPLE));
	}

}
