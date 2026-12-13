import ghidra.app.script.GhidraScript;
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.symbol.Reference;
import ghidra.util.task.ConsoleTaskMonitor;

import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Pattern;

// Decompile every function that is ION-related: name contains "ION", or it
// references (data or code) a defined string that looks like an ION class /
// method / source path. Also dumps a full function listing for all functions.
public class IonDecompileScript extends GhidraScript {
    private static final Pattern ION_TOKEN = Pattern.compile("(?<![A-Za-z0-9_])([A-Z]?ION[A-Z][A-Za-z0-9_]*)");
    private static final Pattern ION_PATH = Pattern.compile("NeoION|\\\\IONBranch\\\\|/Script/IONBranch");

    private boolean ionLike(String s) {
        if (s == null) return false;
        if (ION_PATH.matcher(s).find()) return true;
        if (ION_TOKEN.matcher(s).find()) return true;
        int cc = s.indexOf("::");
        if (cc > 0 && s.substring(0, cc).contains("ION")) return true;
        return false;
    }

    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        String outDir = args.length > 0 ? args[0] : "native/decompiled";
        String mode = args.length > 1 ? args[1] : "";
        int decompTimeout = args.length > 2 ? Integer.parseInt(args[2]) : 60;
        File out = new File(outDir);
        out.mkdirs();

        // 1) seed string addresses
        Set<Address> seeds = new HashSet<>();
        int nStr = 0;
        DataIterator dit = currentProgram.getListing().getDefinedData(true);
        for (Data dd : dit) {
            Object v = dd.getValue();
            if (v instanceof String && ionLike((String) v)) {
                seeds.add(dd.getAddress());
                nStr++;
            }
        }
        println("ION seed strings: " + nStr);

        // 1b) functions referencing seed strings (backwards from seeds: efficient)
        Set<Function> seedRefFuncs = new HashSet<>();
        for (Address s : seeds) {
            for (Reference r : currentProgram.getReferenceManager().getReferencesTo(s)) {
                Function f = currentProgram.getFunctionManager().getFunctionContaining(r.getFromAddress());
                if (f != null) seedRefFuncs.add(f);
            }
        }
        println("functions referencing ION seeds: " + seedRefFuncs.size());

        // 2) full function listing + selection
        List<Function> all = new ArrayList<>();
        FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
        while (it.hasNext()) all.add(it.next());
        println("total functions: " + all.size());

        PrintWriter listing = new PrintWriter(new FileWriter(new File(out, "_functions_all.tsv")));
        listing.println("address\tname\tsize\tsignature");
        List<Function> selected = new ArrayList<>();
        int named = 0, seedRef = 0;
        for (Function fn : all) {
            listing.println(fn.getEntryPoint() + "\t" + fn.getName() + "\t" +
                    fn.getBody().getNumAddresses() + "\t" + fn.getSignature());
            boolean isIon = fn.getName().contains("ION");
            boolean refsSeed = seedRefFuncs.contains(fn);
            if (isIon) named++;
            if (refsSeed) seedRef++;
            if (isIon || refsSeed) selected.add(fn);
        }
        listing.close();
        println("selected: " + selected.size() + " (named ION=" + named + ", seed-ref=" + seedRef + ")");
        if (mode.equals("expandboth")) {
            Set<Function> withCallers = new HashSet<>(selected);
            for (Function fn : selected) {
                try {
                    for (Function caller : fn.getCallingFunctions(new ConsoleTaskMonitor())) withCallers.add(caller);
                } catch (Exception e) { /* ignore */ }
            }
            selected = new ArrayList<>(withCallers);
            println("expandboth callers stage: " + selected.size());
        }
        if (mode.equals("expand1") || mode.equals("expandboth")) {
            Set<Function> expanded = new HashSet<>(selected);
            for (Function fn : selected) {
                try {
                    for (Function callee : fn.getCalledFunctions(new ConsoleTaskMonitor())) {
                        expanded.add(callee);
                    }
                } catch (Exception e) { /* ignore */ }
            }
            List<Function> before = new ArrayList<>(selected);
            selected = new ArrayList<>(expanded);
            // deterministic order by entry point
            selected.sort((a, b) -> a.getEntryPoint().compareTo(b.getEntryPoint()));
            println("expand1: " + before.size() + " -> " + selected.size());
        }

        if (mode.equals("countcallers")) {
            Set<Function> withCallers = new HashSet<>(selected);
            for (Function fn : selected) {
                try {
                    for (Function caller : fn.getCallingFunctions(new ConsoleTaskMonitor())) withCallers.add(caller);
                } catch (Exception e) { /* ignore */ }
            }
            println("CALLERS1 total=" + withCallers.size() + " new=" + (withCallers.size() - selected.size()));
            return;
        }

        // 3) decompile selected
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        PrintWriter manifest = new PrintWriter(new FileWriter(new File(out, mode.equals("expandboth") ? "_manifest_expandboth.tsv" : (mode.equals("expand1") ? "_manifest_expand1.tsv" : "_manifest.tsv")), mode.equals("expand1") || mode.equals("expandboth")));
        manifest.println("address\tname\tsize\tstatus\tseconds");
        int ok = 0, fail = 0;
        for (Function fn : selected) {
            long t0 = System.nanoTime();
            String status;
            String fname0 = fn.getEntryPoint().toString().replaceAll("[^A-Za-z0-9_.-]", "_") +
                    "_" + fn.getName().replaceAll("[^A-Za-z0-9_.-]", "_") + ".c";
            if (new File(out, fname0).exists()) {
                manifest.println(fn.getEntryPoint() + "	" + fn.getName() + "	" +
                        fn.getBody().getNumAddresses() + "	SKIP_EXISTS	0");
                ok++;
                continue;
            }
            try {
                DecompileResults res = decomp.decompileFunction(fn, decompTimeout, new ConsoleTaskMonitor());
                double secs = (System.nanoTime() - t0) / 1e9;
                if (res != null && res.decompileCompleted() && res.getDecompiledFunction() != null) {
                    String c = res.getDecompiledFunction().getC();
                    String fname = fn.getEntryPoint().toString().replaceAll("[^A-Za-z0-9_.-]", "_") +
                            "_" + fn.getName().replaceAll("[^A-Za-z0-9_.-]", "_") + ".c";
                    PrintWriter w = new PrintWriter(new FileWriter(new File(out, fname)));
                    w.println("// " + fn.getEntryPoint() + " " + fn.getName() + " size=" + fn.getBody().getNumAddresses());
                    w.println("// signature: " + fn.getSignature());
                    w.print(c);
                    w.close();
                    status = "OK";
                    ok++;
                } else {
                    status = "DECOMPILE_FAILED";
                    fail++;
                }
                manifest.println(fn.getEntryPoint() + "\t" + fn.getName() + "\t" +
                        fn.getBody().getNumAddresses() + "\t" + status + "\t" + String.format("%.2f", secs));
            } catch (Exception e) {
                status = "EXCEPTION " + e.getMessage();
                fail++;
                manifest.println(fn.getEntryPoint() + "\t" + fn.getName() + "\t" +
                        fn.getBody().getNumAddresses() + "\t" + status + "\t0");
            }
            manifest.flush();
            if ((ok + fail) % 200 == 0) println("progress ok=" + ok + " fail=" + fail);
        }
        manifest.close();
        decomp.dispose();
        println("DONE selected=" + selected.size() + " ok=" + ok + " fail=" + fail);
    }
}
