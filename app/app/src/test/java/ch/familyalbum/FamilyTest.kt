package ch.familyalbum

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class FamilyTest {
    private val mama = Person(1, "Mama", null, Role.Founder)
    private val papa = Person(2, "Papa", "Mama", Role.Admin)
    private val lina = Person(3, "Lina", "Mama")
    private val noah = Request(4, "Noah", "Lina")
    private fun seenBy(person: Person) = Family("Muster", person.id, listOf(mama, papa, lina), listOf(noah))

    @Test fun `every admin confirms, members do not`() {
        for (admin in listOf(mama, papa)) {
            val after = seenBy(admin).confirm(noah)
            assertEquals("Lina", after.members.last().invitedBy)
            assertEquals(Role.Member, after.members.last().role)
            assertTrue(after.requests.isEmpty())
        }
        assertEquals(seenBy(lina), seenBy(lina).confirm(noah))
        assertEquals(seenBy(lina), seenBy(lina).decline(noah))
    }

    @Test fun `a declined person is not let in afterwards`() {
        val declined = seenBy(mama).decline(noah)
        assertEquals(declined, declined.confirm(noah))
        assertEquals(3, declined.members.size)
    }

    @Test fun `everyone removes members, nobody removes admins or themselves`() {
        assertEquals(listOf(mama, papa), seenBy(papa).remove(lina).members)
        assertFalse(seenBy(mama).canRemove(papa))
        assertFalse(seenBy(lina).canRemove(mama))
        assertFalse(seenBy(lina).canRemove(lina))
    }

    @Test fun `only the founder appoints admins`() {
        assertEquals(Role.Admin, seenBy(mama).setAdmin(lina, true).members[2].role)
        assertEquals(Role.Member, seenBy(mama).setAdmin(papa, false).members[1].role)
        assertEquals(seenBy(papa), seenBy(papa).setAdmin(lina, true))
        assertFalse(seenBy(mama).canSetAdmin(mama))
    }
}
