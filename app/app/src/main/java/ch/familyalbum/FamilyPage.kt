package ch.familyalbum

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberTopAppBarState
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle

@Composable
fun FamilyPage(family: Family, node: Node, onSettings: () -> Unit, onFamilies: () -> Unit, onInvite: () -> Unit) {
    val bar = TopAppBarDefaults.exitUntilCollapsedScrollBehavior(rememberTopAppBarState())
    var chosen by remember { mutableStateOf<Person?>(null) }
    var removing by remember { mutableStateOf<Person?>(null) }
    var renaming by rememberSaveable { mutableStateOf(false) }
    var going by rememberSaveable { mutableStateOf(false) }
    var dissolving by rememberSaveable { mutableStateOf(false) }
    val here = node.families.collectAsStateWithLifecycle().value.find { it.id == family.id }
    val out = here?.removed == true
    val unlock = rememberUnlock()
    val haptic = LocalHapticFeedback.current
    val motion = MaterialTheme.motionScheme

    Column(Modifier.fillMaxSize().nestedScroll(bar.nestedScrollConnection), horizontalAlignment = Alignment.CenterHorizontally) {
        Title(stringResource(R.string.family), bar) { IconButton(onSettings, IconButtonDefaults.shapes()) { Icon(Icons.settings, stringResource(R.string.settings)) } }
        LazyColumn(Modifier.widthIn(max = 640.dp), contentPadding = PaddingValues(16.dp, 4.dp, 16.dp, 24.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            val head = family.members.find { it.role == Role.Founder }
            val takeover = family.takeover
            if (head != null && (takeover != null || family.mayTakeOver)) item("takeover") {
                val title = stringResource(R.string.take_over)
                Notice(
                    if (takeover != null) stringResource(R.string.takeover) else stringResource(R.string.head_away, head.name, head.daysAway),
                    if (takeover != null) pluralStringResource(R.plurals.takeover_why, takeover.daysLeft, takeover.by, takeover.daysLeft, head.name) else stringResource(R.string.may_take_over),
                    if (takeover == null) title else if (takeover.by == family.self.name) stringResource(R.string.take_back) else null,
                ) { if (takeover == null) unlock(title, node::takeOver) else node.stopTakeover() }
            }
            items(family.requests, { "r${it.id}" }) { request ->
                val title = stringResource(if (request.own) R.string.own_in else R.string.let_in, request.name)
                Asking(
                    request, family.canAnswer(request),
                    Modifier.animateItem(motion.defaultEffectsSpec(), motion.defaultSpatialSpec(), motion.fastEffectsSpec()).padding(bottom = 13.dp),
                    confirm = {
                        unlock(title) {
                            node.confirm(request)
                            haptic.performHapticFeedback(HapticFeedbackType.Confirm)
                        }
                    },
                    decline = { node.decline(request) },
                )
            }
            itemsIndexed(family.members, { _, it -> it.id }) { i, person ->
                Member(
                    person, person.id == family.me, group(i, family.members.size),
                    Modifier.animateItem(motion.defaultEffectsSpec(), motion.defaultSpatialSpec(), motion.fastEffectsSpec()),
                    if (family.canRemove(person) || family.canSetAdmin(person)) ({ chosen = person }) else null,
                )
            }
            if (!out) item("invite") {
                val shape = RoundedCornerShape(32.dp)
                Button(
                    onInvite, Modifier.animateItem().padding(top = 16.dp).fillMaxWidth().height(64.dp).morphing("invite", shape), shape = shape,
                ) { Text(stringResource(R.string.invite), style = MaterialTheme.typography.titleMediumEmphasized) }
            }
            item("further") {
                Column(Modifier.animateItem().padding(top = 13.dp), Arrangement.spacedBy(3.dp)) {
                    val alone = family.members.size < 2
                    val ending = family.self.role == Role.Founder && !alone && !out
                    val naming = family.canConfirm && !out
                    val count = 2 + listOf(ending, naming).count { it }
                    var i = 0
                    Choice(stringResource(R.string.further), stringResource(R.string.found_new_what), group(i++, count), start = { Sign(Icons.plus) }, onClick = onFamilies)
                    if (naming) Choice(stringResource(R.string.rename_family), family.name, group(i++, count), start = { Sign(Icons.edit) }) { renaming = true }
                    Choice(
                        if (out) stringResource(R.string.delete_here) else stringResource(if (alone) R.string.delete_only else R.string.leave, family.name), null, group(i++, count), start = { Sign(Icons.close) },
                    ) { going = true }
                    if (ending) Choice(stringResource(R.string.delete_all), stringResource(R.string.delete_all_what), group(i, count), start = { Sign(Icons.delete) }) { dissolving = true }
                }
            }
        }
    }

    chosen?.let { person ->
        ModalBottomSheet({ chosen = null }) {
            Column(Modifier.padding(16.dp, 0.dp, 16.dp, 24.dp), Arrangement.spacedBy(3.dp)) {
                Text(person.name, Modifier.padding(8.dp, 0.dp, 8.dp, 12.dp), style = MaterialTheme.typography.headlineMediumEmphasized)
                val admin = family.canSetAdmin(person)
                val remove = family.canRemove(person)
                val handOver = admin && person.role == Role.Admin
                val count = listOf(admin, handOver, remove).count { it }
                if (admin) {
                    val already = person.role == Role.Admin
                    val title = stringResource(if (already) R.string.no_admin else R.string.make_admin)
                    Choice(title, stringResource(if (already) R.string.no_admin_what else R.string.make_admin_what), group(0, count), start = { Sign(Icons.star) }) { unlock(title) { node.setAdmin(person, !already) }; chosen = null }
                }
                val sure = stringResource(R.string.hand_over)
                if (handOver) Choice(sure, stringResource(R.string.hand_over_what), group(1, count), start = { Sign(Icons.family) }) {
                    unlock(sure) { node.handOver(person) }
                    chosen = null
                }
                if (remove) Choice(stringResource(R.string.remove), stringResource(R.string.remove_what), group(count - 1, count), start = { Sign(Icons.close) }) {
                    removing = person
                    chosen = null
                }
            }
        }
    }
    if (renaming) {
        var name by rememberSaveable { mutableStateOf(family.name) }
        val done = {
            if (name.isNotBlank()) {
                node.renameFamily(name.trim())
                renaming = false
            }
        }
        Sheet(stringResource(R.string.rename_family), { renaming = false }) {
            NameField(name, stringResource(R.string.rename_family), focused = true, onDone = done) { name = it }
            BigButton(stringResource(R.string.done), Modifier.padding(top = 12.dp), enabled = name.isNotBlank(), onClick = done)
        }
    }
    if (going) Leave(family, here, node) { going = false }
    if (dissolving) {
        val sure = stringResource(R.string.delete_all_ask, family.name)
        Ask(sure, stringResource(R.string.delete_all_why), stringResource(R.string.delete_all), onNo = { dissolving = false }) {
            dissolving = false
            unlock(sure) { node.dissolve(family.id) }
        }
    }
    removing?.let { person ->
        val sure = stringResource(R.string.remove_ask, person.name)
        Ask(sure, stringResource(R.string.remove_why, person.name), stringResource(R.string.remove_yes), onNo = { removing = null }) {
            unlock(sure) { node.remove(person) }
            removing = null
        }
    }
}

/** Asks what leaving means for this person: they may be alone, the head, or out already. */
@Composable
fun Leave(family: Family, here: Circle?, node: Node, close: () -> Unit) {
    val others = family.members.filter { it.id != family.me }
    val unlock = rememberUnlock()
    var heir by remember { mutableStateOf<Person?>(null) }
    val next = heir
    val title = stringResource(R.string.leave_ask, family.name)
    when {
        here?.removed == true -> Ask(stringResource(R.string.delete_here_ask, family.name), stringResource(R.string.delete_here_why), stringResource(R.string.delete_yes), onNo = close) { close(); node.forget(family.id) }
        others.isEmpty() -> {
            val sure = stringResource(R.string.delete_only_ask, family.name)
            Ask(sure, stringResource(R.string.leave_alone), stringResource(R.string.delete_yes), onNo = close) { close(); unlock(sure) { node.leave(family.id) } }
        }
        family.self.role == Role.Founder && next == null -> Sheet(stringResource(R.string.heir), close) {
            Text(stringResource(R.string.heir_why, family.name), Modifier.padding(8.dp, 0.dp, 8.dp, 14.dp), MaterialTheme.colorScheme.onSurfaceVariant)
            val order = others.sortedBy { it.role != Role.Admin }
            order.forEachIndexed { i, person ->
                Choice(person.name, if (person.role == Role.Admin) stringResource(R.string.admin) else null, group(i, order.size), start = { Face(person.id, person.name, 48.dp) }) { heir = person }
            }
        }
        else -> {
            val lines = listOfNotNull(next?.let { stringResource(R.string.leave_heir, it.name) }, stringResource(R.string.leave_why), here?.onlyHere?.takeIf { it > 0 }?.let { pluralStringResource(R.plurals.leave_only, it, it) })
            Ask(title, lines.joinToString(" "), stringResource(R.string.leave_yes), onNo = close) {
                close()
                if (next == null) node.leave(family.id) else unlock(title) { node.leave(family.id, next.id) }
            }
        }
    }
}

@Composable
private fun Notice(title: String, text: String, action: String?, onClick: () -> Unit) = Column(
    Modifier.padding(bottom = 13.dp).fillMaxWidth().clip(RoundedCornerShape(36.dp)).background(MaterialTheme.colorScheme.tertiaryContainer).padding(24.dp),
) {
    Text(title, color = MaterialTheme.colorScheme.onTertiaryContainer, style = MaterialTheme.typography.titleLargeEmphasized)
    Text(text, Modifier.padding(top = 4.dp), MaterialTheme.colorScheme.onTertiaryContainer)
    action?.let { BigButton(it, Modifier.padding(top = 12.dp), onClick = onClick) }
}

/** Shown to the head as long as somebody else is about to take the place. */
@Composable
fun TakeoverQuestion(family: Family, node: Node) {
    val takeover = family.takeover?.takeIf { family.self.role == Role.Founder } ?: return
    var decided by rememberSaveable { mutableStateOf(false) }
    val unlock = rememberUnlock()
    val stay = stringResource(R.string.stay_head)
    val by = family.members.find { it.name == takeover.by }
    if (!decided) Ask(
        stringResource(R.string.back_again), pluralStringResource(R.plurals.back_again_why, takeover.daysLeft, takeover.by, takeover.daysLeft), stay, danger = false,
        away = { decided = true }, no = stringResource(R.string.let_take_over, takeover.by), onNo = { decided = true; by?.let { unlock(takeover.by) { node.handOver(it) } } },
    ) { unlock(stay) { node.stopTakeover(); decided = true } }
}

@Composable
private fun Asking(request: Request, canConfirm: Boolean, modifier: Modifier, confirm: () -> Unit, decline: () -> Unit) {
    val colours = MaterialTheme.colorScheme
    Column(
        modifier.fillMaxWidth().clip(RoundedCornerShape(36.dp)).background(colours.primaryContainer).padding(20.dp, 24.dp, 20.dp, 20.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (request.own) Icon(Icons.phone, null, Modifier.size(56.dp), colours.onPrimaryContainer) else Face(request.id, request.name, 76.dp)
        Text(stringResource(if (request.own) R.string.own_in else R.string.wants_in, request.name), Modifier.padding(top = 14.dp), colours.onPrimaryContainer, style = MaterialTheme.typography.headlineMediumEmphasized)
        Text(
            if (request.own) stringResource(R.string.own_in_why) else stringResource(R.string.invited_by, request.invitedBy) + "\n" + stringResource(if (canConfirm) R.string.sees_all else R.string.admin_decides, request.name),
            Modifier.padding(top = 4.dp), colours.onPrimaryContainer, textAlign = TextAlign.Center,
        )
        if (canConfirm) Row(Modifier.padding(top = 20.dp), Arrangement.spacedBy(8.dp)) {
            FilledTonalButton(decline, ButtonDefaults.shapes(), Modifier.weight(1f).height(56.dp)) { Text(stringResource(R.string.decline), style = MaterialTheme.typography.titleMediumEmphasized) }
            Button(confirm, ButtonDefaults.shapes(), Modifier.weight(1f).height(56.dp)) { Text(stringResource(R.string.confirm), style = MaterialTheme.typography.titleMediumEmphasized) }
        }
    }
}

@Composable
private fun Member(person: Person, me: Boolean, shape: RoundedCornerShape, modifier: Modifier, onClick: (() -> Unit)?) = Row(
    modifier.fillMaxWidth().clip(shape).background(MaterialTheme.colorScheme.surfaceContainerHigh)
        .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier).padding(16.dp, 14.dp),
    Arrangement.spacedBy(16.dp), Alignment.CenterVertically,
) {
    Face(person.id, person.name, 52.dp)
    Column {
        Text(if (me) stringResource(R.string.you, person.name) else person.name, style = MaterialTheme.typography.titleLargeEmphasized)
        val state = when {
            person.isNew -> stringResource(R.string.just_joined)
            person.daysAway > 0 -> pluralStringResource(R.plurals.away, person.daysAway, person.daysAway)
            person.missing > 0 -> pluralStringResource(R.plurals.on_the_way, person.missing, person.missing)
            else -> stringResource(R.string.complete)
        }
        val quiet = MaterialTheme.colorScheme.onSurfaceVariant
        Text(if (person.role == Role.Member) state else "${stringResource(if (person.role == Role.Founder) R.string.head else R.string.admin)} · $state", color = quiet, style = MaterialTheme.typography.bodyMedium)
        Text(person.invitedBy?.let { stringResource(R.string.invited_by, it) } ?: stringResource(R.string.founded), color = quiet, style = MaterialTheme.typography.bodyMedium)
    }
}

/** Every person has a shape and colour of their own, always the same ones. */
@Composable
fun Face(id: Long, name: String, size: Dp, modifier: Modifier = Modifier, colours: Pair<Color, Color>? = null, turn: () -> Float = { 0f }) {
    val shapes = listOf(MaterialShapes.Cookie6Sided, MaterialShapes.Clover4Leaf, MaterialShapes.Sunny, MaterialShapes.Pentagon, MaterialShapes.Flower, MaterialShapes.Cookie12Sided, MaterialShapes.Gem)
    val scheme = MaterialTheme.colorScheme
    val (fill, on) = colours ?: listOf(scheme.secondary to scheme.onSecondary, scheme.primary to scheme.onPrimary, scheme.tertiary to scheme.onTertiary)[Math.floorMod(id, 3)]
    Box(modifier.size(size), Alignment.Center) {
        Box(Modifier.matchParentSize().graphicsLayer { rotationZ = turn() }.background(fill, shapes[Math.floorMod(id, shapes.size)].toShape()))
        Text(name.take(1), color = on, style = if (size > 120.dp) MaterialTheme.typography.displayMediumEmphasized else if (size > 60.dp) MaterialTheme.typography.headlineMediumEmphasized else MaterialTheme.typography.titleMediumEmphasized)
    }
}
