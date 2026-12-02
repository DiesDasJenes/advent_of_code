package org.aoc;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Collectors;

public final class InputReader {

	private InputReader() {
	}

	public static List<String> readLines(String resourceName) {
		try (InputStream in = InputReader.class.getClassLoader().getResourceAsStream(resourceName)) {
			if (in == null) {
				throw new IllegalArgumentException("Resource not found on classpath: " + resourceName);
			}
			return new String(in.readAllBytes(), StandardCharsets.UTF_8)
					.lines()
					.filter(line -> !line.isBlank())
					.toList();
		} catch (IOException e) {
			throw new UncheckedIOException("Failed to read resource: " + resourceName, e);
		}
	}

	public static List<Color> readColors(String resourceName) {
		return readLines(resourceName).stream()
				.flatMap(line -> line.chars().mapToObj(c -> Color.fromChar((char) c)))
				.collect(Collectors.toCollection(ArrayList::new));
	}
}
