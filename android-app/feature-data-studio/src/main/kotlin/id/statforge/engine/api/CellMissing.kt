package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull

/** Distinguish a system-null from a user-defined missing value without hiding its stored value. */
enum class CellMissing { NONE, SYSTEM, USER, SYSTEM_AND_USER }

fun cellMissing(value: JsonElement?, userMissing: Boolean): CellMissing {
    val systemMissing = value == null || value is JsonNull
    return when {
        systemMissing && userMissing -> CellMissing.SYSTEM_AND_USER
        systemMissing -> CellMissing.SYSTEM
        userMissing -> CellMissing.USER
        else -> CellMissing.NONE
    }
}
