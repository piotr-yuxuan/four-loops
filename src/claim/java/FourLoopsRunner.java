import edu.mit.csail.sdg.alloy4.A4Reporter;
import edu.mit.csail.sdg.alloy4.Err;
import edu.mit.csail.sdg.alloy4.ErrorWarning;
import edu.mit.csail.sdg.alloy4.Pair;
import edu.mit.csail.sdg.alloy4.Pos;
import edu.mit.csail.sdg.alloy4.Version;
import edu.mit.csail.sdg.ast.Assert;
import edu.mit.csail.sdg.ast.Command;
import edu.mit.csail.sdg.ast.Decl;
import edu.mit.csail.sdg.ast.Expr;
import edu.mit.csail.sdg.ast.ExprBinary;
import edu.mit.csail.sdg.ast.ExprConstant;
import edu.mit.csail.sdg.ast.ExprHasName;
import edu.mit.csail.sdg.ast.ExprList;
import edu.mit.csail.sdg.ast.ExprQt;
import edu.mit.csail.sdg.ast.ExprUnary;
import edu.mit.csail.sdg.ast.ExprVar;
import edu.mit.csail.sdg.ast.Func;
import edu.mit.csail.sdg.ast.Sig;
import edu.mit.csail.sdg.ast.Sig.Field;
import edu.mit.csail.sdg.ast.Sig.PrimSig;
import edu.mit.csail.sdg.ast.Sig.SubsetSig;
import edu.mit.csail.sdg.ast.VisitQuery;
import edu.mit.csail.sdg.parser.CompModule;
import edu.mit.csail.sdg.parser.CompUtil;
import edu.mit.csail.sdg.translator.A4Options;
import edu.mit.csail.sdg.translator.A4Solution;
import edu.mit.csail.sdg.translator.A4Tuple;
import edu.mit.csail.sdg.translator.A4TupleSet;
import edu.mit.csail.sdg.translator.TranslateAlloyToKodkod;
import kodkod.engine.satlab.SATFactory;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileDescriptor;
import java.io.FileOutputStream;
import java.io.InputStreamReader;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.EnumSet;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/**
 * The Alloy side of four-loops: it parses claims, describes them, and runs commands,
 * for the Rust binary that embeds this file. One request per line on standard input, its
 * words separated by tabs; each answer is JSON objects, one per line, then {"done":true}.
 *
 * <pre>
 * load     NAME ROOT              parse a file of claims, describe it, forget every other
 * variant  NAME FROM              the module FROM with every field variable, described
 * probes   NAME FILE              expressions to evaluate in every instance found, NAME TAB EXPR
 * exec     NAME LABEL SCOPE STEPS EXPRESSION; past one step, every fact holds in each
 * holds    NAME LABEL INDEX SCOPE whether some values satisfy the predicate of that index
 * conflict NAME SCOPE             the facts that no instance satisfies together, when none satisfies them all
 * command  NAME INDEX             the module's own command of that index
 * quit
 * </pre>
 *
 * Alloy 6.2 releases leave Version.experimental true, which adds Pardinus's symbolic bounds to
 * every field and signature at translation, quadratic in the number of relations. Parsing keeps
 * it true, so that every Alloy 6 syntax parses; translation sets it to the setting, false by
 * default, as Alloy 5.1 had no symbolic bounds. A command past its deadline halts the JVM
 * with status 3, an exhausted heap with status 4: the caller starts a new runner.
 */
public final class FourLoopsRunner {
    private static final PrintStream OUT = new PrintStream(new FileOutputStream(FileDescriptor.out), true, StandardCharsets.UTF_8);
    private static final String DONE = "{\"done\":true}";
    private static volatile long deadline = Long.MAX_VALUE;

    /** A parsed module, the texts of its files by path, and its probes. */
    private record Module(CompModule world, Map<String, String> sources, String root, List<String> probeNames, List<Expr> probes) {}

