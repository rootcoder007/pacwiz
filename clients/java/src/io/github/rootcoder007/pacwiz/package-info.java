/**
 * Java client for pacwiz, an AI package manager and research agent.
 *
 * <p>It starts the pacwiz program ({@code pacwiz serve}) and talks to it over MCP, JSON-RPC
 * lines on stdin and stdout, so a Java program can run R code in a lab and ask a model
 * research questions. Java 11 or later, no dependencies.
 *
 * <h2>The program</h2>
 *
 * <p>The client needs the pacwiz program: install it with the script in the project's README,
 * or set {@code PACWIZ_CORE} to its path.
 *
 * <h2>Running code</h2>
 *
 * <pre>{@code
 * try (Pacwiz p = new Pacwiz(true)) {                    // true: installs allowed, into the lab
 *     System.out.println(p.find("negative binomial mixed model").text);
 *     p.install("glmmTMB");
 *     System.out.println(p.run("packageVersion('glmmTMB')").text);
 *     System.out.println(p.run("stop('no')").isError);     // true
 * }
 * }</pre>
 *
 * <h2>Asking a model</h2>
 *
 * <pre>{@code
 * Map<?, ?> a = Pacwiz.que("Do lm() and glm() agree on mpg ~ wt?", null, false);
 * System.out.println(a.get("answer"));
 * }</pre>
 *
 * <p>The model runs its code in the operating system's sandbox. Models: Ollama on this or
 * another machine, Ollama Cloud, Anthropic, OpenAI, Google Gemini, DeepSeek, OpenRouter, any
 * OpenAI-compatible server, or Claude Code. {@code pacwiz setup} in a terminal sets a model
 * and keys once.
 *
 * <h2>Environment</h2>
 *
 * <ul>
 *   <li>{@code PACWIZ_CORE}: the pacwiz program; else {@code pacwiz} on {@code PATH}.
 *   <li>{@code PACWIZ_HOME}: where labs and settings are kept.
 *   <li>{@code PACWIZ_MODEL}: the model, as in {@link io.github.rootcoder007.pacwiz.Pacwiz#que}.
 * </ul>
 */
package io.github.rootcoder007.pacwiz;
