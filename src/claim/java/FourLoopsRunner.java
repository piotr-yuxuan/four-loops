// SPDX-License-Identifier: EUPL-1.2
import edu.mit.csail.sdg.alloy4.A4Reporter;
import edu.mit.csail.sdg.alloy4.Err;
import edu.mit.csail.sdg.alloy4.ErrorFatal;
import edu.mit.csail.sdg.alloy4.ErrorWarning;
import edu.mit.csail.sdg.alloy4.Pair;
import edu.mit.csail.sdg.alloy4.Pos;
import edu.mit.csail.sdg.alloy4.Util;
import edu.mit.csail.sdg.alloy4.Version;
import edu.mit.csail.sdg.ast.Assert;
import edu.mit.csail.sdg.ast.Command;
import edu.mit.csail.sdg.ast.Decl;
import edu.mit.csail.sdg.ast.Expr;
import edu.mit.csail.sdg.ast.ExprBinary;
import edu.mit.csail.sdg.ast.ExprConstant;
import edu.mit.csail.sdg.ast.ExprList;
import edu.mit.csail.sdg.ast.ExprQt;
import edu.mit.csail.sdg.ast.ExprUnary;
import edu.mit.csail.sdg.ast.ExprVar;
import edu.mit.csail.sdg.ast.Func;
import edu.mit.csail.sdg.ast.Sig;
import edu.mit.csail.sdg.ast.Sig.Field;
import edu.mit.csail.sdg.ast.Sig.SubsetSig;
import edu.mit.csail.sdg.ast.VisitQuery;
import edu.mit.csail.sdg.parser.CompModule;
import edu.mit.csail.sdg.parser.CompModule.Open;
import edu.mit.csail.sdg.parser.CompUtil;
import edu.mit.csail.sdg.translator.A4Options;
import edu.mit.csail.sdg.translator.A4Solution;
import edu.mit.csail.sdg.translator.A4Tuple;
import edu.mit.csail.sdg.translator.A4TupleSet;
import edu.mit.csail.sdg.translator.TranslateAlloyToKodkod;
import kodkod.engine.satlab.SATFactory;

import java.io.BufferedReader;
import java.io.FileDescriptor;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.EnumSet;
import java.util.HashMap;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;
import java.util.stream.Collectors;

/**
 * The Alloy side of four-loops: it parses a file of claims, describes it, and runs commands on it, for the Rust
 * binary that embeds this file. One request per line on standard input, its words separated by tabs; each answer is
 * one line, a JSON object.
 *
 * <pre>
 * load     TEXT (NAME TEXT)...    parse claims, a newline written \n, in place of the former, and describe them; they may
 *                                 open each text that follows by its name
 * probes   EXPRESSION...          expressions to evaluate in every instance that `run` and `holds` find
 * run      SCOPE EXPRESSION       whether an instance of the facts satisfies the expression
 * change   SCOPE EXPRESSION       whether two states satisfy it, in a copy of the claims with every field variable
 * holds    SCOPE INDEX            whether some values satisfy the predicate of that index
 * conflict SCOPES                 the facts that no instance satisfies together at any of these scopes, given with a
 *                                 comma between two, when none satisfies them all
 * command  INDEX                  the claims' own command of that index
 * quit                            the end of Java
 * </pre>
 *
 * A refusal is an object with `error`, the message, and `at`, its line and its column when it has a place.
 *
 * Alloy 6.2 releases leave Version.experimental true, which adds Pardinus's symbolic bounds to
 * every field and signature at translation, quadratic in the number of relations. Parsing keeps
 * it true, so that every Alloy 6 syntax parses; translation sets it to false, as Alloy 5.1 had no
 * symbolic bounds. A command past its deadline halts the JVM with status 3, an exhausted heap with
 * status 4: the caller starts a new runner.
 */
public final class FourLoopsRunner {
    private static final PrintStream OUT = new PrintStream(new FileOutputStream(FileDescriptor.out), true, StandardCharsets.UTF_8);
    /** The path by which Alloy knows the claims; no file is there. */
    private static final String ROOT = Util.canon("/claims/CONCEPT.als");
    private static volatile long deadline = Long.MAX_VALUE;