    private final Map<String, Module> modules = new HashMap<>();
    private final SATFactory solver;
    private final boolean symbolic;
    private final long timeoutNanos;
    private final String temp;
    private String warning;

    private FourLoopsRunner(String solverId, boolean symbolic, long timeoutSeconds, String temp) {
        SATFactory chosen = SATFactory.find(solverId).filter(f -> f.isPresent() && f.check() == null).orElse(null);
        if (chosen == null) {
            warning = "the solver " + solverId + " does not load here, so SAT4J runs instead";
            chosen = SATFactory.find("sat4j").orElseThrow();
        }
        this.solver = chosen;
        this.symbolic = symbolic;
        this.timeoutNanos = timeoutSeconds * 1_000_000_000L;
        this.temp = temp;
    }

    public static void main(String[] args) throws Exception {
        System.setOut(System.err);
        FourLoopsRunner runner = new FourLoopsRunner(args[0], Boolean.parseBoolean(args[1]), Long.parseLong(args[2]), args[3]);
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
        Json natives = new Json();
        for (String name : new String[] {"minisat", "glucose"}) {
            String file = System.getProperty("alloy.native.lib." + name);
            natives.put(name, file != null && new File(file).isFile() ? file : "jar");
        }
        OUT.println(new Json().put("alloy", Version.version())
                .put("solver", runner.solver.id()).put("natives", natives).put("warning", runner.warning));
        OUT.println(DONE);
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        for (String line; (line = in.readLine()) != null && !line.equals("quit");) {
            try {
                runner.handle(line.split("\t", -1));
            } catch (Err e) {
                OUT.println(new Json().put("error", message(e)));
            } catch (StackOverflowError e) {
                OUT.println(new Json().put("error", "the translation recursed too deeply: a smaller scope or simpler formulas may pass"));
            } catch (OutOfMemoryError e) {
                Runtime.getRuntime().halt(4);
            } catch (RuntimeException e) {
                OUT.println(new Json().put("error", String.valueOf(e)));
            } finally {
                deadline = Long.MAX_VALUE;
            }
            OUT.println(DONE);
        }
    }

    private static String message(Err e) {
        String where = e.pos == null || e.pos == Pos.UNKNOWN ? "" : e.pos.filename + ":" + e.pos.y + ":" + e.pos.x + ": ";
        return where + e.msg.replace('\n', ' ').trim();
    }

    private void handle(String[] words) throws Exception {
        switch (words[0]) {
            case "load" -> {
                modules.clear();
                String root = new File(words[2]).getAbsolutePath();
                List<Json> warnings = new ArrayList<>();
                A4Reporter reporter = new A4Reporter() {
                    @Override
                    public void warning(ErrorWarning warning) {
                        if (own(warning.pos.filename, root))
                            warnings.add(new Json().put("line", warning.pos.y).put("column", warning.pos.x).put("message", warning.msg.replace('\n', ' ').trim()));
                    }
                };
                OUT.println(load(words[1], root, new LinkedHashMap<>(), reporter).put("warnings", warnings));
            }
            case "variant" -> OUT.println(variant(words[1], words[2]));
            case "probes" -> OUT.println(probes(words[1], words[2]));
            case "exec" -> OUT.println(exec(words));
            case "holds" -> OUT.println(holds(words[1], words[2], Integer.parseInt(words[3]), Integer.parseInt(words[4])));
            case "conflict" -> OUT.println(new Json().put("facts", conflict(module(words[1]), Integer.parseInt(words[2]))));
            case "command" -> OUT.println(command(words[1], Integer.parseInt(words[2])));
            default -> OUT.println(new Json().put("error", "unknown request " + words[0]));
        }
    }

    private Module module(String name) {
        Module module = modules.get(name);
        if (module == null) throw new IllegalArgumentException("no module loaded as " + name);
        return module;
    }

