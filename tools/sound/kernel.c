// The loops that Python would take all night for. kit.py builds this file and calls it.
//   cc -O3 -march=native -ffast-math -shared -fPIC kernel.c -o kernel.so -lm
#include <math.h>
#include <stdlib.h>
#include <string.h>

#define TAU 6.283185307179586
#define BLOCK 32

/// Things that ring by themselves: every mode is struck once at the beginning and dies away on its own.
/// `t60` is the time it takes to fall by 60 dB. `bend` may be 0, or holds one factor of pitch for every BLOCK samples.
void ring(double *out, long n, double sr, long m, const double *f, const double *a, const double *t60, const double *ph, const double *bend) {
  for (long k = 0; k < m; k++) {
    if (f[k] <= 0 || f[k] >= sr * 0.49 || a[k] == 0) continue;
    double d = 6.907755278982137 / (t60[k] * sr);
    long end = (long)(fmin((double)n, (13.8 + log(fabs(a[k]) + 1e-9)) / d + 1));
    if (end <= 0) continue;
    double re = a[k] * cos(ph[k]), im = a[k] * sin(ph[k]), g = exp(-d);
    double w = TAU * f[k] / sr, c = g * cos(w), s = g * sin(w);
    for (long i = 0; i < end; i += BLOCK) {
      if (bend) c = g * cos(w * bend[i / BLOCK]), s = g * sin(w * bend[i / BLOCK]);
      long to = i + BLOCK < end ? i + BLOCK : end;
      for (long j = i; j < to; j++) {
        out[j] += im;
        double r = re * c - im * s;
        im = re * s + im * c;
        re = r;
      }
    }
  }
}

/// Things that are driven: the same modes, but with a force `x` acting on them for as long as it likes.
void drive(double *out, long n, double sr, long m, const double *f, const double *a, const double *t60, const double *x, long nx) {
  for (long k = 0; k < m; k++) {
    if (f[k] <= 0 || f[k] >= sr * 0.49 || a[k] == 0) continue;
    double g = exp(-6.907755278982137 / (t60[k] * sr)), w = TAU * f[k] / sr, c = g * cos(w), s = g * sin(w);
    double re = 0, im = 0, b = a[k];
    long end = nx < n ? nx : n;
    for (long i = 0; i < end; i++) {
      double r = re * c - im * s + x[i];
      im = re * s + im * c;
      re = r;
      out[i] += b * im;
    }
    double dead = 1e-12 / (fabs(b) + 1e-30);
    for (long i = end; i < n; i++) {
      double r = re * c - im * s;
      im = re * s + im * c;
      re = r;
      out[i] += b * im;
      if ((i & 1023) == 0 && re * re + im * im < dead) break;
    }
  }
}

/// A crowd of tiny events: each a short damped tone that begins at sample `at`. Paper, crumbs and brushes are made of these.
void pings(double *out, long n, double sr, long m, const long *at, const double *f, const double *a, const double *t60, const double *ph) {
  for (long k = 0; k < m; k++) {
    if (at[k] < 0 || at[k] >= n || f[k] <= 0 || f[k] >= sr * 0.49) continue;
    double g = exp(-6.907755278982137 / (t60[k] * sr)), w = TAU * f[k] / sr, c = g * cos(w), s = g * sin(w);
    double re = a[k] * cos(ph[k]), im = a[k] * sin(ph[k]);
    long end = at[k] + (long)(t60[k] * sr * 1.2) + 1;
    if (end > n) end = n;
    for (long i = at[k]; i < end; i++) {
      out[i] += im;
      double r = re * c - im * s;
      im = re * s + im * c;
      re = r;
    }
  }
}

/// A filter whose corner may move with every sample. `kind`: 0 lets the low through, 1 the band (its peak at 1), 2 the high.
void sweep(double *x, long n, double sr, const double *fc, double q, int kind) {
  double a = 0, b = 0, k = 1 / q;
  for (long i = 0; i < n; i++) {
    double f = fc[i] < 10 ? 10 : fc[i] > sr * 0.47 ? sr * 0.47 : fc[i];
    double g = tan(M_PI * f / sr), a1 = 1 / (1 + g * (g + k)), a2 = g * a1, a3 = g * a2;
    double v3 = x[i] - b, v1 = a1 * a + a2 * v3, v2 = b + a2 * a + a3 * v3;
    a = 2 * v1 - a;
    b = 2 * v2 - b;
    x[i] = kind == 0 ? v2 : kind == 1 ? k * v1 : x[i] - k * v1 - v2;
  }
}

