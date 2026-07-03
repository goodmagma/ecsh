import java.io.BufferedReader;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;
import java.util.Properties;
import java.util.Scanner;
import java.util.Collections;


/**
 * AWS ECS Shell automate SSH login on ECS.
 * Require installation of AWS ECS tools.
 *
 * javac Ecsh.java
 * java Ecsh
*/
public class Ecsh {

	private static final String VERSION = "v1.4.0";

	private static final String DEFAULT_PROFILE = "default";
	private static final String DEFAULT_SHELL = "/bin/sh";

	private static final boolean IS_WINDOWS =
		System.getProperty("os.name").toLowerCase().startsWith("windows");

	private final Scanner inputScanner;
	private final Properties configurations = new Properties();
	private final String configFilePath;
	private String profile;
	private String cluster;


	/**
	 * Constructor
	 *
	 * @param profile
	 */
	public Ecsh(String profile) {
		inputScanner = new Scanner(System.in);
		configFilePath = System.getProperty("user.home")
			+ System.getProperty("file.separator") + ".ecsh";
		this.profile = profile;

		// Register a single shutdown hook to clean up resources
		Runtime.getRuntime().addShutdownHook(new Thread(this::closeScanner));

		loadConfigurations();
	}


	private void closeScanner() {
		if (inputScanner != null) {
			inputScanner.close();
		}
	}


	/**
	 * Return the configuration file path under USER_HOME/.ecsh
	*/
	public String getConfigurationFilePath() {
		return configFilePath;
	}


	/**
	 * Load configurations
	*/
	public void loadConfigurations() {
		try (InputStream is = new FileInputStream(configFilePath)) {
			configurations.load(is);

			System.out.println("Loading configuration file " + configFilePath);

			if (profile != null) {
				cluster = configurations.getProperty(profile + ".cluster");
			}
		} catch (IOException e) {
			// Missing/unreadable config: treated as empty configuration
		}

		if (profile != null && cluster == null) {
			System.out.println("No profile with name '" + profile + "' found. Exit.");
			System.exit(1);
		}
	}


	/**
	 * Store configurations
	*/
	public void storeConfigurations(String profile, String cluster) {
		try (OutputStream os = new FileOutputStream(configFilePath)) {
			configurations.setProperty(profile + ".cluster", cluster);
			configurations.store(os, null);

			System.out.println("Saving Configuration file " + configFilePath);
		} catch (IOException e) {
			System.err.println("Cannot save configuration file " + configFilePath + ": " + e.getMessage());
		}
	}


	/**
	 * Run OS command
	 *
	 * @param command The command to run
	 * @param async If true, run the command asynchronously
	*/
	private String runCommand(String command, boolean async) throws Exception {
		ProcessBuilder builder = new ProcessBuilder();
		builder.redirectErrorStream(true);

		if (IS_WINDOWS) {
			builder.command("cmd.exe", "/c", command);
		} else {
			builder.command("sh", "-c", command);
		}

		System.out.println("Running command:\n" + command);

		if (async) {
			new Thread(() -> {
				try {
					builder.start().waitFor();
				} catch (IOException | InterruptedException e) {
					e.printStackTrace();
				}
			}).start();

			return "Command is running asynchronously.";
		}

		Process process = builder.start();

		StringBuilder commandOutput = new StringBuilder();
		try (BufferedReader reader = new BufferedReader(
				new InputStreamReader(process.getInputStream()))) {
			String line;
			while ((line = reader.readLine()) != null) {
				commandOutput.append(line).append("\n");
			}
		}

		return commandOutput.toString();
	}


	/**
	 * Parses a given string as Arn and return the resource
	 *
	 * @param arn - A string containing an ARN.
	 */
	public String getArnResource(String arn) {
		if (arn == null) {
			return null;
		}

		return arn.substring(arn.lastIndexOf('/') + 1);
	}


	/**
	 * Run an `aws ecs list-*` command and return the sorted, non-empty
	 * resource names extracted from each output line.
	 */
	private List<String> listResources(String command) throws Exception {
		List<String> resources = new ArrayList<>();

		for (String rawLine : runCommand(command, false).split("\n")) {
			String resource = getArnResource(rawLine);
			if (resource != null && !resource.isEmpty()) {
				resources.add(resource);
			}
		}

		Collections.sort(resources);

		return resources;
	}


	/**
	 * Read User choice
	 *
	 * @param message
	 * @param maxValue max number allowed
	*/
	public int readChoice(String message, int maxValue) throws Exception {
		while (true) {
			System.out.print(message + " (1-" + maxValue + "): ");

			try {
				int choice = Integer.parseInt(inputScanner.nextLine());

				if (choice >= 1 && choice <= maxValue) {
					return choice;
				}

				System.err.println("Please enter a number between 1 and " + maxValue);
			} catch (NumberFormatException e) {
				System.err.println("Please enter a number between 1 and " + maxValue);
			} catch (Exception e) {
				System.exit(1);
			}
		}
	}