    private final SATFactory solver;
    /** Why the solver asked for does not run; null when it does. */
    private final String warning;
    private final long timeoutNanos;
    private String text;
    /** The texts that the claims may open, each by its name, which is the path that Alloy gives for it. */
    private Map<String, String> modules = Map.of();
    private CompModule claims;
    private CompModule copy;
    private List<Expr> probes = List.of();

    private FourLoopsRunner(String asked, long timeoutSeconds) {
        SATFactory loaded = SATFactory.find(asked).filter(f -> f.isPresent() && f.check() == null).orElse(null);
        this.solver = loaded != null ? loaded : SATFactory.find("sat4j").orElseThrow();
        this.warning = loaded != null ? null : "the solver " + asked + " does not load here, so SAT4J runs instead";
        this.timeoutNanos = timeoutSeconds * 1_000_000_000L;
    }

    public static void main(String[] args) throws Exception {
        System.setOut(System.err);
        FourLoopsRunner runner = new FourLoopsRunner(args[0], Long.parseLong(args[1]));
        Thread watchdog = new Thread(() -> {
            while (true) {
                try {
                    Thread.sleep(50);
                } catch (InterruptedException e) {
                    return;
                }
                if (System.nanoTime() > deadline) Runtime.getRuntime().halt(3);
            }
        }, "deadline");
        watchdog.setDaemon(true);
        watchdog.start();
        OUT.println(new Json().put("alloy", Version.version()).put("solver", runner.solver.id()).put("warning", runner.warning));
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        for (String line; (line = in.readLine()) != null && !line.equals("quit");) {
            try {
                OUT.println(runner.answer(line.split("\t", -1)));
            } catch (Err e) {
                boolean placed = e.pos.filename.equals(ROOT);
                OUT.println(new Json().put("at", placed ? List.of(e.pos.y, e.pos.x) : null).put("error", runner.oneLine(e)));
            } catch (StackOverflowError e) {
                OUT.println(new Json().put("error", "the translation recursed too deeply: a smaller scope or simpler formulas may pass"));
            } catch (OutOfMemoryError e) {
                Runtime.getRuntime().halt(4);
            } catch (RuntimeException e) {
                OUT.println(new Json().put("error", String.valueOf(e)));
            }
        }
    }

    private Json answer(String[] words) throws Exception {
        return switch (words[0]) {
            case "load" -> {
                text = words[1].translateEscapes();
                modules = new HashMap<>();
                for (int i = 2; i < words.length; i += 2) modules.put(words[i], words[i + 1].translateEscapes());
                copy = null;
                probes = List.of();
                List<Json> warnings = new ArrayList<>();
                claims = parse(text, new A4Reporter() {
                    @Override
                    public void warning(ErrorWarning warning) {
                        if (warning.pos.filename.equals(ROOT))
                            warnings.add(new Json().put("line", warning.pos.y).put("column", warning.pos.x).put("message", oneLine(warning)));
                    }
                });
                yield describe().put("warnings", warnings);
            }
            case "probes" -> {
                List<Expr> parsed = new ArrayList<>();
                for (int i = 1; i < words.length; i++) parsed.add(CompUtil.parseOneExpression_fromString(claims, words[i]));
                probes = parsed;
                yield new Json();
            }
            case "run" -> found(Integer.parseInt(words[1]), CompUtil.parseOneExpression_fromString(claims, words[2]));
            case "change" -> change(Integer.parseInt(words[1]), words[2]);
            case "holds" -> {
                Func predicate = functions().get(Integer.parseInt(words[2]));
                // Made of the parsed predicate, not of its text; one that quantifies over sets is refused.
                yield found(Integer.parseInt(words[1]), ExprQt.Op.SOME.make(null, null, predicate.decls, predicate.getBody()));
            }
            case "conflict" -> conflict(Arrays.stream(words[1].split(",")).mapToInt(Integer::parseInt).toArray());
            case "command" -> command(claims.getAllCommands().get(Integer.parseInt(words[1])));
            default -> throw new IllegalArgumentException("unknown request " + words[0]);
        };
    }

