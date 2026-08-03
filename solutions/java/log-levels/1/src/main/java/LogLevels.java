public class LogLevels {

    public static String message(String logLine) {
        String[] partes = logLine.split(": ");

        return partes[1].trim();
    }

    public static String logLevel(String logLine) {

        if (logLine.contains("ERROR")) {
            return "error";
        } else if (logLine.contains("WARNING")) {
            return "warning";
        } else {
            return "info";

        }
    }

    public static String reformat(String logLine) {

        if (logLine.contains("ERROR")) {
            String[] partes = logLine.split(": ");
            return partes[1].trim() + " (error)";
        } else if (logLine.contains("WARNING")) {
            String[] partes = logLine.split(": ");

            return partes[1].trim() + " (warning)";
        } else {
            String[] partes = logLine.split(": ");

            return partes[1].trim()+" (info)";

        }
    }
}