    /** Parses a root file, with the texts given for some files in place of theirs. */
    private Json load(String name, String root, Map<String, String> sources, A4Reporter reporter) {
        Version.experimental = true;
        CompModule world = CompUtil.parseEverything_fromFile(reporter, sources, root);
        modules.put(name, new Module(world, sources, root, new ArrayList<>(), new ArrayList<>()));
        return describe(world, sources, root);
    }

    /** Whether a file is the claims' own: under its root's folder, not a library. */
    private static boolean own(String file, String root) {
        String folder = new File(root).getParent();
        return file != null && folder != null && file.startsWith(folder + File.separator);
    }

    private static String strip(String label) {
        return label.startsWith("this/") ? label.substring(5) : label;
    }

    private static Json span(Pos pos) {
        return new Json().put("line", pos.y);
    }

    private static final Set<ExprUnary.Op> TIME_OF_ONE = EnumSet.of(ExprUnary.Op.ALWAYS, ExprUnary.Op.EVENTUALLY,
            ExprUnary.Op.AFTER, ExprUnary.Op.BEFORE, ExprUnary.Op.HISTORICALLY, ExprUnary.Op.ONCE, ExprUnary.Op.PRIME);
    private static final Set<ExprBinary.Op> TIME_OF_TWO =
            EnumSet.of(ExprBinary.Op.UNTIL, ExprBinary.Op.RELEASES, ExprBinary.Op.SINCE, ExprBinary.Op.TRIGGERED);

    /** Each `var` and each operator of time that the claims' own files hold, wherever it stands, with its line. */
    private static List<Json> time(CompModule world, Map<String, String> sources, String root) throws Err {
        List<Json> found = new ArrayList<>();
        VisitQuery<Object> operators = new VisitQuery<>() {
            @Override
            public Object visit(ExprUnary x) throws Err {
                // `a ; b` is read as `a and after b`, whose operator stands where the semicolon does.
                if (TIME_OF_ONE.contains(x.op)) {
                    boolean sequence = sources.get(x.pos.filename).startsWith(";", offset(sources.get(x.pos.filename), x.pos.y, x.pos.x));
                    found.add(new Json().put("word", sequence ? ";" : x.op.toString()).put("line", x.pos.y));
                }
                return super.visit(x);
            }

            @Override
            public Object visit(ExprBinary x) throws Err {
                if (TIME_OF_TWO.contains(x.op)) found.add(new Json().put("word", x.op.toString()).put("line", x.pos.y));
                return super.visit(x);
            }
        };
        for (CompModule module : world.getAllReachableModules()) {
            if (!own(module.span().filename, root)) continue;
            for (Sig sig : module.getAllSigs()) {
                if (sig.isVariable != null) found.add(new Json().put("word", "var").put("line", sig.isVariable.y));
                for (Decl decl : sig.getFieldDecls()) {
                    if (decl.isVar != null) found.add(new Json().put("word", "var").put("line", decl.isVar.y));
                    decl.expr.accept(operators);
                }
                for (Expr fact : sig.getFacts()) fact.accept(operators);
            }
            // The block of a `run` is a function too, and that of a `check` an assertion.
            for (Func function : module.getAllFunc()) function.getBody().accept(operators);
            for (Pair<String, Expr> fact : module.getAllFacts()) fact.b.accept(operators);
            for (Assert assertion : module.getAllAssertions()) assertion.expr.accept(operators);
        }
        return found;
    }

    /** The predicates and the functions of the claims' own files, in the order that `holds` counts them; not the blocks of a `run`. */
    private static List<Func> functions(CompModule world, String root) {
        List<Func> functions = new ArrayList<>();
        for (CompModule module : world.getAllReachableModules()) {
            if (!own(module.span().filename, root)) continue;
            for (Func function : module.getAllFunc()) if (!function.label.contains("$")) functions.add(function);
        }
        return functions;
    }

