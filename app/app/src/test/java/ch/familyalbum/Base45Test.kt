package ch.familyalbum

import org.junit.Assert.assertEquals
import org.junit.Test

class Base45Test {
    @Test fun `examples of RFC 9285`() {
        assertEquals("BB8", base45("AB".toByteArray()))
        assertEquals("%69 VD92EX0", base45("Hello!!".toByteArray()))
        assertEquals("UJCLQE7W581", base45("base-45".toByteArray()))
    }
}
