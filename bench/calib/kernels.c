/*
 * Pure-compute kernels for estimating the cost of x86-64 emulation (Rosetta 2) on Apple
 * silicon. The same source is compiled for arm64 and for x86_64; the x86_64 binary runs
 * translated. The ratio of the two times is the emulation factor for this kind of code.
 *
 * The kernels mimic what a SPICE engine spends its time on: dense and banded LU (matrix
 * solve), junction-model evaluation (exp/log/pow/sqrt), and branchy integer code (sorting,
 * hashing, pointer chasing). Each kernel is timed internally (monotonic clock, best of N
 * repetitions), so process start-up is excluded. Output: one JSON object on stdout.
 *
 *   cc -O2 -arch arm64  -o kernels_arm64  kernels.c -lm
 *   cc -O2 -arch x86_64 -o kernels_x86_64 kernels.c -lm
 */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double now(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec + 1e-9 * ts.tv_nsec;
}

static uint64_t rng = 88172645463325252ull;
static double urand(void) {
    rng ^= rng << 13;
    rng ^= rng >> 7;
    rng ^= rng << 17;
    return (rng >> 11) * (1.0 / 9007199254740992.0);
}

static volatile double sink;

/* Dense LU with partial pivoting, n x n, repeated. */
static void k_dense_lu(int reps) {
    const int n = 160;
    double *a = malloc(sizeof(double) * n * n), *a0 = malloc(sizeof(double) * n * n);
    for (int i = 0; i < n * n; i++) a0[i] = urand() - 0.5;
    for (int i = 0; i < n; i++) a0[i * n + i] += n;
    double acc = 0;
    for (int r = 0; r < reps; r++) {
        memcpy(a, a0, sizeof(double) * n * n);
        for (int k = 0; k < n; k++) {
            int p = k;
            for (int i = k + 1; i < n; i++)
                if (fabs(a[i * n + k]) > fabs(a[p * n + k])) p = i;
            if (p != k)
                for (int j = 0; j < n; j++) {
                    double t = a[k * n + j];
                    a[k * n + j] = a[p * n + j];
                    a[p * n + j] = t;
                }
            double piv = a[k * n + k];
            for (int i = k + 1; i < n; i++) {
                double l = a[i * n + k] / piv;
                a[i * n + k] = l;
                for (int j = k + 1; j < n; j++) a[i * n + j] -= l * a[k * n + j];
            }
        }
        acc += a[(n - 1) * n + n - 1];
    }
    sink = acc;
    free(a);
    free(a0);
}

/* Banded LU of a 2-D 5-point mesh (bandwidth = mesh side): the access pattern of a
 * circuit-matrix factorization and solve. */
static void k_sparse(int reps) {
    const int side = 60, n = side * side, bw = side;
    double *band = malloc(sizeof(double) * n * (2 * bw + 1));
    double *x = malloc(sizeof(double) * n), *b = malloc(sizeof(double) * n);
    double acc = 0;
    for (int r = 0; r < reps; r++) {
        memset(band, 0, sizeof(double) * n * (2 * bw + 1));
#define B(i, j) band[(size_t)(i) * (2 * bw + 1) + ((j) - (i) + bw)]
        for (int i = 0; i < side; i++)
            for (int j = 0; j < side; j++) {
                int k = i * side + j;
                B(k, k) = 4.0 + 1e-3 * (r + 1);
                if (j + 1 < side) B(k, k + 1) = B(k + 1, k) = -1.0;
                if (i + 1 < side) B(k, k + side) = B(k + side, k) = -1.0;
                b[k] = urand();
            }
        for (int k = 0; k < n; k++) {
            double piv = B(k, k);
            int iend = k + bw < n ? k + bw : n - 1;
            for (int i = k + 1; i <= iend; i++) {
                double l = B(i, k) / piv;
                if (l == 0.0) continue;
                B(i, k) = l;
                for (int j = k + 1; j <= iend; j++) B(i, j) -= l * B(k, j);
                b[i] -= l * b[k];
            }
        }
        for (int k = n - 1; k >= 0; k--) {
            double s = b[k];
            int jend = k + bw < n ? k + bw : n - 1;
            for (int j = k + 1; j <= jend; j++) s -= B(k, j) * x[j];
            x[k] = s / B(k, k);
        }
#undef B
        acc += x[n / 2];
    }
    sink = acc;
    free(band);
    free(x);
    free(b);
}

/* Junction-model evaluation: diode/BJT-like current and conductance with limiting. */
static void k_device(int reps) {
    const int n = 200000;
    double acc = 0, vt = 0.025852, is = 1e-14;
    for (int r = 0; r < reps; r++) {
        double v = -1.0;
        for (int i = 0; i < n; i++) {
            v += 1.0 / n;
            double vd = v < 0.8 ? v : 0.8 + vt * log1p((v - 0.8) / vt);
            double e = exp(vd / vt);
            double id = is * (e - 1.0), gd = is * e / vt;
            double cj = 1e-12 / pow(1.0 - fmin(vd, 0.5) / 0.7, 0.4);
            double q = sqrt(1.0 + 4.0 * id / 0.08);
            acc += id / q + gd * 1e-3 + cj + tanh(v * 3.0) * 1e-6;
        }
    }
    sink = acc;
}

static int cmp(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

/* Branchy integer/pointer code: sorting, hashing, pointer chasing (netlist and time-step
 * bookkeeping). */
static void k_branchy(int reps) {
    const int n = 200000;
    double *v = malloc(sizeof(double) * n);
    int *next = malloc(sizeof(int) * n);
    uint64_t h = 1469598103934665603ull;
    for (int r = 0; r < reps; r++) {
        for (int i = 0; i < n; i++) v[i] = urand();
        qsort(v, n, sizeof(double), cmp);
        for (int i = 0; i < n; i++) next[i] = (int)(v[i] * (n - 1));
        int p = 0;
        for (int i = 0; i < n; i++) {
            p = next[p];
            h = (h ^ (uint64_t)p) * 1099511628211ull;
        }
    }
    sink = (double)h + v[0];
    free(v);
    free(next);
}

static double best(void (*k)(int), int reps, int tries) {
    double b = 1e30;
    for (int t = 0; t < tries; t++) {
        double t0 = now();
        k(reps);
        double dt = now() - t0;
        if (dt < b) b = dt;
    }
    return b;
}

int main(int argc, char **argv) {
    int tries = argc > 1 ? atoi(argv[1]) : 5;
#if defined(__x86_64__)
    const char *arch = "x86_64";
#elif defined(__aarch64__)
    const char *arch = "arm64";
#else
    const char *arch = "other";
#endif
    double d = best(k_dense_lu, 150, tries);
    double s = best(k_sparse, 20, tries);
    double e = best(k_device, 30, tries);
    double b = best(k_branchy, 5, tries);
    printf("{\"arch\": \"%s\", \"dense_lu\": %.6f, \"sparse_band\": %.6f, \"device_eval\": %.6f, \"branchy\": %.6f}\n",
           arch, d, s, e, b);
    return 0;
}