    private static Json describe(CompModule world, Map<String, String> sources, String root) {
        List<Json> sigs = new ArrayList<>();
        List<Json> functions = new ArrayList<>();
        List<Json> assertions = new ArrayList<>();
        for (CompModule module : world.getAllReachableModules()) {
            // A module's path() is its alias in the `open`; its span names its file.
            if (!own(module.span().filename, root)) continue;
            for (Sig sig : module.getAllSigs()) sigs.add(sig(sig));
            for (Assert assertion : module.getAllAssertions())
                assertions.add(new Json().put("name", assertion.label).put("span", span(assertion.pos)));
        }
        for (Func function : functions(world, root)) {
            Json json = new Json().put("name", strip(function.label)).put("span", span(function.pos)).put("pred", function.isPred)
                    .put("params", function.count());
            if (!function.isPred) json.put("returns", function.returnDecl.type().toString());
            functions.add(json);
        }
        List<Json> commands = new ArrayList<>();
        // The label may differ from what a command names, and a block names nothing.
        for (Command command : world.getAllCommands()) {
            // Alloy gives a file without a command one of its own, `run Default`, which stands nowhere.
            if (command.pos == Pos.UNKNOWN) continue;
            // Alloy writes a command as `Run Story for 4 but 5 this/State expect 1`; without a scope, it takes 3.
            String scope = command.toString().substring((command.check ? "Check " : "Run ").length() + command.label.length());
            scope = scope.replaceFirst(" expect \\d+$", "").replace("this/", "").strip();
            commands.add(new Json().put("label", command.label).put("names", command.nameExpr instanceof ExprVar name ? strip(name.label) : null)
                    .put("check", command.check).put("expects", command.expects).put("scope", scope.isEmpty() ? "for 3" : scope)
                    .put("span", span(command.pos)));
        }
        return new Json().put("time", time(world, sources, root)).put("sigs", sigs).put("functions", functions)
                .put("assertions", assertions).put("commands", commands);
    }

    private static Json sig(Sig sig) throws Err {
        String multiplicity = sig.isOne != null ? "one" : sig.isLone != null ? "lone" : sig.isSome != null ? "some" : "set";
        List<String> parents = new ArrayList<>();
        if (sig instanceof SubsetSig subset) for (Sig parent : subset.parents) parents.add(strip(parent.label));
        else if (sig instanceof PrimSig prim && prim.parent != null) parents.add(strip(prim.parent.label));
        List<Json> fields = new ArrayList<>();
        for (Field field : sig.getFields())
            fields.add(new Json().put("name", strip(sig.label) + "." + field.label).put("type", field.type().toString()));
        return new Json().put("name", strip(sig.label)).put("multiplicity", multiplicity).put("subset", sig instanceof SubsetSig)
                .put("parents", parents).put("fields", fields);
    }

    /**
     * The module FROM with `var` before every field declaration and every subset signature of
     * the claims' own files, parsed under a new name: the copy in which one field, or
     * the extent of one subset signature, can change between two states while the others stay,
     * for the independence checks. Alloy holds declarations and signature facts in every state
     * once they are variable; the caller holds the other facts always.
     */
    private Json variant(String name, String from) throws Exception {
        Module source = module(from);
        Map<String, TreeMap<Integer, String>> inserts = new HashMap<>();
        for (Sig sig : source.world().getAllReachableUserDefinedSigs()) {
            if (sig instanceof SubsetSig && sig.isVariable == null && own(sig.pos.filename, source.root())) {
                String text = source.sources().get(sig.pos.filename);
                int keyword = keyword(text, offset(text, sig.labelPos.y, sig.labelPos.x));
                if (keyword >= 0) inserts.computeIfAbsent(sig.pos.filename, f -> new TreeMap<>()).put(keyword, "var ");
            }
            for (Decl decl : sig.getFieldDecls()) {
                ExprHasName first = decl.names.get(0);
                if (((Field) first).isVariable != null || !own(first.pos.filename, source.root())) continue;
                // Alloy reads `var private disj f`, and no other order.
                Pos at = decl.isPrivate != null ? decl.isPrivate : decl.disjoint != null ? decl.disjoint : first.pos;
                String text = source.sources().get(at.filename);
                int offset = offset(text, at.y, at.x);
                inserts.computeIfAbsent(at.filename, f -> new TreeMap<>()).put(offset, "var ");
            }
        }
        Map<String, String> texts = new LinkedHashMap<>();
        for (Map.Entry<String, String> file : source.sources().entrySet()) {
            StringBuilder text = new StringBuilder(file.getValue());
            for (Map.Entry<Integer, String> insert : inserts.getOrDefault(file.getKey(), new TreeMap<>()).descendingMap().entrySet())
                text.insert(insert.getKey(), insert.getValue());
            if (own(file.getKey(), source.root())) texts.put(file.getKey(), text.toString());
        }
        return load(name, source.root(), texts, A4Reporter.NOP);
    }

