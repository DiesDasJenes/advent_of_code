package org.aoc;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Disabled;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

class AocD2ApplicationTests {

	@ParameterizedTest
	@CsvSource({
			"obbvb,	 16",
			"roygbv, 11",
			"vbgyor, 30",
			"vvvvvv, 35",
	})
	void part1(String instructions, long expected) {
		assertEquals(expected, AocD2Application.solvePart1(instructions.toCharArray()));
	}

	@ParameterizedTest
	@CsvSource({
			"rybryb, 32",
			"vrvbvg, 33",
			"groovyyoyo, 55",
			"roygbvroygbvroygbv, 103",
	})
	void part2(String instructions, long expected) {
		assertEquals(expected, AocD2Application.solvePart2(instructions.toCharArray()));
	}

}
