#include <stdbool.h>
#include <stdint.h>
int clamp(int x, int lo, int hi);
int average(int a, int b);
bool add_fits(int a, int b, int *sum);
int divide(int a, int b);
uint32_t rotate(uint32_t x, unsigned n);
uint8_t wrap(uint8_t a, uint8_t b);
int bits(uint32_t x);
double fahrenheit(double c);
long whole(double x);
int digit(char c);