    /** What Alloy says, on one line, with the text that it speaks of when that is one which the claims open. */
    private String oneLine(Err e) {
        String where = modules.containsKey(e.pos.filename) ? "in `" + e.pos.filename + "`, which it opens: " : "";
        return where + e.msg.replace('\n', ' ').trim();
    }

    /** Parses a text of claims, which may open the modules of Alloy's own library, the texts given and no other file. */
    private CompModule parse(String text, A4Reporter reporter) throws Err {
        Version.experimental = true;
        Map<String, String> files = new HashMap<>(modules);
        files.put(ROOT, text);
        CompModule world;
        try {
            world = CompUtil.parseEverything_fromFile(reporter, files, ROOT);
        } catch (Err e) {
            if (!(e.getCause() instanceof FileNotFoundException)) throw e;
            // Alloy gives neither the place nor the name of the module, but a path that nobody wrote.
            for (Open open : CompUtil.parseOneModule(text).getOpens())
                if (Util.class.getResource("/models/" + open.filename + ".als") == null && !modules.containsKey(open.filename))
                    throw new ErrorFatal(new Pos(ROOT, open.pos.x, open.pos.y), "claims open no module but "
                            + modules.keySet().stream().sorted().map(name -> "`" + name + "`").collect(Collectors.joining(", "))
                            + (modules.isEmpty() ? "" : " and ") + "those of Alloy's own library, and `" + open.filename + "` is not one of them");
            throw new ErrorFatal("a text that it opens itself opens a file that is not there, as the check of that text says");
        }
        files.keySet().removeAll(modules.keySet());
        files.remove(ROOT);
        for (String file : files.keySet())
            if (!file.startsWith(Util.jarPrefix()))
                throw new ErrorFatal("claims open no file but those of Alloy's own library, and not " + file);
        return world;
    }

    private static String strip(String label) {
        return label.startsWith("this/") ? label.substring(5) : label;
    }

    private static final Set<ExprUnary.Op> TIME_OF_ONE = EnumSet.of(ExprUnary.Op.ALWAYS, ExprUnary.Op.EVENTUALLY,
            ExprUnary.Op.AFTER, ExprUnary.Op.BEFORE, ExprUnary.Op.HISTORICALLY, ExprUnary.Op.ONCE, ExprUnary.Op.PRIME);
    private static final Set<ExprBinary.Op> TIME_OF_TWO =
            EnumSet.of(ExprBinary.Op.UNTIL, ExprBinary.Op.RELEASES, ExprBinary.Op.SINCE, ExprBinary.Op.TRIGGERED);

    /** Each `var` and each operator of time that the claims hold, wherever it stands, with its line. */
    private List<Json> time() throws Err {
        List<Json> found = new ArrayList<>();
        VisitQuery<Object> operators = new VisitQuery<>() {
            @Override
            public Object visit(ExprUnary x) throws Err {
                // `a ; b` is read as `a and after b`, whose operator stands where the semicolon does.
                if (TIME_OF_ONE.contains(x.op)) found.add(time(text.startsWith(";", offset(x.pos)) ? ";" : x.op.toString(), x.pos));
                return super.visit(x);
            }

            @Override
            public Object visit(ExprBinary x) throws Err {
                if (TIME_OF_TWO.contains(x.op)) found.add(time(x.op.toString(), x.pos));
                return super.visit(x);
            }
        };
        for (Sig sig : sigs()) {
            if (sig.isVariable != null) found.add(time("var", sig.isVariable));
            for (Decl decl : sig.getFieldDecls()) {
                if (decl.isVar != null) found.add(time("var", decl.isVar));
                decl.expr.accept(operators);
            }
            for (Expr fact : sig.getFacts()) fact.accept(operators);
        }
        // The block of a `run` is a function too, and that of a `check` an assertion.
        for (Func function : claims.getAllFunc()) function.getBody().accept(operators);
        for (Pair<String, Expr> fact : claims.getAllFacts()) fact.b.accept(operators);
        for (Assert assertion : claims.getAllAssertions()) assertion.expr.accept(operators);
        return found;
    }

    private static Json time(String word, Pos pos) {
        return new Json().put("word", word).put("line", pos.y);
    }

