package ch.familyalbum

private const val SIGNS = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:"

/** RFC 9285. QR codes store these signs a quarter tighter than Base64, so the dots stay larger. */
fun base45(bytes: ByteArray) = buildString {
    for (pair in bytes.asIterable().chunked(2)) {
        var rest = pair.fold(0) { sum, byte -> sum * 256 + (byte.toInt() and 0xff) }
        repeat(pair.size + 1) {
            append(SIGNS[rest % 45])
            rest /= 45
        }
    }
}
