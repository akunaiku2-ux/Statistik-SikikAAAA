package id.statforge.engine.api

import java.io.ByteArrayOutputStream
import java.io.IOException
import org.junit.Assert.*
import org.junit.Test

class DocumentWriteTest {
    private class RecordingStream : ByteArrayOutputStream() {
        var closed = false
        override fun close() { closed = true; super.close() }
    }

    @Test fun requestsTruncationAndClosesAfterWriting() {
        var requested = ""
        val output = RecordingStream()
        writeSelectedDocument({ mode -> requested = mode; output }) { it.write(byteArrayOf(1, 2, 3)) }
        assertEquals("wt", requested)
        assertArrayEquals(byteArrayOf(1, 2, 3), output.toByteArray())
        assertTrue(output.closed)
    }

    @Test fun failureIsPropagatedAndOpenedStreamIsClosed() {
        val output = RecordingStream()
        assertThrows(IOException::class.java) {
            writeSelectedDocument({ output }) { throw IOException("write failure") }
        }
        assertTrue(output.closed)
        assertThrows(IOException::class.java) { writeSelectedDocument({ null }) { fail("not opened") } }
        assertThrows(IllegalArgumentException::class.java) {
            writeSelectedDocument({ throw IllegalArgumentException("mode unsupported") }) { fail("not opened") }
        }
    }
}
