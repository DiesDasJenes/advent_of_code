package org.aoc;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.Map;
import java.util.stream.Collectors;

public final class InputReader {

	private InputReader() {
	}

	public static PuzzleInput read(String resourceName) {
		try (InputStream in = InputReader.class.getClassLoader().getResourceAsStream(resourceName)) {
			if (in == null) {
				throw new IllegalArgumentException("Resource not found on classpath: " + resourceName);
			}
			Map<String, String> fields = new String(in.readAllBytes(), StandardCharsets.UTF_8)
					.lines()
					.filter(line -> !line.isBlank())
					.map(line -> line.split(":", 2))
					.collect(Collectors.toMap(kv -> kv[0].strip(), kv -> kv[1].strip()));
			return new PuzzleInput(
					fields.get("Seed"),
					Integer.parseInt(fields.get("Password start")),
					Integer.parseInt(fields.get("Password length")));
		} catch (IOException e) {
			throw new UncheckedIOException("Failed to read resource: " + resourceName, e);
		}
	}
}
