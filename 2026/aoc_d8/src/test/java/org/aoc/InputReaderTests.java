package org.aoc;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class InputReaderTests {



  @Test
  void readParsesEachLineIntoARecordComponent() {
    assertEquals(new PuzzleInput("abcdefgh", 42, 8), InputReader.read("puzzle.txt"));
  }

}
