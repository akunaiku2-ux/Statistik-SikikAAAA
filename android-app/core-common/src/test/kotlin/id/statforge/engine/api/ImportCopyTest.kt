package id.statforge.engine.api

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.InputStream
import org.junit.Assert.*
import org.junit.Test

class ImportCopyTest {
    @Test fun copiesWithoutArtificialDatasetSizeLimitWhenSpaceExists() {
        val bytes = ByteArray(150_000) { (it % 251).toByte() }
        val output = ByteArrayOutputStream()
        copyImportWithReserve(ByteArrayInputStream(bytes), output, { 1_000_000 }, reserve = 10)
        assertArrayEquals(bytes, output.toByteArray())
    }
    @Test fun refusesToConsumeReservedSpace() {
        val output = ByteArrayOutputStream()
        assertThrows(InsufficientImportSpace::class.java) {
            copyImportWithReserve(ByteArrayInputStream(byteArrayOf(1, 2)), output, { 101 }, reserve = 100)
        }
        assertEquals(0, output.size())
    }
    @Test fun handlesStreamsReturningZeroWithoutSpinning() {
        val input = object : InputStream() {
            var position = 0
            override fun read(buffer: ByteArray, off: Int, len: Int) = if (position == 0) 0 else -1
            override fun read(): Int = if (position++ == 0) 42 else -1
        }
        val out = ByteArrayOutputStream()
        copyImportWithReserve(input, out, { Long.MAX_VALUE }, reserve = 0)
        assertArrayEquals(byteArrayOf(42), out.toByteArray())
    }
}
