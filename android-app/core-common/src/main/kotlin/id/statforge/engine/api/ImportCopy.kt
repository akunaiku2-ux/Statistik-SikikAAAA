package id.statforge.engine.api

import java.io.IOException
import java.io.InputStream
import java.io.OutputStream

class InsufficientImportSpace : IOException("Insufficient temporary import space")

/** Streaming copy that preserves a free-space reserve. Callers own both streams and cleanup. */
fun copyImportWithReserve(input: InputStream, output: OutputStream, freeBytes: () -> Long, reserve: Long = 32L * 1024 * 1024) {
    require(reserve >= 0)
    val buffer = ByteArray(64 * 1024)
    while (true) {
        val count = input.read(buffer)
        if (count < 0) return
        val actual = if (count == 0) {
            val value = input.read()
            if (value < 0) return
            buffer[0] = value.toByte()
            1
        } else count
        val free = freeBytes()
        if (free < reserve || actual.toLong() > free - reserve) throw InsufficientImportSpace()
        output.write(buffer, 0, actual)
    }
}