    /**
     * The offset of the keyword `sig` that declares the signature named at an offset: the last
     * whole word `sig` before it, so that a name such as `signal` is not taken for it.
     */
    private static int keyword(String text, int label) {
        for (int at = text.lastIndexOf("sig", label - 1); at >= 0; at = text.lastIndexOf("sig", at - 1)) {
            boolean before = at == 0 || !Character.isJavaIdentifierPart(text.charAt(at - 1));
            boolean after = at + 3 < text.length() && Character.isWhitespace(text.charAt(at + 3));
            if (before && after) return at;
        }
        return -1;
    }

    /** The offset in a text of a line and a column, both from 1. */
    private static int offset(String text, int line, int column) {
        int offset = 0;
        for (int i = 1; i < line; i++) offset = text.indexOf('\n', offset) + 1;
        return offset + column - 1;
    }

    private Json probes(String name, String file) throws Exception {
        Module module = module(name);
        module.probeNames().clear();
        module.probes().clear();
        for (String line : Files.readAllLines(Path.of(file), StandardCharsets.UTF_8)) {
            if (line.isEmpty()) continue;
            String[] parts = line.split("\t", 2);
            module.probeNames().add(parts[0]);
            module.probes().add(CompUtil.parseOneExpression_fromString(module.world(), parts[1]));
        }
        return new Json().put("probes", module.probes().size());
    }

    /**
     * The options of one command. Partial-instance inference, which tightens bounds from facts
     * of the form `X = e` or `X in e`, is kept for static modules only: without symbolic bounds
     * it would also fix a variable relation from a fact that holds in the first state alone,
     * and give wrong answers on temporal modules (the sibling study's verification, finding 1).
     */
    private A4Options options(boolean partial) {
        A4Options options = new A4Options();
        options.solver = solver;
        options.tempDirectory = temp;
        options.inferPartialInstance = partial;
        return options;
    }

    /**
     * Whether a module, or any module it opens, declares a variable signature or field, as the
     * copy of {@link #variant} does: it decides the options of every command.
     */
    private static boolean temporal(CompModule world) {
        for (Sig sig : world.getAllReachableUserDefinedSigs()) {
            if (sig.isVariable != null) return true;
            for (Field field : sig.getFields()) if (field.isVariable != null) return true;
        }
        return false;
    }

    /** The size of the last translation to SAT: primary variables, variables, clauses. */
    private static final class Sizes extends A4Reporter {
        int primary = -1, variables = -1, clauses = -1;

        @Override
        public void solve(int length, int primary, int variables, int clauses) {
            this.primary = primary;
            this.variables = variables;
            this.clauses = clauses;
        }
    }

    /** Runs a command to its end, or until the watchdog halts the JVM. */
    private A4Solution solve(Module module, Command command, A4Reporter reporter) throws Err {
        Version.experimental = symbolic;
        deadline = System.nanoTime() + timeoutNanos;
        boolean partial = !temporal(module.world());
        try {
            return TranslateAlloyToKodkod.execute_command(reporter, module.world().getAllReachableSigs(), command, options(partial));
        } finally {
            deadline = Long.MAX_VALUE;
        }
    }

