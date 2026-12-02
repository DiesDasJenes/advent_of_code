package org.aoc;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;

import org.junit.jupiter.api.Test;

class InputReaderTests {

	@Test
	void readLinesPutsEveryCharacterAtItsOwnIndexWithoutLineBreaks() {
		// colors.txt contains "roy\ngbv\n"
		assertArrayEquals(new char[] {'r', 'o', 'y', 'g', 'b', 'v'}, InputReader.readLines("colors.txt"));
	}

}
