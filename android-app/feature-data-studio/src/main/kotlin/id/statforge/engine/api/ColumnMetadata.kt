package id.statforge.engine.api

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive

/** Complex missing definitions are not interpreted as codes or ranges without a contract. */
fun missingDefinitionText(value: JsonElement): String? =
    (value as? JsonPrimitive)?.takeUnless { it is JsonNull }?.let { if (it.isString) it.toString() else it.content }
