import ghidra.app.util.headless.HeadlessScript;

// Pre-script: turn off auto-analysis for this headless session so that
// -process on the already-analyzed program goes straight to postScripts.
public class SkipAnalysisScript extends HeadlessScript {
    @Override
    public void run() throws Exception {
        enableHeadlessAnalysis(false);
        println("headless analysis disabled for this session");
    }
}
