import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.util.task.ConsoleTaskMonitor;

import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

// Retry decompilation for a comma-separated list of hex addresses with a long
// timeout; on failure write a disassembly listing fallback instead.
// Args: <addr1,addr2,...> <timeoutSec> <outDir(sharded layout)>
public class RetryScript extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        // Addresses may arrive comma-joined or as separate args (headless
        // splitting); the last two args are timeout and outDir.
        int timeout = Integer.parseInt(args[args.length - 2]);
        String outDirStr = args[args.length - 1];
        java.util.List<String> addrList = new java.util.ArrayList<>();
        for (int i = 0; i < args.length - 2; i++) {
            for (String p : args[i].split(",")) if (!p.trim().isEmpty()) addrList.add(p.trim());
        }
        String[] addrs = addrList.toArray(new String[0]);
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        for (String a : addrs) {
            String bare = a.trim();
            Address addr = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(bare);
            Function fn = currentProgram.getFunctionManager().getFunctionAt(addr);
            if (fn == null) fn = currentProgram.getFunctionManager().getFunctionContaining(addr);
            if (fn == null) { println("RETRY NOT_FOUND " + bare); continue; }
            String entry = fn.getEntryPoint().toString();
            String shard = entry.replaceAll("[^0-9A-Fa-f]", "");
            shard = shard.length() >= 2 ? shard.substring(0, 2) : "00";
            File dir = new File(outDirStr, shard);
            dir.mkdirs();
            String fname = entry.replaceAll("[^A-Za-z0-9_.-]", "_") + "_" +
                    fn.getName().replaceAll("[^A-Za-z0-9_.-]", "_") + ".c";
            File outFile = new File(dir, fname);
            long t0 = System.nanoTime();
            DecompileResults res = decomp.decompileFunction(fn, timeout, new ConsoleTaskMonitor());
            double secs = (System.nanoTime() - t0) / 1e9;
            PrintWriter w = new PrintWriter(new FileWriter(outFile));
            w.println("// " + entry + " " + fn.getName() + " size=" + fn.getBody().getNumAddresses());
            w.println("// signature: " + fn.getSignature());
            if (res != null && res.decompileCompleted() && res.getDecompiledFunction() != null) {
                w.print(res.getDecompiledFunction().getC());
                w.println("// DECOMPILED_OK seconds=" + secs);
                println("RETRY OK " + bare + " secs=" + secs);
            } else {
                w.println("// DECOMPILE_FAILED seconds=" + secs + " err=" +
                        (res == null ? "null" : res.getErrorMessage()));
                w.println("// DISASSEMBLY_FALLBACK begin");
                InstructionIterator iit = currentProgram.getListing().getInstructions(fn.getBody(), true);
                while (iit.hasNext()) {
                    Instruction ins = iit.next();
                    w.println(ins.getAddress() + ": " + ins.toString());
                }
                w.println("// DISASSEMBLY_FALLBACK end");
                println("RETRY ASM_FALLBACK " + bare + " secs=" + secs);
            }
            w.close();
        }
        decomp.dispose();
        println("RETRY DONE");
    }
}
