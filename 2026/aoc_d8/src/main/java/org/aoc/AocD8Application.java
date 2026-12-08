package org.aoc;

public class AocD8Application {

  static String solvePart1(PuzzleInput input) {
    return findPassword(input.seed(), input.passwordStart(), input.passwordLength());
  }

  static String findPassword(String seed, long passwordStart, long passwordLength) {
    StringBuilder password = new StringBuilder();
    long firstPosition = passwordStart - 1;
    for (long offset = 0; offset < passwordLength; offset++) {
      password.append(charAt(seed, firstPosition + offset));
    }
    return password.toString();
  }

  static char charAt(String seed, long position) {
    long seedLength = seed.length();

    while (position >= seedLength) {
      long step = 0;
      while (blockStart(step + 1, seedLength) <= position) {
        step++;
      }
      long indexInBlock = position - blockStart(step, seedLength);
      position = 2 * step - indexInBlock;
    }

    return seed.charAt((int) position);
  }

  static long blockStart(long step, long seedLength) {
    return seedLength + step * (step + 1) / 2;
  }

  static String solvePart2(PuzzleInput input) {
    long passwordStart = input.passwordStart() + 100000000000000L;
    return findPassword(input.seed(), passwordStart, input.passwordLength());
  }

  static void main() {
    PuzzleInput input = InputReader.read("input.txt");
    System.out.println("Part 1: " + solvePart1(input));
    System.out.println("Part 2: " + solvePart2(input));
  }
}