    /** The signatures that the claims declare; not those that Alloy adds, which stand nowhere, for claims that speak of `A$`. */
    private List<Sig> sigs() {
        List<Sig> sigs = new ArrayList<>();
        for (Sig sig : claims.getAllSigs()) if (sig.isMeta == null) sigs.add(sig);
        return sigs;
    }

    /** The signatures of the texts that the claims open: a case shows their atoms, and no check is made of them. */
    private List<Sig> opened() {
        List<Sig> opened = new ArrayList<>();
        for (Sig sig : claims.getAllReachableSigs()) if (sig.isMeta == null && modules.containsKey(sig.pos.filename)) opened.add(sig);
        return opened;
    }

    /** The predicates and the functions of the claims, in the order that `holds` counts them; not the blocks of a `run`. */
    private List<Func> functions() {
        List<Func> functions = new ArrayList<>();
        for (Func function : claims.getAllFunc()) if (!function.label.contains("$")) functions.add(function);
        return functions;
    }

    private Json describe() throws Err {
        List<Json> functions = new ArrayList<>();
        for (Func function : functions())
            functions.add(new Json().put("name", strip(function.label)).put("line", function.pos.y).put("params", function.count())
                    .put("returns", function.isPred ? null : function.returnDecl.type().toString()));
        List<Json> assertions = new ArrayList<>();
        for (Assert assertion : claims.getAllAssertions()) assertions.add(new Json().put("name", assertion.label).put("line", assertion.pos.y));
        List<Json> commands = new ArrayList<>();
        // The label may differ from what a command names, and a block names nothing.
        for (Command command : claims.getAllCommands()) {
            // Alloy gives claims without a command one of its own, which stands nowhere.
            if (command.pos == Pos.UNKNOWN) continue;
            // Alloy writes a command as `Run Story for 4 but 5 this/State expect 1`; without a scope, it takes 3.
            String scope = command.toString().substring((command.check ? "Check " : "Run ").length() + command.label.length());
            scope = scope.replaceFirst(" expect \\d+$", "").replace("this/", "").strip();
            commands.add(new Json().put("label", command.label).put("names", command.nameExpr instanceof ExprVar name ? strip(name.label) : null)
                    .put("check", command.check).put("expects", command.expects).put("scope", scope.isEmpty() ? "for 3" : scope)
                    .put("line", command.pos.y));
        }
        return new Json().put("time", time()).put("sigs", described(sigs())).put("opened", described(opened())).put("functions", functions).put("assertions", assertions).put("commands", commands);
    }

    private static List<Json> described(List<Sig> sigs) throws Err {
        List<Json> described = new ArrayList<>();
        for (Sig sig : sigs) {
            List<String> parents = new ArrayList<>();
            if (sig instanceof SubsetSig subset) for (Sig parent : subset.parents) parents.add(strip(parent.label));
            List<Json> fields = new ArrayList<>();
            for (Field field : sig.getFields()) fields.add(new Json().put("name", strip(sig.label) + "." + field.label).put("type", field.type().toString()));
            described.add(new Json().put("name", strip(sig.label)).put("may_be_empty", sig.isOne == null && sig.isSome == null)
                    .put("within", parents).put("fields", fields));
        }
        return described;
    }

    /**
     * The claims with `var` before every field declaration and every subset signature: the copy in which one field, or
     * the extent of one subset signature, can change between two states while the others stay,
     * for the independence checks. Alloy holds declarations and signature facts in every state
     * once they are variable; `change` holds the other facts always.
     */
    private String variable() {
        TreeSet<Integer> places = new TreeSet<>();
        for (Sig sig : sigs()) {
            if (sig instanceof SubsetSig) places.add(keyword(offset(sig.labelPos)));
            for (Decl decl : sig.getFieldDecls()) {
                // Alloy reads `var private disj f`, and no other order.
                Pos first = decl.names.get(0).pos;
                places.add(offset(decl.isPrivate != null ? decl.isPrivate : decl.disjoint != null ? decl.disjoint : first));
            }
        }
        StringBuilder copy = new StringBuilder(text);
        for (int place : places.descendingSet()) copy.insert(place, "var ");
        return copy.toString();
    }

