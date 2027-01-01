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

@Composable
fun FamilyPage(family: Family, node: Node, onSettings: () -> Unit, onFamilies: () -> Unit, onInvite: () -> Unit) {
    val bar = TopAppBarDefaults.exitUntilCollapsedScrollBehavior(rememberTopAppBarState())
    var chosen by remember { mutableStateOf<Person?>(null) }
    var removing by remember { mutableStateOf<Person?>(null) }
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
                val title = stringResource(R.string.let_in, request.name)
                Asking(
                    request, family.canConfirm,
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
            item("invite") {
                val shape = RoundedCornerShape(32.dp)
                Button(
                    onInvite, Modifier.animateItem().padding(top = 16.dp).fillMaxWidth().height(64.dp).morphing("invite", shape), shape = shape,
                ) { Text(stringResource(R.string.invite), style = MaterialTheme.typography.titleMediumEmphasized) }
            }
            item("further") { BigButton(stringResource(R.string.further), Modifier.animateItem(), quiet = true, onClick = onFamilies) }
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
                    Choice(stringResource(if (already) R.string.no_admin else R.string.make_admin), stringResource(if (already) R.string.no_admin_what else R.string.make_admin_what), group(0, count), start = { Sign(Icons.star) }) { node.setAdmin(person, !already); chosen = null }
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
    removing?.let { person ->
        Ask(stringResource(R.string.remove_ask, person.name), stringResource(R.string.remove_why, person.name), stringResource(R.string.remove_yes), onNo = { removing = null }) {
            node.remove(person)
            removing = null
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
        no = stringResource(R.string.let_take_over, takeover.by), onNo = { decided = true; by?.let { unlock(takeover.by) { node.handOver(it) } } },
    ) { unlock(stay) { node.stopTakeover(); decided = true } }
}

@Composable
private fun Asking(request: Request, canConfirm: Boolean, modifier: Modifier, confirm: () -> Unit, decline: () -> Unit) {
    val colours = MaterialTheme.colorScheme
    Column(
        modifier.fillMaxWidth().clip(RoundedCornerShape(36.dp)).background(colours.primaryContainer).padding(20.dp, 24.dp, 20.dp, 20.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Face(request.id, request.name, 76.dp)
        Text(stringResource(R.string.wants_in, request.name), Modifier.padding(top = 14.dp), colours.onPrimaryContainer, style = MaterialTheme.typography.headlineMediumEmphasized)
        Text(
            stringResource(R.string.invited_by, request.invitedBy) + "\n" + stringResource(if (canConfirm) R.string.sees_all else R.string.admin_decides, request.name),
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
