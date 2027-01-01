package ch.familyalbum

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.InputChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SuggestionChip
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberTopAppBarState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import java.text.Normalizer
import java.time.format.DateTimeFormatter
import java.util.Locale

/** The key of lists that are neither the timeline nor an album: results and new pictures. */
const val LIST = -2L

private val marks = Regex("\\p{M}+")

private fun plain(text: String) = Normalizer.normalize(text.lowercase(), Normalizer.Form.NFD).replace(marks, "")

/** Every word has to match the album, the person, the month, the year or a text of the day. */
fun find(photos: List<Photo>, albums: List<Album>, query: String, locale: Locale): List<Photo> {
    val words = plain(query).split(' ').filter(String::isNotBlank)
    if (words.isEmpty()) return photos
    val albumOf = albums.filter { it.year == null }.flatMap { a -> a.photos.map { it.id to a } }.toMap()
    val month = DateTimeFormatter.ofPattern("LLLL y", locale)
    val described = HashMap<Triple<Long?, java.time.LocalDate, String>, String>()
    return photos.filter { photo ->
        val album = albumOf[photo.id]
        val about = described.getOrPut(Triple(album?.id, photo.day, photo.by)) {
            plain(listOfNotNull(album?.title, album?.text?.text, album?.days?.get(photo.day)?.text, photo.by, month.format(photo.day)).joinToString(" "))
        }
        words.all { it in about }
    }
}

@Composable
fun Search(photos: List<Photo>, albums: List<Album>, family: Family, previews: Previews, seen: Long?, onAlbum: (Long) -> Unit, onPhoto: (Photo, List<Photo>) -> Unit, back: () -> Unit) = BoxWithConstraints(Modifier.statusBarsPadding()) {
    var query by rememberSaveable { mutableStateOf("") }
    var person by rememberSaveable { mutableStateOf<String?>(null) }
    var year by rememberSaveable { mutableStateOf<Int?>(null) }
    var videos by rememberSaveable { mutableStateOf(false) }
    val nothing = query.isBlank() && person == null && year == null && !videos
    val locale = LocalConfiguration.current.locales[0]
    val narrowed = remember(photos, person, year, videos) {
        photos.filter { (person == null || it.by == person) && (year == null || it.day.year == year) && (!videos || it.videoSeconds != null) }
    }
    val found = remember(narrowed, albums, query, nothing) { if (nothing) emptyList() else find(narrowed, albums, query, locale) }
    val matching = remember(albums, query) { if (query.isBlank()) emptyList() else albums.shown().filter { it.away == null && plain(query.trim()) in plain(it.title) } }
    val columns = columns(3, maxWidth)
    val list = rememberLazyListState()
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { if (nothing && seen == null) focus.requestFocus() }

    Column(Modifier.fillMaxSize()) {
        TextField(
            query, { query = it }, Modifier.fillMaxWidth().padding(16.dp, 8.dp).focusRequester(focus), placeholder = { Text(stringResource(R.string.search_hint)) }, singleLine = true,
            leadingIcon = { IconButton(back, IconButtonDefaults.shapes()) { Icon(Icons.back, stringResource(R.string.back)) } }, shape = RoundedCornerShape(32.dp),
            colors = TextFieldDefaults.colors(focusedIndicatorColor = Color.Transparent, unfocusedIndicatorColor = Color.Transparent),
        )
        FlowRow(Modifier.padding(horizontal = 16.dp), Arrangement.spacedBy(8.dp)) {
            @Composable
            fun chip(text: String, clear: () -> Unit) = InputChip(true, clear, { Text(text) }, trailingIcon = { Icon(Icons.close, stringResource(R.string.remove_filter)) })
            person?.let { chip(it) { person = null } }
            year?.let { chip(it.toString()) { year = null } }
            if (videos) chip(stringResource(R.string.videos)) { videos = false }
        }
        LazyColumn(Modifier.fillMaxSize().navigationBarsPadding(), list, PaddingValues(16.dp, 8.dp, 16.dp, 24.dp)) {
            if (nothing) {
                item { Chips(stringResource(R.string.people), family.members.map { it.name }.distinct()) { person = it } }
                item { Chips(stringResource(R.string.years), photos.map { it.day.year }.distinct().sortedDescending().map(Int::toString)) { year = it.toInt() } }
                if (photos.any { it.videoSeconds != null }) item { Chips(stringResource(R.string.kind), listOf(stringResource(R.string.videos))) { videos = true } }
                return@LazyColumn
            }
            items(matching, { "a${it.id}" }) { album ->
                Choice(album.title, listOfNotNull(album.last?.let { date(it, "MMMM y") }, pluralStringResource(R.plurals.pictures, album.count, album.count)).joinToString(" · "), RoundedCornerShape(28.dp), Modifier.padding(bottom = 4.dp), { AlbumFace(album, previews) }) { onAlbum(album.id) }
            }
            item { Text(if (found.isEmpty()) stringResource(R.string.nothing_found) else pluralStringResource(R.plurals.pictures, found.size, found.size), Modifier.padding(4.dp, 14.dp, 4.dp, 10.dp).semantics { heading() }, style = MaterialTheme.typography.titleLargeEmphasized) }
            items(found.chunked(columns), { "p${it.first().id}" }) { PhotoRow(it, columns, LIST, previews, null, { photo -> onPhoto(photo, found) }, Modifier) }
        }
    }
}

@Composable
private fun Chips(title: String, names: List<String>, onClick: (String) -> Unit) = Column(Modifier.padding(4.dp, 12.dp)) {
    Text(title, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLargeEmphasized)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        names.forEach { name -> SuggestionChip({ onClick(name) }, { Text(name, Modifier.padding(4.dp, 10.dp), style = MaterialTheme.typography.labelLargeEmphasized) }, shape = RoundedCornerShape(16.dp)) }
    }
}

/** What the others put in since the last look, by person and album. */
@Composable
fun NewPictures(photos: List<Photo>, albums: List<Album>, previews: Previews, onPhoto: (Photo, List<Photo>) -> Unit, back: () -> Unit) = BoxWithConstraints {
    val bar = TopAppBarDefaults.exitUntilCollapsedScrollBehavior(rememberTopAppBarState())
    val columns = columns(3, maxWidth)
    val groups = remember(photos, albums) {
        val titles = albums.filter { it.year == null }.flatMap { a -> a.photos.map { it.id to a.title } }.toMap()
        photos.groupBy { it.by to titles[it.id] }.toList()
    }
    val all = remember(groups) { groups.flatMap { it.second } }
    Column(Modifier.fillMaxSize().nestedScroll(bar.nestedScrollConnection), horizontalAlignment = Alignment.Start) {
        Title(stringResource(R.string.new_pictures), bar, back)
        LazyColumn(contentPadding = PaddingValues(16.dp, 0.dp, 16.dp, 40.dp)) {
            groups.forEach { (who, ofGroup) ->
                item("g$who") { Text(listOfNotNull(who.first, who.second).joinToString(" · "), Modifier.padding(4.dp, 18.dp, 4.dp, 10.dp).semantics { heading() }, style = MaterialTheme.typography.titleLargeEmphasized) }
                items(ofGroup.chunked(columns), { it.first().id }) { PhotoRow(it, columns, LIST, previews, null, { photo -> onPhoto(photo, all) }, Modifier) }
            }
        }
    }
}
