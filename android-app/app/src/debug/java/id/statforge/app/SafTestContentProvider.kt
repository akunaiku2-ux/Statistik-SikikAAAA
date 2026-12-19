package id.statforge.app

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import java.io.File
import java.io.FileNotFoundException

/** Debug-build-only document provider for exercising the SAF import/export round trip. */
class SafTestContentProvider : ContentProvider() {
    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val requested = projection?.takeIf { OpenableColumns.DISPLAY_NAME in it }
            ?: arrayOf(OpenableColumns.DISPLAY_NAME)
        return MatrixCursor(requested).apply {
            addRow(requested.map { if (it == OpenableColumns.DISPLAY_NAME) uri.lastPathSegment.orEmpty() else null }.toTypedArray())
        }
    }

    override fun getType(uri: Uri): String = "text/csv"

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        val cacheRoot = requireNotNull(context).cacheDir.canonicalFile
        val cacheRootPrefix = cacheRoot.path + File.separator
        val relativePath = uri.pathSegments.joinToString(File.separator)
        val file = File(cacheRoot, relativePath).canonicalFile
        val opensForWrite = mode.contains('w')
        if (!file.path.startsWith(cacheRootPrefix) || (!file.isFile && !opensForWrite)) {
            throw FileNotFoundException(uri.toString())
        }
        return ParcelFileDescriptor.open(file, ParcelFileDescriptor.parseMode(mode))
    }

    override fun insert(uri: Uri, values: ContentValues?): Uri? = throw UnsupportedOperationException()
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = throw UnsupportedOperationException()
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = throw UnsupportedOperationException()
}