    private Json exec(String[] words) throws Exception {
        Module module = module(words[1]);
        int scope = Integer.parseInt(words[3]);
        int steps = Integer.parseInt(words[4]);
        Expr body = CompUtil.parseOneExpression_fromString(module.world(), words[5]);
        Expr facts = module.world().getAllReachableFacts();
        Command command = steps > 1
                ? new Command(false, scope, -1, -1, steps, steps, null, body.and(ExprUnary.Op.ALWAYS.make(null, facts)))
                : new Command(false, scope, -1, -1, null, body.and(facts));
        return answer(module, words[2], command);
    }

    /**
     * Whether some values of its parameters satisfy a predicate. The question is made of the parsed
     * predicate, not of its text; one that quantifies over sets is refused.
     */
    private Json holds(String name, String label, int index, int scope) throws Exception {
        Module module = module(name);
        Func predicate = functions(module.world(), module.root()).get(index);
        Expr some = ExprQt.Op.SOME.make(null, null, predicate.decls, predicate.getBody());
        Expr formula = some.and(module.world().getAllReachableFacts());
        return answer(module, label, new Command(false, scope, -1, -1, null, formula));
    }

    /** Runs a command that four-loops made, and tells what came of it. */
    private Json answer(Module module, String label, Command command) throws Exception {
        long start = System.nanoTime();
        Sizes sizes = new Sizes();
        A4Solution solution = solve(module, command, sizes);
        Json json = new Json().put("label", label).put("outcome", solution.satisfiable() ? "sat" : "unsat")
                .put("ms", (System.nanoTime() - start) / 1_000_000).put("solver", solver.id())
                .put("primary", sizes.primary).put("clauses", sizes.clauses);
        if (solution.satisfiable()) json.put("probes", values(module, solution));
        return json;
    }

    /** The value of each probe in an instance, as a digest of its sorted tuples. */
    private static Json values(Module module, A4Solution solution) throws Exception {
        Json values = new Json();
        for (int i = 0; i < module.probes().size(); i++) {
            Object value = solution.eval(module.probes().get(i));
            List<String> tuples = new ArrayList<>();
            if (value instanceof A4TupleSet set) for (A4Tuple tuple : set) tuples.add(tuple.toString());
            else tuples.add(String.valueOf(value));
            tuples.sort(null);
            byte[] hash = MessageDigest.getInstance("SHA-256").digest(String.join(",", tuples).getBytes(StandardCharsets.UTF_8));
            StringBuilder hex = new StringBuilder();
            for (int b = 0; b < 8; b++) hex.append(String.format("%02x", hash[b]));
            values.put(module.probeNames().get(i), hex.toString());
        }
        return values;
    }

    /**
     * The claims' facts that no instance satisfies together, each with its line and its first line: one is left out for
     * good when the rest still have no instance. The declarations, and the facts of a library, hold throughout. An unsat
     * core would name them all where two are plainly opposed, since Kodkod then answers before any search that a core
     * could be read from. Past the deadline of one command, the facts not yet tried stay.
     */
    private List<Json> conflict(Module module, int scope) throws Err {
        Expr library = ExprConstant.TRUE;
        List<Expr> kept = new ArrayList<>();
        for (CompModule part : module.world().getAllReachableModules()) for (Pair<String, Expr> fact : part.getAllFacts()) {
            Expr stated = fact.b.deNOP();
            if (!own(part.span().filename, module.root())) library = library.and(stated);
            else if (stated instanceof ExprList list && list.op == ExprList.Op.AND) kept.addAll(list.args);
            else kept.add(stated);
        }
        long start = System.nanoTime();
        for (Expr fact : List.copyOf(kept)) {
            if (System.nanoTime() - start > timeoutNanos) break;
            List<Expr> rest = new ArrayList<>(kept);
            rest.remove(fact);
            Expr formula = library.and(ExprList.make(null, null, ExprList.Op.AND, rest));
            if (!solve(module, new Command(false, scope, -1, -1, null, formula), A4Reporter.NOP).satisfiable()) kept = rest;
        }
        List<Json> facts = new ArrayList<>();
        for (Expr fact : kept) {
            Pos span = fact.span();
            String text = span.substring(module.sources().get(span.filename));
            facts.add(new Json().put("line", span.y).put("text", text.strip().lines().findFirst().orElse("")));
        }
        return facts;
    }

