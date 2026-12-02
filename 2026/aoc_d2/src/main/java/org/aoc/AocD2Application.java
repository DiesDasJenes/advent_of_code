package org.aoc;

import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;

public class AocD2Application {

  	record runResult (int distance, int startPosition) {}
	static final String RING = "roygbv";
	static final String ORDER = "rvbgyo";

  static long solvePart1(char[] input) {
    int startPosition = 0;
    long totalDistance = 0;
	  for (char c : input) {
		  var result = findDistance(startPosition, c);
		  totalDistance += result.distance;
		  startPosition = result.startPosition;
	  }

    return totalDistance;
  }

  static long solvePart2(char[] input) {
	  int[] counts = new int[6];
	  for (char c : input) {
		  counts[RING.indexOf(c)]++;
	  }
	  long total = 0;
	  int pos = 0;
	  for (char c : ORDER.toCharArray()) {
		  int idx = RING.indexOf(c);
		  int n = counts[idx];
		  if (n == 0) continue;
		  total += distance(pos, idx) + 6L * (n - 1);
		  pos = idx;
	  }
	  return total;
  }

  static void main() {
    char[] chars = InputReader.readLines("input.txt");
    System.out.println("Part 1: " + solvePart1(chars));
    System.out.println("Part 2: " + solvePart2(chars));
  }

	static int distance(int from, int to) {
		int d = ((to - from) % 6 + 6) % 6;
		return d == 0 ? 6 : d;
	}

  static runResult findDistance(int startPosition, char destination) {
    char[] map = ORDER.toCharArray();
    int step = 0;
    int i;
    do {
      step++;
      i = (startPosition + step) % map.length;
    } while (map[i] != destination);
    return new runResult(step, i);
  }
}