    /**
     * The offset of the keyword `sig` that declares the signature named at an offset: the last
     * whole word `sig` before it, so that a name such as `signal` is not taken for it.
     */
    private int keyword(int label) {
        for (int at = text.lastIndexOf("sig", label - 1);; at = text.lastIndexOf("sig", at - 1)) {
            boolean before = at == 0 || !Character.isJavaIdentifierPart(text.charAt(at - 1));
            if (before && !Character.isJavaIdentifierPart(text.charAt(at + 3))) return at;
        }
    }

    /** The offset in the claims of a line and a column, both from 1. */
    private int offset(Pos pos) {
        int offset = 0;
        for (int i = 1; i < pos.y; i++) offset = text.indexOf('\n', offset) + 1;
        return offset + pos.x - 1;
    }

    /**
     * Runs a command to its end, or until the watchdog halts the JVM. Partial-instance inference, which tightens bounds
     * from facts of the form `X = e` or `X in e`, is kept for the claims only: without symbolic bounds
     * it would also fix a variable relation of the copy from a fact that holds in the first state alone,
     * and give wrong answers (the sibling study's verification, finding 1).
     */
    private A4Solution solve(CompModule world, Command command) throws Err {
        A4Options options = new A4Options();
        options.solver = solver;
        options.inferPartialInstance = world == claims;
        // No test would see the symbolic bounds come back: they change no verdict, and only slow a large file.
        Version.experimental = false;
        deadline = System.nanoTime() + timeoutNanos;
        try {
            return TranslateAlloyToKodkod.execute_command(A4Reporter.NOP, world.getAllReachableSigs(), command, options);
        } finally {
            deadline = Long.MAX_VALUE;
        }
    }

    /** Whether an instance of the facts satisfies a formula, with the value of each probe in it, as a digest of its sorted tuples. */
    private Json found(int scope, Expr formula) throws Exception {
        A4Solution solution = solve(claims, new Command(false, scope, -1, -1, null, formula.and(claims.getAllReachableFacts())));
        List<String> values = new ArrayList<>();
        if (solution.satisfiable()) for (Expr probe : probes) {
            List<String> tuples = new ArrayList<>();
            Object value = solution.eval(probe);
            if (value instanceof A4TupleSet set) for (A4Tuple tuple : set) tuples.add(tuple.toString());
            else tuples.add(String.valueOf(value));
            tuples.sort(null);
            byte[] hash = MessageDigest.getInstance("SHA-256").digest(String.join(",", tuples).getBytes(StandardCharsets.UTF_8));
            values.add(HexFormat.of().formatHex(hash, 0, 8));
        }
        return new Json().put("found", solution.satisfiable()).put("probes", values);
    }

    /** Whether two states of the copy satisfy an expression, where every fact holds in both. */
    private Json change(int scope, String expression) throws Err {
        if (copy == null) copy = parse(variable(), A4Reporter.NOP);
        Expr always = ExprUnary.Op.ALWAYS.make(null, copy.getAllReachableFacts());
        Expr formula = CompUtil.parseOneExpression_fromString(copy, expression).and(always);
        return new Json().put("found", solve(copy, new Command(false, scope, -1, -1, 2, 2, null, formula)).satisfiable());
    }

    /**
     * The claims' facts that no instance satisfies together, each with its line and its first line: one is left out for
     * good when the rest still have no instance. The declarations, and the facts of a library, hold throughout. An unsat
     * core would name them all where two are plainly opposed, since Kodkod then answers before any search that a core
     * could be read from. Past the deadline of one command, the facts not yet tried stay, and the
     * answer says that it was cut short.
     */
    private Json conflict(int[] scopes) throws Err {
        Expr library = ExprConstant.TRUE;
        List<Expr> kept = new ArrayList<>();
        for (CompModule module : claims.getAllReachableModules()) for (Pair<String, Expr> fact : module.getAllFacts()) {
            Expr stated = fact.b.deNOP();
            if (module != claims) library = library.and(stated);
            else if (stated instanceof ExprList list && list.op == ExprList.Op.AND) kept.addAll(list.args);
            else kept.add(stated);
        }
        long start = System.nanoTime();
        boolean cutShort = false;
        for (Expr fact : List.copyOf(kept)) {
            cutShort = System.nanoTime() - start > timeoutNanos;
            if (cutShort) break;
            List<Expr> rest = new ArrayList<>(kept);
            rest.remove(fact);
            Expr formula = library.and(ExprList.make(null, null, ExprList.Op.AND, rest));
            // A library may hold a signature to the very scope: what the rest lacks at one, it may have at another.
            boolean found = false;
            for (int scope : scopes) found = found || solve(claims, new Command(false, scope, -1, -1, null, formula)).satisfiable();
            if (!found) kept = rest;
        }
        List<List<Object>> facts = new ArrayList<>();
        for (Expr fact : kept)
            facts.add(List.of(fact.span().y, fact.span().substring(text).strip().lines().findFirst().orElse("")));
        return new Json().put("facts", facts).put("cut_short", cutShort);
    }