    /** Runs one of the module's own commands, as written, so that a deadline costs that one alone. */
    private Json command(String name, int index) throws Exception {
        Module module = module(name);
        Command command = module.world().getAllCommands().get(index);
        long start = System.nanoTime();
        A4Solution solution = solve(module, command, A4Reporter.NOP);
        Json json = new Json().put("label", command.label).put("check", command.check).put("expects", command.expects)
                .put("outcome", solution.satisfiable() ? "sat" : "unsat").put("ms", (System.nanoTime() - start) / 1_000_000);
        if (solution.satisfiable()) json.put("case", found(module, command, solution));
        return json;
    }

    /**
     * An instance as data: the variables of the claim, the atoms of each signature, and the tuples of
     * each field. Alloy names a variable after its command's label, `$EndsOnce_pre`, or bare, `$pre`, for
     * a block without a name of its own; the variables of the predicates that a claim calls bear theirs.
     */
    private static Json found(Module module, Command command, A4Solution solution) throws Err {
        boolean bare = !(command.nameExpr instanceof ExprVar);
        List<Func> called = functions(module.world(), module.root());
        List<Json> variables = new ArrayList<>();
        for (ExprVar skolem : solution.getAllSkolems()) {
            String prefix = bare ? "$" : "$" + command.label + "_";
            if (!skolem.label.startsWith(prefix)) continue;
            if (bare && called.stream().anyMatch(function -> skolem.label.startsWith("$" + strip(function.label) + "_"))) continue;
            List<String> value = new ArrayList<>();
            if (solution.eval(skolem) instanceof A4TupleSet set) for (A4Tuple tuple : set) value.add(String.join(" -> ", tuple(tuple)));
            variables.add(new Json().put("name", skolem.label.substring(prefix.length())).put("value", value));
        }
        Json atoms = new Json();
        Json facts = new Json();
        for (Sig sig : module.world().getAllReachableUserDefinedSigs()) {
            if (!own(sig.pos.filename, module.root())) continue;
            List<String> members = new ArrayList<>();
            for (A4Tuple tuple : solution.eval(sig)) members.add(tuple.atom(0));
            atoms.put(strip(sig.label), members);
            for (Field field : sig.getFields()) {
                List<List<String>> tuples = new ArrayList<>();
                for (A4Tuple tuple : solution.eval(field)) tuples.add(tuple(tuple));
                facts.put(strip(sig.label) + "." + field.label, tuples);
            }
        }
        return new Json().put("variables", variables).put("atoms", atoms).put("facts", facts);
    }

    /** The atoms of a tuple, in order. */
    private static List<String> tuple(A4Tuple tuple) {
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
            if (value instanceof Json json) return json.toString();
            if (value instanceof Number || value instanceof Boolean) return value.toString();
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
                switch (c) {
                    case '"' -> out.append("\\\"");
                    case '\\' -> out.append("\\\\");
                    case '\n' -> out.append("\\n");
                    case '\r' -> out.append("\\r");
                    case '\t' -> out.append("\\t");
                    default -> {
                        if (c < 0x20) out.append(String.format("\\u%04x", (int) c));
                        else out.append(c);
                    }
                }
            }
            return out.append('"').toString();
        }

        @Override
        public String toString() {
            return text + "}";
        }
    }
}
