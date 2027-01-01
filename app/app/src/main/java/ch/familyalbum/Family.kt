package ch.familyalbum

import java.time.Instant

enum class Role { Founder, Admin, Member }

data class Person(
    val id: Long,
    val name: String,
    val invitedBy: String?,
    val role: Role = Role.Member,
    /** Pictures still on their way to this person. */
    val missing: Int = 0,
    val daysAway: Int = 0,
    /** In touch with this phone right now. */
    val online: Boolean = false,
    /** Pictures are flowing to or fro. */
    val busy: Boolean = false,
    val isNew: Boolean = false,
    /** Another number for every new picture of the person, null without one. */
    val face: Long? = null,
)

/**
 * Someone has scanned an invitation and sees nothing until an admin confirms. With [own] it is a further device of
 * this person, [name] is that of the device, and only this person is asked.
 */
data class Request(val id: Long, val name: String, val invitedBy: String, val own: Boolean = false)

/** One of the families or groups on this phone, whether it is the one being shown or not. */
data class Circle(
    val id: Long,
    val name: String,
    val people: Int,
    /** Not let in yet. */
    val waiting: Boolean = false,
    /** Somebody else came in with the same invitation. */
    val spent: Boolean = false,
    val removed: Boolean = false,
    /** On the way out: gone as soon as the others have everything. */
    val leaving: Boolean = false,
    /** Days until the head's decision takes it from everybody. */
    val ends: Int? = null,
    /** Pictures that nobody else there has yet. */
    val onlyHere: Int = 0,
    /** Tells it from the others on this phone by colour. */
    val shade: Int = 0,
    /** Let in, but not looked at since. */
    val fresh: Boolean = false,
    /** New pictures there. */
    val news: Boolean = false,
    /** Only if this person may let them in. */
    val requests: List<Request> = emptyList(),
    /** Who wants to take over from this person. */
    val takeover: String? = null,
    /** The latest comments the person has not seen. */
    val said: List<NewComment> = emptyList(),
)

/** [arrived] in microseconds since 1970. */
data class NewComment(val id: Long, val photo: Long, val by: String, val text: String, val arrived: Long)

data class Device(val id: Long, val isThis: Boolean, val since: Instant)

/** An admin takes the place of a founder who has been away for long. */
data class Takeover(val by: String, val daysLeft: Int)

/** The family as this phone sees it, with the rules of PLAN.md, section "Admins". The network checks them again. */
data class Family(
    val name: String, val me: Long, val members: List<Person>, val requests: List<Request> = emptyList(),
    val devices: List<Device> = emptyList(), val takeover: Takeover? = null, val mayTakeOver: Boolean = false, val id: Long = 0,
) {
    val self = members.firstOrNull { it.id == me } ?: Person(me, "", null)
    val canConfirm = self.role != Role.Member

    fun canRemove(person: Person) = person.id != me && person.role == Role.Member

    fun canSetAdmin(person: Person) = self.role == Role.Founder && person.id != me

    fun canAnswer(request: Request) = canConfirm || request.own

    fun confirm(request: Request) = if (!canConfirm || request !in requests) this else copy(
        members = members + Person(request.id, request.name, request.invitedBy, isNew = true), requests = requests - request,
    )

    fun decline(request: Request) = if (canConfirm) copy(requests = requests - request) else this

    fun remove(person: Person) = if (canRemove(person)) copy(members = members - person) else this

    fun setAdmin(person: Person, admin: Boolean) = if (!canSetAdmin(person)) this else copy(
        members = members.map { if (it.id == person.id) it.copy(role = if (admin) Role.Admin else Role.Member) else it },
    )
}