	/**
	 * Read User text
	 *
	 * @param message
	 * @param defaultValue
	 * @return
	 * @throws Exception
	 */
	public String readText(String message, String defaultValue) throws Exception {
		while (true) {
			if (defaultValue != null) {
				System.out.print(message + "[" + defaultValue + "]: ");
			} else {
				System.out.print(message + ": ");
			}

			try {
				String text = inputScanner.nextLine();

				if (text.isEmpty()) {
					if (defaultValue != null) {
						return defaultValue;
					}
					continue;
				}

				return text;
			} catch (Exception e) {
				System.exit(1);
			}
		}
	}


	/**
	 * Handle help
	*/
	public void handleHelp() {
		System.out.println("Usage: ecsh [--options] [profile]");
		System.out.println("Where options are:");
		System.out.println("    --help:       This help");
		System.out.println("    --configure:  Configure wizard");
		System.out.println("    --list:       List saved profiles");
		System.out.println("");

		System.exit(0);
	}


	/**
	 * Handle List: show a numbered list of the profiles saved in the .ecsh
	 * config file, let the user pick one and start it.
	*/
	public void handleList() throws Exception {
		List<String> profiles = new ArrayList<>();

		for (String key : configurations.stringPropertyNames()) {
			if (key.endsWith(".cluster")) {
				profiles.add(key.substring(0, key.length() - ".cluster".length()));
			}
		}

		Collections.sort(profiles);

		if (profiles.isEmpty()) {
			System.out.println("No profiles saved in " + configFilePath);
			System.exit(0);
		}

		System.out.println("Saved profiles in " + configFilePath + ":");
		for (int idx = 0; idx < profiles.size(); idx++) {
			String name = profiles.get(idx);
			System.out.println((idx + 1) + ") " + name + " -> " + configurations.getProperty(name + ".cluster"));
		}

		profile = profiles.get(readChoice("Select Profile", profiles.size()) - 1);
		cluster = configurations.getProperty(profile + ".cluster");

		handle();
	}


	/**
	 * Handle Configure
	*/
	public void handleConfigure() throws Exception {
		String profile = readText("Profile name", DEFAULT_PROFILE);
		String cluster = readText("Cluster name", null);

		storeConfigurations(profile, cluster);

		System.exit(0);
	}


	/**
	 * Handle Job
	*/
	public void handle() throws Exception {
		System.out.println("Connect to Cluster: " + cluster);

		// Get list of Services
		List<String> services = listResources(String.format(
			"aws ecs list-services --output text --profile %s --cluster %s",
			profile, cluster));

		for (int idx = 0; idx < services.size(); idx++) {
			System.out.println((idx + 1) + ") " + services.get(idx));
		}

		String serviceName = services.get(readChoice("Select Service", services.size()) - 1);

		// Get list of Tasks
		List<String> tasks = listResources(String.format(
			"aws ecs list-tasks --output text --profile %s --cluster %s --service-name %s",
			profile, cluster, serviceName));

		if (tasks.isEmpty()) {
			System.out.println("No task running, exit.");
			System.exit(0);
		}

		for (int idx = 0; idx < tasks.size(); idx++) {
			System.out.println((idx + 1) + ") " + tasks.get(idx));
		}

		int choice = tasks.size() > 1 ? readChoice("Select Task", tasks.size()) : 1;
		String taskId = tasks.get(choice - 1);

		String launcher = IS_WINDOWS ? "start" : "xterm -e";
		String command = String.format(
			"%s aws ecs execute-command --profile %s --cluster %s --task %s --interactive --command \"%s\"",
			launcher, profile, cluster, taskId, DEFAULT_SHELL);

		runCommand(command, true);

		System.out.println("Launching shell...");

		// Give the launched terminal time to start before releasing stdin
		Thread.sleep(3000);

		inputScanner.close();
	}


	/**
	 * Main application entry point
	 *
	 * @param args
	 */
	public static void main(String[] args) throws Exception {
		System.out.println("AWS ECS Shell - " + VERSION);
		System.out.println("");

		String selectedProfile = DEFAULT_PROFILE;

		if (args != null && args.length > 0) {
			if ("--help".equals(args[0])) {
				new Ecsh(null).handleHelp();
				return;
			} else if ("--configure".equals(args[0])) {
				new Ecsh(null).handleConfigure();
				return;
			} else if ("--list".equals(args[0])) {
				new Ecsh(null).handleList();
				return;
			} else {
				selectedProfile = args[0];
			}
		}

		new Ecsh(selectedProfile).handle();
	}
}
