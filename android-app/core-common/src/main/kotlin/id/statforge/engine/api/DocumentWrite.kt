package id.statforge.engine.api

import java.io.IOException
import java.io.OutputStream

/** Request truncation explicitly. The provider remains responsible for honoring its mode. */
fun writeSelectedDocument(open: (String) -> OutputStream?, write: (OutputStream) -> Unit) {
    val output = open("wt") ?: throw IOException("Document provider returned no output stream")
    output.use(write)
}
