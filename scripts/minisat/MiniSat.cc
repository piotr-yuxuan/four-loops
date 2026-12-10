/*
 * Kodkod -- Copyright (c) 2005-present, Emina Torlak
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in
 * all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
 * THE SOFTWARE.
 */
// four-loops' JNI wrapper of MiniSat for Alloy 6.2's class
// org.alloytools.solvers.natv.minisat.MiniSat, which scripts/build-native-solvers.sh compiles
// in place of upstream's native-code/minisat/MiniSat.cc (AlloyTools/org.alloytools.alloy at
// 794226dd). Upstream's solves with a plain Minisat::Solver; this one also runs MiniSat 2.2's
// preprocessing, SatELite's variable elimination, on a first solve that a plain search does
// not decide within a budget. Elimination costs more than the whole search of most problems
// that Alloy gives, and saves most of the search of the hard ones.
//
// Elimination removes the clauses of the variables it eliminates, and MiniSat 2.2 cannot bring
// a variable back. Kodkod adds every variable in one call, so the wrapper cannot tell which
// variables a later clause may name, to freeze them; it keeps a copy of the clauses instead.
// Kodkod blocks each instance it finds with a clause added after the solve, whether or not it
// asks for the next: such additions wait in the copy, and only a solve after them rebuilds the
// solver from it, without preprocessing, to solve incrementally from then on. While a clause
// waits, addClause answers true, and the formula's satisfiability shows at the next solve; in
// Alloy 6.2, only NativeSolver's count of clauses reads that answer.
#include <cstdint>
#include <vector>

#include <jni.h>
#include <minisat/simp/SimpSolver.h>
#include "AlloyMiniSat.h"

#define NS(name) Java_org_alloytools_solvers_natv_minisat_MiniSat_ ## name

// The plain search's share of a first solve, in propagations per literal of the formula, past
// which the solver preprocesses: deterministic, unlike time, and in proportion to the formula,
// unlike conflicts. 16 had the smallest worst case of the budgets measured, at most about twice
// elimination's own cost spent before it (four-loops' plan 004). The build script compiles a
// variant with 0, which preprocesses every satisfiable first solve, for its check.
#ifndef FOUR_LOOPS_MINISAT_BUDGET
#define FOUR_LOOPS_MINISAT_BUDGET 16
#endif

using namespace Minisat;

namespace {

enum class Phase {
    // No solve yet: additions go to the solver and to the copy.
    Building,
    // Solved once with elimination, and satisfiable; nothing added since.
    Eliminated,
    // Added to since the elimination: additions wait in the copy, and the next solve rebuilds.
    Pending,
    // Additions go to the solver alone, which holds every clause or is unsatisfiable for good.
    Direct,
};

struct Peer {
    SimpSolver* solver;
    // The clauses added while the solver may have to be rebuilt, each ended by 0.
    std::vector<int> clauses;
    int64_t literals = 0;
    int variables = 0;
    Phase phase = Phase::Building;

    ~Peer() { delete solver; }
};

Lit literal(int value) {
    return value > 0 ? mkLit(value - 1) : ~mkLit(-value - 1);
}

// A solver that never preprocesses, as MiniSat's own -no-pre makes it.
SimpSolver* plain() {
    SimpSolver* solver = new SimpSolver();
    solver->eliminate(true);
    return solver;
}

// Replaces the peer's solver with an empty one, then gives it every variable and clause of the
// copy; the old one goes first, so that the two are never held at once.
void reload(Peer* peer, SimpSolver* solver) {
    delete peer->solver;
    peer->solver = solver;
    while (solver->nVars() < peer->variables) solver->newVar();
    vec<Lit> lits;
    for (int value : peer->clauses) {
        if (value != 0) {
            lits.push(literal(value));
        } else {
            solver->addClause(lits);
            lits.clear();
        }
    }
}

}  // namespace

JNIEXPORT jlong JNICALL NS(make)(JNIEnv*, jclass) {
    return (jlong) new Peer{plain()};
}

JNIEXPORT void JNICALL NS(free)(JNIEnv*, jobject, jlong peer) {
    delete (Peer*) peer;
}

JNIEXPORT void JNICALL NS(addVariables)(JNIEnv*, jobject, jlong peer, jint numVars) {
    Peer* p = (Peer*) peer;
    p->variables += numVars;
    if (p->phase == Phase::Eliminated) p->phase = Phase::Pending;
    if (p->phase == Phase::Pending) return;
    for (int i = 0; i < numVars; ++i) p->solver->newVar();
}

JNIEXPORT jboolean JNICALL NS(addClause)(JNIEnv* env, jobject, jlong peer, jintArray clause) {
    Peer* p = (Peer*) peer;
    jint* buf = env->GetIntArrayElements(clause, nullptr);
    // Out of memory: the JVM throws once this returns.
    if (buf == nullptr) return JNI_FALSE;
    jsize length = env->GetArrayLength(clause);
    if (p->phase == Phase::Eliminated) p->phase = Phase::Pending;
    if (p->phase != Phase::Direct) {
        p->clauses.insert(p->clauses.end(), buf, buf + length);
        p->clauses.push_back(0);
        p->literals += length;
    }
    bool ok = true;
    if (p->phase != Phase::Pending) {
        vec<Lit> lits;
        for (jsize i = 0; i < length; ++i) lits.push(literal(buf[i]));
        p->solver->addClause(lits);
        ok = p->solver->okay();
    }
    env->ReleaseIntArrayElements(clause, buf, JNI_ABORT);
    return ok;
}

JNIEXPORT jboolean JNICALL NS(solve)(JNIEnv*, jobject, jlong peer) {
    Peer* p = (Peer*) peer;
    if (p->phase == Phase::Pending) {
        reload(p, plain());
        p->phase = Phase::Direct;
    }
    bool sat;
    if (p->phase == Phase::Building) {
        p->solver->setPropBudget(FOUR_LOOPS_MINISAT_BUDGET * p->literals);
        lbool decided = p->solver->solveLimited(vec<Lit>(), false, false);
        p->solver->budgetOff();
        if (decided == l_Undef) {
            reload(p, new SimpSolver());
            // Eliminates, searches, extends the model to the eliminated variables, then turns
            // preprocessing off for good.
            sat = p->solver->solve(true, true);
            p->phase = sat ? Phase::Eliminated : Phase::Direct;
        } else {
            sat = decided == l_True;
            p->phase = Phase::Direct;
        }
    } else {
        sat = p->solver->solve(false, false);
    }
    if (p->phase == Phase::Direct) std::vector<int>().swap(p->clauses);
    return sat;
}

JNIEXPORT jboolean JNICALL NS(valueOf)(JNIEnv*, jobject, jlong peer, jint var) {
    // A variable added since the last solve has no value in its model: false, as for any
    // variable that the model leaves unassigned.
    const vec<lbool>& model = ((Peer*) peer)->solver->model;
    return var <= model.size() && model[var - 1] == l_True;
}
