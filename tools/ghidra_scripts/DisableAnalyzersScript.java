import ghidra.app.plugin.core.analysis.AutoAnalysisManager;
import ghidra.app.script.GhidraScript;
import ghidra.app.services.Analyzer;
import ghidra.framework.options.Options;

// Pre-script: disable memory-hungry analyzers that OOM on this 59 MB binary
// (Address Table creates gigantic jump-table data; Decompiler Switch runs the
// decompiler during analysis; Stack is recomputable by the decompiler later).
public class DisableAnalyzersScript extends GhidraScript {
    @Override
    public void run() throws Exception {
        AutoAnalysisManager manager = AutoAnalysisManager.getAnalysisManager(currentProgram);
        manager.initializeOptions();
        Options opts = currentProgram.getOptions("Analyzers");
        String[] names = {
            "Create Address Tables",
            "Address Table",
            "Decompiler Switch Analyzer",
            "Decompiler Switch Analysis",
            "Stack Analyzer",
            "Stack"
        };
        for (String n : names) {
            Analyzer a = null;
            try { a = manager.getAnalyzer(n); } catch (Exception e) { /* ignore */ }
            println("analyzer lookup '" + n + "' -> " + (a == null ? "null" : a.getName()));
            try {
                opts.setBoolean(n, false);
                println("set Analyzers." + n + " = false");
            } catch (Exception e) {
                println("cannot set '" + n + "': " + e);
            }
        }
        try {
            for (String on : opts.getOptionNames()) {
                String v;
                try { v = String.valueOf(opts.getBoolean(on, false)); }
                catch (Exception e) { v = "<" + e.getMessage() + ">"; }
                println("OPT " + on + " = " + v);
            }
        } catch (Exception e) {
            println("option dump failed: " + e);
        }
    }
}
