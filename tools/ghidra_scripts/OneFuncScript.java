import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.util.task.ConsoleTaskMonitor;

import java.io.File;
import java.io.FileWriter;
import java.io.PrintWriter;

// Decompile one function by hex address with a long timeout.
// Args: <hexAddress> <timeoutSec> <outputFile>
public class OneFuncScript extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        Address addr = currentProgram.getAddressFactory().getDefaultAddressSpace().getAddress(args[0]);
        int timeout = Integer.parseInt(args[1]);
        Function fn = currentProgram.getFunctionManager().getFunctionAt(addr);
        if (fn == null) fn = currentProgram.getFunctionManager().getFunctionContaining(addr);
        PrintWriter w = new PrintWriter(new FileWriter(new File(args[2])));
        if (fn == null) {
            w.println("NOT_FOUND " + args[0]);
            w.close();
            return;
        }
        w.println("// " + fn.getEntryPoint() + " " + fn.getName() + " size=" + fn.getBody().getNumAddresses());
        w.println("// signature: " + fn.getSignature());
        w.flush();
        if (timeout > 0) {
            DecompInterface decomp = new DecompInterface();
            decomp.openProgram(currentProgram);
            long t0 = System.nanoTime();
            DecompileResults res = decomp.decompileFunction(fn, timeout, new ConsoleTaskMonitor());
            double secs = (System.nanoTime() - t0) / 1e9;
            if (res != null && res.decompileCompleted() && res.getDecompiledFunction() != null) {
                w.print(res.getDecompiledFunction().getC());
                w.println("// DECOMPILED_OK seconds=" + secs);
                w.close();
                decomp.dispose();
                println("OneFunc done secs=" + secs);
                return;
            } else {
                w.println("// DECOMPILE_FAILED seconds=" + secs + " err=" +
                        (res == null ? "null" : res.getErrorMessage()));
            }
            decomp.dispose();
        }
        // Fallback: full disassembly listing for this function body
        w.println("// DISASSEMBLY_FALLBACK begin");
        ghidra.program.model.listing.InstructionIterator iit =
            currentProgram.getListing().getInstructions(fn.getBody(), true);
        while (iit.hasNext()) {
            ghidra.program.model.listing.Instruction ins = iit.next();
            w.println(ins.getAddress() + ": " + ins.toString());
        }
        w.println("// DISASSEMBLY_FALLBACK end");
        w.close();
        println("OneFunc fallback listing done");
    }
}
