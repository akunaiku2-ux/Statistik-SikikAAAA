#include <iconv.h>

#if defined(__ANDROID__) && __ANDROID_API__ < 28
/* Bionic exposes iconv only from API 28. StatForge requests raw source bytes
 * from ReadStat and decodes them in Rust on older Android releases, so these
 * link-compatible stubs are used only to satisfy the optional conversion API. */
iconv_t iconv_open(const char *tocode, const char *fromcode);
size_t iconv(iconv_t cd, char **inbuf, size_t *inbytesleft,
        char **outbuf, size_t *outbytesleft);
int iconv_close(iconv_t cd);
#endif

/* ICONV_CONST defined by autotools during configure according
 * to the current platform. Some people copy-paste the source code, so
 * provide some fallback logic */
#ifndef ICONV_CONST
#define ICONV_CONST
#endif

typedef ICONV_CONST char ** readstat_iconv_inbuf_t;

typedef struct readstat_charset_entry_s {
    int     code;
    char    name[32];
} readstat_charset_entry_t;
