// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
// Diagnostic only. Load one host function into the alternate Linux process.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>

#ifdef ROOTS
static void (*host)(double, double *, double *);
#define SYMBOL "sincos"
void sincos(double x, double *s, double *c) { host(x, s, c); }
#else
static double (*host)(double);
#define SYMBOL "tanh"
double tanh(double x) { return host(x); }
#endif

__attribute__((constructor)) static void resolve_host(void) {
    void *library = dlopen("/lib/x86_64-linux-gnu/libm.so.6", RTLD_NOW | RTLD_LOCAL);
    if (!library || !(host = dlsym(library, SYMBOL))) {
        abort();
    }
}
