package org.aoc;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Disabled;
import org.junit.jupiter.api.Test;

class AocD8ApplicationTests {

	private static final PuzzleInput EXAMPLE = new PuzzleInput("", 0, 0);

	@Test
	void shouldSolvePart1() {
		PuzzleInput puzzleInput = new PuzzleInput("abcde", 60, 8);
		assertEquals("dceacbed", AocD8Application.solvePart1(puzzleInput));
	}

	@Disabled("TODO: fill in example and expected answer")
	@Test
	void part2() {
		PuzzleInput puzzleInput = new PuzzleInput("abcde", 60, 8);
		assertEquals("edebcaac", AocD8Application.solvePart2(puzzleInput));
	}

}
