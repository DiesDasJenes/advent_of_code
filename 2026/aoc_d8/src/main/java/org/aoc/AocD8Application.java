package org.aoc;

public class AocD8Application {

  static String solvePart1(PuzzleInput input) {
    return getPassword(
        input, createPassword(input.passwordStart(), input.passwordLength(), input.seed()));
  }

  private static StringBuilder createPassword(long passwordStart, long passwordLength, String seed) {
    StringBuilder result = new StringBuilder().append(seed);
    int stepCounter = 0;

    do {
      String substring = result.substring(stepCounter, (2*stepCounter) + 1);
      StringBuilder reversed = new StringBuilder().append(substring).reverse();
      result.append(reversed);
      stepCounter++;
    } while (result.length() < passwordStart + passwordLength);
    return result;
  }

  private static String getPassword(PuzzleInput input, StringBuilder result) {
    return result.substring(input.passwordStart()-1, input.passwordStart()-1 + input.passwordLength());
  }

  static String solvePart2(PuzzleInput input) {
    long passwordStart = input.passwordStart() + 100000000000000L;
    int seedLength = input.seed().length();

    return "";
  }

  static void main() {
    PuzzleInput input = InputReader.read("input.txt");
    System.out.println("Part 1: " + solvePart1(input));
    System.out.println("Part 2: " + solvePart2(input));
  }
}
