package ch.familyalbum

import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.heading
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.BasicAlertDialog
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleStartEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle

/** Sits above the title of the main pages. */
val LocalSwitcher = compositionLocalOf<@Composable () -> Unit> { {} }

/** Says which family one is in and leads to the others. With only one there is nothing to say. */
@Composable
fun Switcher(id: Long, node: Node, onClick: () -> Unit) {
    val families by node.families.collectAsStateWithLifecycle()
    val here = families.find { it.id == id }
    if (families.size < 2 || here == null) return
    MaterialTheme(shade(here.shade)) { BadgedBox({ if (families.any { it != here && (it.fresh || it.news || it.requests.isNotEmpty()) }) Badge() }, Modifier.padding(start = 12.dp, end = 10.dp)) {
        FilledTonalButton(onClick, ButtonDefaults.shapes(), contentPadding = ButtonDefaults.SmallContentPadding) {
            Text(here.name, Modifier.widthIn(max = 120.dp), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleSmallEmphasized)
            Icon(Icons.down, stringResource(R.string.families), Modifier.padding(start = 6.dp).size(18.dp))
        }
    } }
}

@Composable
fun Families(id: Long, node: Node, close: () -> Unit, open: (Screen) -> Unit) {
    val families by node.families.collectAsStateWithLifecycle()
    var returning by remember { mutableStateOf<Circle?>(null) }
    var withdrawing by remember { mutableStateOf<Circle?>(null) }
    Sheet(stringResource(if (families.size > 1) R.string.families else R.string.further), close) {
        if (families.size > 1) families.forEachIndexed { i, family ->
            val what = when {
                family.spent -> stringResource(R.string.spent)
                family.waiting -> stringResource(R.string.waits)
                family.leaving -> stringResource(if (family.ends != null) R.string.ending else R.string.leaving)
                family.removed -> stringResource(R.string.not_in)
                else -> pluralStringResource(R.plurals.people, family.people, family.people)
            }
            Choice(
                family.name, what, group(i, families.size), if (i == families.lastIndex) Modifier.padding(bottom = 13.dp) else Modifier,
                start = { Face(family.id, family.name, 48.dp, colours = shade(family.shade).let { it.primary to it.onPrimary }) },
                end = {
                    if (family.id == id) Icon(Icons.check, stringResource(R.string.shown_now), tint = MaterialTheme.colorScheme.primary)
                    else if (family.fresh || family.news || family.requests.isNotEmpty()) Badge()
                },
            ) {
                if (family.leaving) returning = family else if (family.waiting) withdrawing = family else {
                    if (family.id != id) node.switchTo(family.id)
                    close()
                }
            }
        }
        MaterialTheme(LocalPhone.current) {
            Choice(stringResource(R.string.found_new), stringResource(R.string.found_new_what), group(0, 2), start = { Sign(Icons.plus) }) { close(); open(Screen.Found) }
            Choice(stringResource(R.string.join), stringResource(R.string.join_what), group(1, 2), start = { Sign(Icons.family) }) { close(); open(Screen.Join) }
        }
    }
    val unlock = rememberUnlock()
    returning?.let { family ->
        val why = family.ends?.let { pluralStringResource(R.plurals.ends_in, it, it) } ?: (stringResource(R.string.leaving_why) + if (family.onlyHere > 0) " " + pluralStringResource(R.plurals.now_loses, family.onlyHere, family.onlyHere) else "")
        Ask(family.name, why, stringResource(R.string.delete_now), no = stringResource(R.string.stay), onNo = { node.stay(family.id); returning = null; close() }, away = { returning = null }) {
            unlock(family.name, false) {
                node.forget(family.id)
                returning = null
            }
        }
    }
    withdrawing?.let { family ->
        Ask(stringResource(R.string.withdraw_ask), stringResource(R.string.withdraw_why, family.name), stringResource(R.string.withdraw), onNo = { withdrawing = null }) {
            node.forget(family.id)
            withdrawing = null
        }
    }
}

/**
 * Somebody stands at the door of one of the families. Comes over whatever page is open, because the other person is waiting.
 * Put away it returns with the next look at the app.
 */
@Composable
fun RequestQuestion(node: Node) {
    val families by node.families.collectAsStateWithLifecycle()
    var later by remember { mutableStateOf(emptySet<Long>()) }
    LifecycleStartEffect(Unit) {
        later = emptySet()
        onStopOrDispose {}
    }
    val (family, request) = families.firstNotNullOfOrNull { f -> f.requests.find { it.id !in later }?.let { f to it } } ?: return
    val unlock = rememberUnlock()
    val haptic = LocalHapticFeedback.current
    val title = stringResource(if (request.own) R.string.own_in else R.string.let_in, request.name)
    fun answered() { later = later + request.id }
    BasicAlertDialog(::answered) {
        val colours = MaterialTheme.colorScheme
        // On a phone lying on its side both answers have to be in sight as well.
        val low = LocalConfiguration.current.screenHeightDp < 480
        Column(
            Modifier.leaving(::answered).clip(RoundedCornerShape(36.dp)).background(colours.primaryContainer).verticalScroll(rememberScrollState()).padding(24.dp, if (low) 16.dp else 28.dp, 24.dp, if (low) 12.dp else 20.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            if (request.own) Icon(Icons.phone, null, Modifier.size(if (low) 48.dp else 72.dp), colours.onPrimaryContainer)
            else Face(request.id, request.name, if (low) 64.dp else 104.dp)
            Text(if (request.own) title else stringResource(R.string.wants_in, request.name), Modifier.padding(top = 16.dp).semantics { heading() }, colours.onPrimaryContainer, textAlign = TextAlign.Center, style = MaterialTheme.typography.headlineLargeEmphasized)
            if (families.size > 1) Row(Modifier.padding(top = 8.dp), Arrangement.Center) { Text(family.name, color = colours.onPrimaryContainer, style = MaterialTheme.typography.titleLargeEmphasized) }
            Text(
                if (request.own) stringResource(R.string.own_in_why) else stringResource(R.string.invited_by, request.invitedBy) + "\n" + stringResource(R.string.sees_all, request.name),
                Modifier.padding(top = 8.dp, bottom = 20.dp), colours.onPrimaryContainer, textAlign = TextAlign.Center,
            )
            val yes: @Composable () -> Unit = {
                BigButton(stringResource(R.string.confirm)) {
                    unlock(title) {
                        node.confirm(request)
                        answered()
                        haptic.performHapticFeedback(HapticFeedbackType.Confirm)
                    }
                }
            }
            val no: @Composable () -> Unit = { BigButton(stringResource(R.string.decline), quiet = true) { node.decline(request); answered() } }
            if (low) Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.weight(1f)) { no() }
                Box(Modifier.weight(1f)) { yes() }
            } else {
                yes()
                no()
            }
        }
    }
}
