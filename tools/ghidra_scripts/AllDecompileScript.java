import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.util.task.ConsoleTaskMonitor;

import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.CompletionService;
import java.util.concurrent.ExecutorCompletionService;
import java.util.concurrent.Executors;

// Decompile EVERY non-external function in the program, in parallel.
// Args: <outDir> <threads> <timeoutSecPerFunction>
// Output is sharded by first two hex chars of the address; files that already
// exist (flat, from IonDecompileScript runs) are skipped.
public class AllDecompileScript extends GhidraScript {
    private String outDirStr;
    private int timeoutSec;
    private final ThreadLocal<DecompInterface> tls = new ThreadLocal<>();

    private DecompInterface decompForThread() {
        DecompInterface d = tls.get();
        if (d == null) {
            d = new DecompInterface();
            d.openProgram(currentProgram);
            tls.set(d);
        }
        return d;
    }

    private String process(Function fn) {
        long t0 = System.nanoTime();
        String entry = fn.getEntryPoint().toString();
        String fname = entry.replaceAll("[^A-Za-z0-9_.-]", "_") + "_" +
                fn.getName().replaceAll("[^A-Za-z0-9_.-]", "_") + ".c";
        String shard = entry.length() >= 2 ? entry.substring(entry.length() - 2, entry.length() - 1) : "00";
        // shard by first two chars of the hex address string (e.g. "14")
        String bare = entry.replaceAll("[^0-9A-Fa-f]", "");
        if (bare.length() >= 2) shard = bare.substring(0, 2);
        File dir = new File(outDirStr, shard);
        File outFile = new File(dir, fname);
        File legacy = new File(outDirStr, fname);
        if (outFile.exists() || legacy.exists()) {
            return entry + "\t" + fn.getName() + "\tSKIP_EXISTS\t0";
        }
        try {
            DecompileResults res = decompForThread().decompileFunction(fn, timeoutSec, new ConsoleTaskMonitor());
            double secs = (System.nanoTime() - t0) / 1e9;
            if (res != null && res.decompileCompleted() && res.getDecompiledFunction() != null) {
                dir.mkdirs();
                PrintWriter w = new PrintWriter(new FileWriter(outFile));
                w.println("// " + entry + " " + fn.getName() + " size=" + fn.getBody().getNumAddresses());
                w.println("// signature: " + fn.getSignature());
                w.print(res.getDecompiledFunction().getC());
                w.close();
                return entry + "\t" + fn.getName() + "\tOK\t" + String.format("%.2f", secs);
            }
            return entry + "\t" + fn.getName() + "\tFAIL\t" + String.format("%.2f", secs) + " " +
                    (res == null ? "null" : res.getErrorMessage());
        } catch (Exception e) {
            return entry + "\t" + fn.getName() + "\tEXCEPTION\t" + e.getMessage();
        }
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        outDirStr = args.length > 0 ? args[0] : "native/decompiled_all";
        int threads = args.length > 1 ? Integer.parseInt(args[1]) : 8;
        timeoutSec = args.length > 2 ? Integer.parseInt(args[2]) : 60;
        new File(outDirStr).mkdirs();

        List<Function> all = new ArrayList<>();
        FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
        while (it.hasNext()) all.add(it.next());
        println("ALLDECOMP total functions=" + all.size() + " threads=" + threads + " timeout=" + timeoutSec);

        PrintWriter manifest = new PrintWriter(new FileWriter(new File(outDirStr, "_manifest_all.tsv")));
        manifest.println("address\tname\tstatus\tinfo");

        List<Function> todo = new ArrayList<>();
        int external = 0;
        for (Function fn : all) {
            String space = fn.getEntryPoint().getAddressSpace().getName();
            if ("EXTERNAL".equals(space)) {
                external++;
                manifest.println(fn.getEntryPoint() + "\t" + fn.getName() + "\tSKIP_EXTERNAL\t");
            } else {
                todo.add(fn);
            }
        }
        manifest.flush();
        println("ALLDECOMP external skipped=" + external + " todo=" + todo.size());

        java.util.concurrent.ExecutorService pool = Executors.newFixedThreadPool(threads);
        CompletionService<String> cs = new ExecutorCompletionService<>(pool);
        for (Function fn : todo) {
            cs.submit((Callable<String>) () -> process(fn));
        }
        int done = 0, ok = 0, fail = 0, skip = 0;
        for (int i = 0; i < todo.size(); i++) {
            String line;
            try {
                line = cs.take().get();
            } catch (Exception e) {
                line = "ERR\t\tEXCEPTION\t" + e.getMessage();
            }
            manifest.println(line);
            manifest.flush();
            done++;
            if (line.contains("\tOK\t")) ok++;
            else if (line.contains("\tFAIL\t") || line.contains("\tEXCEPTION\t")) fail++;
            else if (line.contains("\tSKIP_EXISTS\t")) skip++;
            if (done % 1000 == 0) println("ALLDECOMP progress done=" + done + " ok=" + ok + " skip=" + skip + " fail=" + fail);
        }
        pool.shutdown();
        manifest.close();
        println("ALLDECOMP DONE done=" + done + " ok=" + ok + " skip=" + skip + " fail=" + fail + " external=" + external);
    }
}