/// A row of tones in step with each other, each with its own loudness from moment to moment: `amp` holds `hops` rows of `m`,
/// one for every `hop` samples. `phase` is the common one in turns, `ratio` what each multiplies it by, `ph` where each begins.
void chorus(double *out, long n, const double *phase, long m, const double *ratio, const double *ph, const double *amp, long hops, long hop) {
  for (long k = 0; k < m; k++)
    for (long h = 0; h < hops; h++) {
      double a = amp[h * m + k], b = amp[(h + 1 < hops ? h + 1 : h) * m + k];
      if (a == 0 && b == 0) continue;
      long from = h * hop, to = from + hop < n ? from + hop : n;
      double d = (b - a) / hop;
      for (long i = from; i < to; i++, a += d) out[i] += a * sin(TAU * (phase[i] * ratio[k]) + ph[k]);
    }
}

/// How loud something is around every moment, quick to rise and slow to fall.
void follow(const double *x, double *out, long n, double sr, double up, double down) {
  double e = 0, u = 1 - exp(-1 / (up * sr)), d = 1 - exp(-1 / (down * sr));
  for (long i = 0; i < n; i++) {
    double v = fabs(x[i]);
    e += (v - e) * (v > e ? u : d);
    out[i] = e;
  }
}

/// Takes `x` at moving places (in samples) with a smooth curve through four neighbours: tape that runs slower or faster.
void tape(const double *x, long nx, const double *at, double *out, long n) {
  for (long i = 0; i < n; i++) {
    double p = at[i];
    long j = (long)floor(p);
    double t = p - j;
    if (j < 1 || j + 2 >= nx) {
      out[i] = 0;
      continue;
    }
    double a = x[j - 1], b = x[j], c = x[j + 1], d = x[j + 2];
    out[i] = b + 0.5 * t * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a)));
  }
}

/// A voice: pulses of a throat and some breath through five resonances that move. `f0` in Hz per sample (0 is silence), `open` how
/// much of a period the throat stands open, `form` holds for every BLOCK samples five frequencies, five widths, five gains and
/// the share of breath.
void throat(double *out, long n, double sr, const double *f0, const double *loud, double open, const double *form, unsigned seed) {
  double ph = 0, z1[5] = {0}, z2[5] = {0}, tilt = 0, was = 0;
  unsigned r = seed | 1;
  for (long i = 0; i < n; i++) {
    const double *p = form + 16 * (i / BLOCK);
    double src = 0;
    r ^= r << 13, r ^= r >> 17, r ^= r << 5;
    double hiss = (double)(int)r / 2147483648.0;
    if (f0[i] > 0) {
      ph += f0[i] / sr;
      if (ph >= 1) ph -= 1;
      // Rosenberg's pulse: opens slowly, shuts quickly.
      double a = open * 0.7, b = open * 0.3, g = ph < a ? 0.5 * (1 - cos(M_PI * ph / a)) : ph < a + b ? cos(0.5 * M_PI * (ph - a) / b) : 0;
      src = (g - was) * sr / 2500;
      was = g;
      src += p[15] * hiss * (0.25 + g);
    } else src = p[15] * hiss * 0.6;
    tilt += (src - tilt) * 0.5;
    double y = 0;
    for (int k = 0; k < 5; k++) {
      double w = TAU * p[k] / sr, q = exp(-M_PI * p[5 + k] / sr);
      // Every resonance is as tall as `gains` says, wherever it stands.
      double v = tilt * (1 - q) * 4 * sin(w) + 2 * q * cos(w) * z1[k] - q * q * z2[k];
      z2[k] = z1[k];
      z1[k] = v;
      y += (k & 1 ? -1 : 1) * p[10 + k] * v;
    }
    out[i] += y * loud[i];
  }
}
