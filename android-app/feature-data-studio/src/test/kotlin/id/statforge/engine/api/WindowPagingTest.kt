package id.statforge.engine.api

import org.junit.Assert.*
import org.junit.Test
import java.lang.reflect.Proxy

class WindowPagingTest {
    private val column = DatasetColumn(0, "x", null, "f64", "scale", missingCount = 0)
    private val dataset = DatasetInfo("d", "Data", 100001, 1, 5, false, false, false, splitColumns = emptyList(), columns = listOf(column))
    private var calls = 0
    private var revision = 5
    private val session = Proxy.newProxyInstance(EngineSession::class.java.classLoader, arrayOf(EngineSession::class.java)) { _, method, args ->
        if (method.name != "datasetRows") error("Unexpected method ${method.name}")
        calls++
        val offset = args[1] as Long
        val count = minOf(args[2] as Int, (dataset.rowCount - offset).toInt())
        val values = List(count) { "1" }.joinToString(",")
        val flags = List(count) { "false" }.joinToString(",")
        """{"dataset_id":"d","revision":$revision,"offset":$offset,"row_count":$count,"columns":[{"index":0,"name":"x","values":[$values],"user_missing_flags":[$flags]}]}"""
    } as EngineSession

    @Test fun onlyLoadsNeededPagesAndEvictsOldEntries() {
        val pages = WindowPaging(pageSize = 100, maxPages = 2)
        assertEquals(100000L, pages.page(session, dataset, 100000, listOf(0)).offset)
        assertEquals(1, pages.page(session, dataset, 100000, listOf(0)).rowCount)
        pages.page(session, dataset, 100, listOf(0))
        pages.page(session, dataset, 200, listOf(0))
        pages.page(session, dataset, 100000, listOf(0))
        assertEquals(4, calls)
    }
    @Test fun rejectsStaleRevisionWithoutCachingIt() {
        val pages = WindowPaging()
        revision = 6
        assertThrows(IllegalArgumentException::class.java) { pages.page(session, dataset, 0, listOf(0)) }
        revision = 5
        pages.page(session, dataset, 0, listOf(0))
        assertEquals(2, calls)
    }
    @Test fun rejectsOutOfBoundsBeforeCallingEngine() {
        assertThrows(IllegalArgumentException::class.java) { WindowPaging().page(session, dataset, 100001, listOf(0)) }
        assertEquals(0, calls)
    }
}
