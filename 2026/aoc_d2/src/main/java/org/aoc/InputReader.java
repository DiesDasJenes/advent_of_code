package org.aoc;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.stream.Collectors;

public final class InputReader {

	private InputReader() {
	}

	public static char[] readLines(String resourceName) {
		try (InputStream in = InputReader.class.getClassLoader().getResourceAsStream(resourceName)) {
			if (in == null) {
				throw new IllegalArgumentException("Resource not found on classpath: " + resourceName);
			}
			return new String(in.readAllBytes(), StandardCharsets.UTF_8)
					.lines()
					.filter(line -> !line.isBlank())
					.collect(Collectors.joining())
					.toCharArray();
		} catch (IOException e) {
			throw new UncheckedIOException("Failed to read resource: " + resourceName, e);
		}
	}

}
