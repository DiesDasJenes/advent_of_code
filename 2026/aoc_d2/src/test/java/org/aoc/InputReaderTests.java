package org.aoc;

import static org.aoc.Color.*;
import static org.junit.jupiter.api.Assertions.assertEquals;

import java.util.List;
import org.junit.jupiter.api.Test;

class InputReaderTests {

	@Test
	void readColorsTurnsEveryCharacterIntoAColorWithoutLineBreaks() {
		// colors.txt contains "roy\ngbv\n"
		assertEquals(List.of(RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET), InputReader.readColors("colors.txt"));
	}

}
