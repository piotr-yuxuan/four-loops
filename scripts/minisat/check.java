import java.io.File;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

import kodkod.engine.satlab.SATSolver;
import org.alloytools.solvers.natv.minisat.MiniSatRef;

/**
 * Checks that the MiniSat library that -Dalloy.native.lib.minisat names answers as Kodkod's
 * incremental solver, which scripts/build-native-solvers.sh asks of a library before it
 * installs it: every model satisfies every clause added; enumeration by blocking clauses, as
 * Kodkod and Pardinus do it, finds each model of the primary variables once and then none; a
 * model stays readable after a blocking clause until the next solve; and a variable added
 * after a solve can be used. Run in source-file mode against Alloy's jar; exits 1 with the
 * first failure. In `nix develop`, from the repository's root:
 *
 * <pre>
 * java -Dalloy.native.lib.minisat="$FOUR_LOOPS_ALLOY_NATIVE/libminisat.so" -cp "$FOUR_LOOPS_ALLOY_JAR" scripts/minisat/check.java
 * </pre>
 *
 * <p>The formula: primary variables x1..x6, each g_i defined as x_i and x_i+1 by Tseitin's
 * clauses, and some g_i true. Its models, over x1..x6, are the strings of six bits with two
 * adjacent ones: 64 less the 21 without, 43.
 */
final class CheckMiniSat {
    private static final int N = 6;
    private static final int EXPECTED = 43;

    public static void main(String[] args) {
        String file = System.getProperty("alloy.native.lib.minisat");
        if (file == null || !new File(file).isFile()) fail("alloy.native.lib.minisat names no file: " + file);
        List<int[]> clauses = formula();

        SATSolver solver = load(clauses);
        Set<String> seen = new HashSet<>();
        while (solver.solve()) {
            String model = model(solver, clauses);
            if (!seen.add(model)) fail("enumeration found " + model + " twice");
            int[] block = new int[N];
            for (int x = 1; x <= N; x++) block[x - 1] = solver.valueOf(x) ? -x : x;
            clauses.add(block);
            solver.addClause(block);
            if (!bits(solver).equals(model)) fail("the model changed before the next solve");
            if (seen.size() > EXPECTED) break;
        }
        if (seen.size() != EXPECTED) fail("enumeration found " + seen.size() + " models, not " + EXPECTED);
        solver.free();

        // A variable added after a solve, then a clause that names it and a primary variable.
        clauses = formula();
        solver = load(clauses);
        if (!solver.solve()) fail("the formula is satisfiable");
        solver.addVariables(1);
        int fresh = solver.numberOfVariables();
        for (int[] clause : new int[][] {{fresh}, {-fresh, -1}}) {
            clauses.add(clause);
            solver.addClause(clause);
        }
        if (!solver.solve()) fail("the formula with a fresh variable is satisfiable");
        model(solver, clauses);
        solver.free();
        System.out.println("ok: " + EXPECTED + " models, each once, and a variable added after a solve");
    }

    private static List<int[]> formula() {
        List<int[]> clauses = new ArrayList<>();
        int[] some = new int[N - 1];
        for (int i = 1; i < N; i++) {
            int g = N + i;
            clauses.add(new int[] {-g, i});
            clauses.add(new int[] {-g, i + 1});
            clauses.add(new int[] {g, -i, -(i + 1)});
            some[i - 1] = g;
        }
        clauses.add(some);
        return clauses;
    }

    private static SATSolver load(List<int[]> clauses) {
        SATSolver solver = new MiniSatRef().instance();
        solver.addVariables(2 * N - 1);
        for (int[] clause : clauses) solver.addClause(clause);
        return solver;
    }

    /** The values of x1..x6 as bits, once every clause is checked against the model. */
    private static String model(SATSolver solver, List<int[]> clauses) {
        for (int[] clause : clauses) {
            boolean satisfied = false;
            for (int literal : clause) satisfied |= solver.valueOf(Math.abs(literal)) == literal > 0;
            if (!satisfied) fail("the model breaks the clause " + Arrays.toString(clause));
        }
        return bits(solver);
    }

    private static String bits(SATSolver solver) {
        StringBuilder bits = new StringBuilder();
        for (int x = 1; x <= N; x++) bits.append(solver.valueOf(x) ? '1' : '0');
        return bits.toString();
    }

    private static void fail(String message) {
        System.err.println("minisat: " + message);
        System.exit(1);
    }
}
