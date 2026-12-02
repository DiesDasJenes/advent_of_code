package org.aoc;

public enum Color {
	RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET;

	public static Color fromChar(char c) {
		return switch (Character.toLowerCase(c)) {
			case 'r' -> RED;
			case 'o' -> ORANGE;
			case 'y' -> YELLOW;
			case 'g' -> GREEN;
			case 'b' -> BLUE;
			case 'v' -> VIOLET;
			default -> throw new IllegalArgumentException("Unknown color: " + c);
		};
	}
}
