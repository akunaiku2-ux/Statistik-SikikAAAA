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
    @Test fun largeWideDatasetRequestsOnlyBoundedRowAndColumnWindows() {
        val columns = (0 until 30).map { column.copy(index = it, name = "v$it") }
        val metadata = dataset.copy(rowCount = 100_001, columnCount = columns.size, columns = columns)
        val requests = mutableListOf<Triple<Long, Int, List<Int>>>()
        val gateway = Proxy.newProxyInstance(EngineSession::class.java.classLoader, arrayOf(EngineSession::class.java)) { _, method, args ->
            require(method.name == "datasetRows")
            val offset = args[1] as Long
            val limit = args[2] as Int
            val indices = (args[3] as IntArray).toList()
            requests += Triple(offset, limit, indices)
            val count = minOf(limit.toLong(), metadata.rowCount - offset).toInt()
            val values = List(count) { "1" }.joinToString(",")
            val flags = List(count) { "false" }.joinToString(",")
            val result = indices.joinToString(",") { i ->
                """{"index":$i,"name":"v$i","values":[$values],"user_missing_flags":[$flags]}"""
            }
            """{"dataset_id":"d","revision":5,"offset":$offset,"row_count":$count,"columns":[$result]}"""
        } as EngineSession
        val paging = WindowPaging(pageSize = 50, maxPages = 2)
        for (offset in listOf(0, 10, 20)) {
            val indices = columnWindow(columns, offset).map { it.index }
            assertEquals(50, paging.page(gateway, metadata, 50_000, indices).rowCount)
            assertEquals(1, paging.page(gateway, metadata, 100_000, indices).rowCount)
        }
        assertEquals(6, requests.size)
        assertTrue(requests.all { (_, limit, indices) -> limit == 50 && indices.size == 10 })
        assertEquals(listOf(20, 21, 22, 23, 24, 25, 26, 27, 28, 29), requests.last().third)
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
    @Test fun normalizesColumnOrderAndRejectsIncorrectNames() {
        val metadata = dataset.copy(rowCount = 2, columnCount = 2, columns = listOf(column, column.copy(index = 1, name = "y")))
        var wrongName = false
        val gateway = Proxy.newProxyInstance(EngineSession::class.java.classLoader, arrayOf(EngineSession::class.java)) { _, method, _ ->
            require(method.name == "datasetRows")
            val name = if (wrongName) "wrong" else "y"
            """{"dataset_id":"d","revision":5,"offset":0,"row_count":2,"columns":[{"index":1,"name":"$name","values":[3,4],"user_missing_flags":[false,false]},{"index":0,"name":"x","values":[1,2],"user_missing_flags":[false,false]}]}"""
        } as EngineSession
        val paging = WindowPaging()
        assertEquals(listOf(0, 1), paging.page(gateway, metadata, 0, listOf(0, 1)).columns.map { it.index })
        paging.clear()
        wrongName = true
        assertThrows(IllegalArgumentException::class.java) { paging.page(gateway, metadata, 0, listOf(0, 1)) }
        wrongName = false
        assertEquals(listOf(1, 0), paging.page(gateway, metadata, 0, listOf(1, 0)).columns.map { it.index })
    }

    @Test fun advancesThroughShortWindowsWithoutRepeatingTheSameRows() {
        val metadata = dataset.copy(rowCount = 95)
        val offsets = mutableListOf<Long>()
        val gateway = Proxy.newProxyInstance(EngineSession::class.java.classLoader, arrayOf(EngineSession::class.java)) { _, method, args ->
            require(method.name == "datasetRows")
            val offset = args[1] as Long
            offsets.add(offset)
            val count = minOf(20, (metadata.rowCount - offset).toInt())
            val values = (0 until count).joinToString(",") { (offset + it).toString() }
            val flags = List(count) { "false" }.joinToString(",")
            """{"dataset_id":"d","revision":5,"offset":$offset,"row_count":$count,"columns":[{"index":0,"name":"x","values":[$values],"user_missing_flags":[$flags]}]}"""
        } as EngineSession
        val paging = WindowPaging(pageSize = 50, maxPages = 4)
        var cursor = 0L
        val visited = mutableListOf<Long>()
        while (cursor < metadata.rowCount) {
            val page = paging.page(gateway, metadata, cursor, listOf(0))
            visited.addAll((0 until page.rowCount).map { page.offset + it })
            cursor = page.offset + page.rowCount
        }
        assertEquals((0L until 95L).toList(), visited)
        assertEquals(0L, offsets.first())
        assertTrue(offsets.contains(20L))
        assertTrue(offsets.contains(40L))
        assertEquals(80L, paging.page(gateway, metadata, 90, listOf(0)).offset)
        val cold = WindowPaging(pageSize = 50, maxPages = 2)
        assertEquals(80L, cold.page(gateway, metadata, 80, listOf(0)).offset)
        val overlapping = WindowPaging(pageSize = 50, maxPages = 4)
        assertEquals(50L, overlapping.page(gateway, metadata, 50, listOf(0)).offset)
        assertEquals(40L, overlapping.page(gateway, metadata, 40, listOf(0)).offset)
        assertEquals(60L, overlapping.page(gateway, metadata, 60, listOf(0)).offset)
    }

}
