package id.statforge.app

import id.statforge.engine.api.EngineJob
import id.statforge.engine.api.EngineGateway
import id.statforge.engine.api.EngineSession
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test

class AutomaticValidationTest {
    @Test fun validatesWithoutCheckAndIgnoresObsoleteReplies() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val firstStarted = CompletableDeferred<Unit>()
        val release = CountDownLatch(1)
        val requests = java.util.Collections.synchronizedList(mutableListOf<String>())
        val session = object : EngineSession by fake.session {
            override fun validateRequest(requestJson: String): String {
                requests.add(requestJson)
                if (requests.size == 1) {
                    firstStarted.complete(Unit)
                    check(release.await(5, TimeUnit.SECONDS))
                    return """{"ok":false,"issues":[]}"""
                }
                return """{"ok":true,"issues":[]}"""
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()); controller.toggleColumn("variables", "score") }
            withTimeout(5000) { firstStarted.await() }
            assertTrue(controller.state.value.validating)
            withContext(dispatcher) { controller.editSeed("42") }
            assertEquals("42", controller.state.value.seedDraft)
            assertNull(controller.state.value.validation)
            release.countDown()
            val valid = withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            assertEquals("42", valid.seedDraft)
            assertTrue(requests.last().contains("\"seed\":42"))
            withContext(dispatcher) { controller.run() }
            val result = withTimeout(5000) { controller.state.first { it.result != null && !it.busy } }
            assertEquals(Workspace.Output, result.workspace)
        } finally {
            release.countDown()
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }
    @Test fun invalidResponseNeverStartsJob() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val session = object : EngineSession by fake.session {
            override fun validateRequest(requestJson: String) = """{"ok":false,"issues":[]}"""
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()); controller.toggleColumn("variables", "score") }
            withTimeout(5000) { controller.state.first { it.validation?.ok == false && !it.validating } }
            withContext(dispatcher) { controller.run() }
            assertEquals(0, fake.session.runCount)
            assertNull(controller.state.value.result)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun interruptedValidationResumesAfterReadingDataset() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false, dispatcher) { fake }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            // Both calls execute in one dispatcher turn, before the debounce can finish.
            withContext(dispatcher) {
                controller.chooseMethod(ready.methods.single())
                controller.toggleColumn("variables", "score")
                assertTrue(controller.state.value.validating)
                controller.inspectColumn(0)
            }
            val valid = withTimeout(5000) { controller.state.first { it.inspectedColumn != null && it.validation?.ok == true && !it.validating && !it.busy } }
            assertEquals("score", valid.form?.roles?.get("variables")?.single())
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun failedReadKeepsErrorWhileValidationResumes() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val session = object : EngineSession by fake.session {
            override fun datasetColumnProfile(datasetId: String, col: Int): String = error("read failure")
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) {
                controller.chooseMethod(ready.methods.single())
                controller.toggleColumn("variables", "score")
                controller.inspectColumn(0)
            }
            val valid = withTimeout(5000) { controller.state.first { it.error != null && it.validation?.ok == true && !it.validating && !it.busy } }
            assertNotNull(valid.error)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun immediateCancelPreventsJobFromStarting() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val controller = WorkspaceController(false, dispatcher) { fake }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()); controller.toggleColumn("variables", "score") }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            withContext(dispatcher) {
                controller.run()
                assertTrue(controller.state.value.jobActive)
                controller.cancelRun()
            }
            withTimeout(5000) { controller.state.first { !it.busy && !it.jobActive } }
            assertEquals(0, fake.session.runCount)
            assertNull(controller.state.value.result)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun cancelDuringEngineValidationPreventsJobStart() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val entered = CompletableDeferred<Unit>()
        val release = CountDownLatch(1)
        val calls = java.util.concurrent.atomic.AtomicInteger()
        val session = object : EngineSession by fake.session {
            override fun validateRequest(requestJson: String): String {
                if (calls.incrementAndGet() == 2) {
                    entered.complete(Unit)
                    check(release.await(5, TimeUnit.SECONDS))
                }
                return """{"ok":true,"issues":[]}"""
            }
        }
        val gateway = object : EngineGateway by fake {
            override fun newSession() = session
        }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()); controller.toggleColumn("variables", "score") }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            withContext(dispatcher) { controller.run() }
            withTimeout(5000) { entered.await() }
            withContext(dispatcher) { controller.cancelRun() }
            release.countDown()
            withTimeout(5000) { controller.state.first { !it.busy && !it.jobActive } }
            assertEquals(0, fake.session.runCount)
            assertNull(controller.state.value.result)
        } finally {
            release.countDown()
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun missingEngineCanRetryWithoutReplacingAnOpenSession() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val calls = java.util.concurrent.atomic.AtomicInteger()
        val controller = WorkspaceController(false, dispatcher) { if (calls.incrementAndGet() == 1) null else fake }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Missing && !it.busy } }
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.start() }
            assertEquals(2, calls.get())
            assertFalse(fake.session.closed)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun failedEngineInitializationCanRecover() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val calls = java.util.concurrent.atomic.AtomicInteger()
        val controller = WorkspaceController(false, dispatcher) {
            if (calls.incrementAndGet() == 1) error("initialization failed") else fake
        }
        try {
            withContext(dispatcher) { controller.start() }
            val failed = withTimeout(5000) { controller.state.first { it.connection == Connection.Failed && !it.busy } }
            assertNotNull(failed.error)
            withContext(dispatcher) { controller.start() }
            val recovered = withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            assertNull(recovered.error)
            assertEquals(2, calls.get())
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun staleOutputExportIsReportedAndDismissible() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val controller = WorkspaceController(false, dispatcher) { null }
        try {
            withContext(dispatcher) { controller.reportStaleOutputExport() }
            assertEquals("The result changed; start the export again.", controller.state.value.error)
            withContext(dispatcher) { controller.dismissError() }
            assertNull(controller.state.value.error)
        } finally {
            withContext(dispatcher) { controller.close() }
            dispatcher.close()
        }
    }

    @Test fun retryAfterRuntimeLinkageFailureClosesOldSessionAndInvalidatesDataset() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val first = FakeEngineGateway()
        val second = FakeEngineGateway()
        val failingSession = object : EngineSession by first.session {
            override fun datasetColumnProfile(datasetId: String, col: Int): String = throw LinkageError("broken native")
        }
        val failingGateway = object : EngineGateway by first {
            override fun newSession() = failingSession
        }
        val calls = java.util.concurrent.atomic.AtomicInteger()
        val controller = WorkspaceController(false, dispatcher) { if (calls.incrementAndGet() == 1) failingGateway else second }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.inspectColumn(0) }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Failed && !it.busy } }
            withContext(dispatcher) { controller.start() }
            val recovered = withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            assertTrue(first.session.closed)
            assertFalse(second.session.closed)
            assertNull(recovered.dataset)
            assertNull(recovered.rows)
            assertNull(recovered.result)
            assertEquals(Workspace.Data, recovered.workspace)
        } finally {
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { while (!second.session.closed) delay(10) }
            dispatcher.close()
        }
    }

    @Test fun closeStillReleasesSessionWhenNativeCancelHasLinkageError() = runBlocking {
        val dispatcher = Executors.newSingleThreadExecutor().asCoroutineDispatcher()
        val fake = FakeEngineGateway()
        val polling = CompletableDeferred<Unit>()
        val allowFinish = java.util.concurrent.atomic.AtomicBoolean(false)
        val cancelAttempted = CompletableDeferred<Unit>()
        val session = object : EngineSession by fake.session {
            override fun runMethod(requestJson: String): EngineJob = object : EngineJob {
                override fun poll(): String {
                    polling.complete(Unit)
                    return if (allowFinish.get()) """{"state":"cancelled","progress":0,"stage":"done"}"""
                    else """{"state":"running","progress":10,"stage":"running"}"""
                }
                override fun cancel() { cancelAttempted.complete(Unit); throw LinkageError("unavailable") }
                override fun close() = Unit
            }
        }
        val gateway = object : EngineGateway by fake { override fun newSession() = session }
        val controller = WorkspaceController(false, dispatcher) { gateway }
        try {
            withContext(dispatcher) { controller.start() }
            withTimeout(5000) { controller.state.first { it.connection == Connection.Ready && !it.busy } }
            withContext(dispatcher) { controller.loadSample("sample.test") }
            val ready = withTimeout(5000) { controller.state.first { it.dataset != null && !it.busy } }
            withContext(dispatcher) { controller.chooseMethod(ready.methods.single()); controller.toggleColumn("variables", "score") }
            withTimeout(5000) { controller.state.first { it.validation?.ok == true && !it.validating } }
            withContext(dispatcher) { controller.run() }
            withTimeout(5000) { polling.await() }
            withContext(dispatcher) { controller.close() }
            withTimeout(5000) { cancelAttempted.await() }
            allowFinish.set(true)
            withTimeout(5000) { while (!fake.session.closed) delay(10) }
            assertTrue(fake.session.closed)
        } finally {
            allowFinish.set(true)
            withContext(dispatcher) { controller.close() }
            dispatcher.close()
        }
    }

}
