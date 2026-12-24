/* Own Excel C API declarations, for 64-bit Windows only; no SDK headers. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
  union {
    double num;
    XCHAR *str;
    int32_t err;
    int32_t xbool;
    int32_t w;
    struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
    unsigned char padding[24];
  } val;
  uint32_t xltype;
};
/* The union's largest ABI member occupies 24 bytes, aligned to 8. The 4-byte
 * tag starts at 24; trailing alignment adds 4 bytes, making 32 in total. */
_Static_assert(sizeof(void *) == 8, "64-bit pointers required");
_Static_assert(sizeof(XLOPER12) == 32, "Excel operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel operand tag offset");
#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeBool 0x0004U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeNil 0x0100U
#define xltypeInt 0x0800U
#define xlbitXLFree 0x1000U
#define xlbitDLLFree 0x4000U
#define xlerrValue 15
#define xlerrNum 36
#define xlerrNA 42
#define xlretSuccess 0
#define xlSpecial 0x4000
#define xlFree (0 | xlSpecial)
#define xlCoerce (2 | xlSpecial)
#define xlGetName (9 | xlSpecial)
#define xlfRegister 149
#endif
