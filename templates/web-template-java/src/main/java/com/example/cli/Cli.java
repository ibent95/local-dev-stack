package com.example.cli;

import com.example.commands.Make;
import com.example.commands.Migrate;

import java.util.Arrays;
import java.util.Locale;

/**
 * Command line entry point for development commands (run with the Maven exec
 * plugin):
 *
 *   mvn -q compile exec:java -Dexec.args="migrate"
 *   mvn -q compile exec:java -Dexec.args="make module billing"
 *
 * The web server itself is Tomcat (docker compose up -d --build).
 */
public final class Cli {

    private Cli() {
    }

    public static void main(String[] args) {
        String command = args.length == 0 ? "" : args[0].toLowerCase(Locale.ROOT);
        try {
            switch (command) {
                case "migrate" -> Migrate.run();
                case "make" -> Make.run(Arrays.copyOfRange(args, 1, args.length));
                case "serve" -> System.out.println(
                        "serve: the web app runs on Tomcat; use `docker compose up -d --build`");
                default -> {
                    System.err.println("usage: mvn exec:java -Dexec.args=\"<migrate|make <kind> <name>>\"");
                    System.exit(1);
                }
            }
        } catch (RuntimeException error) {
            System.err.println(error.getMessage());
            System.exit(1);
        }
    }
}