    /** Runs one of the claims' own commands, as written, so that a deadline costs that one alone. */
    private Json command(Command command) throws Exception {
        A4Solution solution = solve(claims, command);
        return new Json().put("found", solution.satisfiable()).put("case", solution.satisfiable() ? instance(command, solution) : null);
    }

    /**
     * An instance as data: the variables of the claim, the atoms of each signature, and the tuples of
     * each field. Alloy names a variable after its command's label, `$EndsOnce_pre`, or bare, `$pre`, for
     * a block without a name of its own; the variables of the predicates that a claim calls bear theirs.
     */
    private Json instance(Command command, A4Solution solution) throws Err {
        boolean bare = !(command.nameExpr instanceof ExprVar);
        List<Json> variables = new ArrayList<>();
        for (ExprVar skolem : solution.getAllSkolems()) {
            String prefix = bare ? "$" : "$" + command.label + "_";
            if (!skolem.label.startsWith(prefix)) continue;
            if (bare && functions().stream().anyMatch(function -> skolem.label.startsWith("$" + strip(function.label) + "_"))) continue;
            List<String> value = new ArrayList<>();
            if (solution.eval(skolem) instanceof A4TupleSet set) for (A4Tuple tuple : set) value.add(String.join(" -> ", atoms(tuple)));
            variables.add(new Json().put("name", skolem.label.substring(prefix.length())).put("value", value));
        }
        Json atoms = new Json();
        Json facts = new Json();
        List<Sig> told = sigs();
        told.addAll(opened());
        for (Sig sig : told) {
            List<String> members = new ArrayList<>();
            for (A4Tuple tuple : solution.eval(sig)) members.add(tuple.atom(0));
            atoms.put(strip(sig.label), members);
            for (Field field : sig.getFields()) {
                List<List<String>> tuples = new ArrayList<>();
                for (A4Tuple tuple : solution.eval(field)) tuples.add(atoms(tuple));
                facts.put(strip(sig.label) + "." + field.label, tuples);
            }
        }
        return new Json().put("variables", variables).put("atoms", atoms).put("facts", facts);
    }

    /** The atoms of a tuple, in order. */
    private static List<String> atoms(A4Tuple tuple) {
        List<String> atoms = new ArrayList<>();
        for (int i = 0; i < tuple.arity(); i++) atoms.add(tuple.atom(i));
        return atoms;
    }

    /** A JSON object, written in insertion order. */
    private static final class Json {
        private final StringBuilder text = new StringBuilder("{");

        Json put(String key, Object value) {
            if (value == null) return this;
            if (text.length() > 1) text.append(',');
            text.append(quote(key)).append(':').append(write(value));
            return this;
        }

        private static String write(Object value) {
            if (value instanceof Json || value instanceof Number || value instanceof Boolean) return value.toString();
            if (value instanceof List<?> list) {
                StringBuilder out = new StringBuilder("[");
                for (Object item : list) out.append(out.length() > 1 ? "," : "").append(write(item));
                return out.append(']').toString();
            }
            return quote(String.valueOf(value));
        }

        private static String quote(String value) {
            StringBuilder out = new StringBuilder("\"");
            for (char c : value.toCharArray()) {
                if (c == '"' || c == '\\') out.append('\\').append(c);
                else if (c < 0x20) out.append(String.format("\\u%04x", (int) c));
                else out.append(c);
            }
            return out.append('"').toString();
        }

        @Override
        public String toString() {
            return text + "}";
        }
    }
}
