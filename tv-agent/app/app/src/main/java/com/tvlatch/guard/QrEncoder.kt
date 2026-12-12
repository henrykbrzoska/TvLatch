package com.tvlatch.guard

import android.graphics.Bitmap
import kotlin.math.abs

/**
 * Minimal QR encoder with no external dependencies.
 * Fixed parameters: version 4 (33x33 modules), error correction M, byte mode (UTF-8).
 * Capacity: up to 62 data bytes.
 */
object QrEncoder {
    private const val SIZE = 33 // version 4: 17 + 4 * 4
    private const val BLOCKS = 2
    private const val DATA_PER_BLOCK = 32
    private const val EC_PER_BLOCK = 18
    const val MAX_BYTES = 62
    private const val FORMAT_ECC_M = 0b00
    private const val QUIET_ZONE = 4
    private const val ALIGN_CENTER = 26 // the only alignment pattern in version 4
    private const val BLACK = -0x1000000 // 0xFF000000
    private const val WHITE = -0x1 // 0xFFFFFFFF

    private val PAT_A = booleanArrayOf(true, false, true, true, true, false, true, false, false, false, false)
    private val PAT_B = booleanArrayOf(false, false, false, false, true, false, true, true, true, false, true)

    private val EXP = IntArray(512)
    private val LOG = IntArray(256)

    init {
        var x = 1
        for (i in 0 until 255) {
            EXP[i] = x
            LOG[x] = i
            x = x shl 1
            if ((x and 0x100) != 0) x = x xor 0x11D
        }
        for (i in 255 until 512) EXP[i] = EXP[i - 255]
    }

    /** Returns the module matrix (true = dark), indexed [row][column]. */
    fun encode(text: String): Array<BooleanArray> {
        val bytes = text.toByteArray(Charsets.UTF_8)
        require(bytes.size <= MAX_BYTES) { "QR: payload is ${bytes.size} bytes (max $MAX_BYTES)" }

        val codewords = buildCodewords(makeDataCodewords(bytes))
        val bits = BooleanArray(codewords.size * 8)
        for (i in codewords.indices) {
            for (b in 0 until 8) bits[i * 8 + b] = ((codewords[i] ushr (7 - b)) and 1) == 1
        }

        val base = Array(SIZE) { BooleanArray(SIZE) }
        val fn = Array(SIZE) { BooleanArray(SIZE) } // true = function module (not masked)
        drawFunctionPatterns(base, fn)
        placeData(base, fn, bits)

        var best: Array<BooleanArray>? = null
        var bestPenalty = Int.MAX_VALUE
        for (mask in 0..7) {
            val m = Array(SIZE) { y -> base[y].copyOf() }
            for (y in 0 until SIZE) for (x in 0 until SIZE) {
                if (!fn[y][x] && maskBit(mask, x, y)) m[y][x] = !m[y][x]
            }
            drawFormat(m, fn, mask)
            val p = penalty(m)
            if (p < bestPenalty) {
                bestPenalty = p
                best = m
            }
        }
        return best!!
    }

    /** Draws the matrix onto a Bitmap (4-module quiet zone, integer scale). */
    fun toBitmap(modules: Array<BooleanArray>, sizePx: Int): Bitmap {
        val total = SIZE + QUIET_ZONE * 2
        val scale = maxOf(1, sizePx / total)
        val px = total * scale
        val pixels = IntArray(px * px) { WHITE }
        for (y in 0 until SIZE) for (x in 0 until SIZE) {
            if (!modules[y][x]) continue
            val x0 = (x + QUIET_ZONE) * scale
            val y0 = (y + QUIET_ZONE) * scale
            for (dy in 0 until scale) {
                val row = (y0 + dy) * px
                for (dx in 0 until scale) pixels[row + x0 + dx] = BLACK
            }
        }
        return Bitmap.createBitmap(pixels, px, px, Bitmap.Config.ARGB_8888)
    }

    // ---------- data and error correction ----------

    private fun makeDataCodewords(bytes: ByteArray): IntArray {
        val bits = ArrayList<Boolean>()
        fun put(v: Int, n: Int) {
            for (i in n - 1 downTo 0) bits.add(((v ushr i) and 1) == 1)
        }
        put(0b0100, 4) // byte mode
        put(bytes.size, 8) // character count (versions 1-9: 8 bits)
        for (b in bytes) put(b.toInt() and 0xFF, 8)
        put(0, minOf(4, DATA_PER_BLOCK * BLOCKS * 8 - bits.size)) // terminator
        while (bits.size % 8 != 0) bits.add(false)

        val out = IntArray(DATA_PER_BLOCK * BLOCKS)
        var k = 0
        for (i in bits.indices step 8) {
            var v = 0
            for (j in 0 until 8) v = (v shl 1) or (if (bits[i + j]) 1 else 0)
            out[k++] = v
        }
        var pad = 0xEC
        while (k < out.size) {
            out[k++] = pad
            pad = if (pad == 0xEC) 0x11 else 0xEC
        }
        return out
    }

    private fun buildCodewords(data: IntArray): IntArray {
        val blocks = Array(BLOCKS) { b -> data.copyOfRange(b * DATA_PER_BLOCK, (b + 1) * DATA_PER_BLOCK) }
        val ecs = Array(BLOCKS) { b -> rsRemainder(blocks[b], EC_PER_BLOCK) }
        val out = IntArray(BLOCKS * (DATA_PER_BLOCK + EC_PER_BLOCK))
        var k = 0
        for (i in 0 until DATA_PER_BLOCK) for (b in 0 until BLOCKS) out[k++] = blocks[b][i]
        for (i in 0 until EC_PER_BLOCK) for (b in 0 until BLOCKS) out[k++] = ecs[b][i]
        return out
    }

    private fun gfMul(a: Int, b: Int): Int = if (a == 0 || b == 0) 0 else EXP[LOG[a] + LOG[b]]

    private fun rsGenerator(degree: Int): IntArray {
        var g = intArrayOf(1)
        for (i in 0 until degree) {
            val next = IntArray(g.size + 1)
            for (j in g.indices) {
                next[j] = next[j] xor g[j]
                next[j + 1] = next[j + 1] xor gfMul(g[j], EXP[i])
            }
            g = next
        }
        return g
    }

    private fun rsRemainder(data: IntArray, degree: Int): IntArray {
        val gen = rsGenerator(degree)
        val rem = IntArray(degree)
        for (d in data) {
            val factor = d xor rem[0]
            System.arraycopy(rem, 1, rem, 0, degree - 1)
            rem[degree - 1] = 0
            for (i in 0 until degree) rem[i] = rem[i] xor gfMul(gen[i + 1], factor)
        }
        return rem
    }

    // ---------- function patterns ----------

    private fun set(m: Array<BooleanArray>, fn: Array<BooleanArray>, x: Int, y: Int, dark: Boolean) {
        m[y][x] = dark
        fn[y][x] = true
    }

    private fun drawFunctionPatterns(m: Array<BooleanArray>, fn: Array<BooleanArray>) {
        // Finder patterns (3 corners) with separators.
        for ((cx, cy) in listOf(3 to 3, SIZE - 4 to 3, 3 to SIZE - 4)) {
            for (dy in -4..4) for (dx in -4..4) {
                val x = cx + dx
                val y = cy + dy
                if (x !in 0 until SIZE || y !in 0 until SIZE) continue
                val dist = maxOf(abs(dx), abs(dy))
                set(m, fn, x, y, dist != 2 && dist != 4)
            }
        }
        // Timing patterns.
        for (i in 8 until SIZE - 8) {
            set(m, fn, i, 6, i % 2 == 0)
            set(m, fn, 6, i, i % 2 == 0)
        }
        // 5x5 alignment pattern.
        for (dy in -2..2) for (dx in -2..2) {
            set(m, fn, ALIGN_CENTER + dx, ALIGN_CENTER + dy, maxOf(abs(dx), abs(dy)) != 1)
        }
        // Fixed dark module.
        set(m, fn, 8, SIZE - 8, true)
        // Reserve the format areas (overwritten for the chosen mask).
        drawFormat(m, fn, 0)
    }

    private fun formatBits(mask: Int): Int {
        val data = (FORMAT_ECC_M shl 3) or mask
        var rem = data
        for (i in 0 until 10) rem = (rem shl 1) xor ((rem ushr 9) * 0x537)
        return ((data shl 10) or rem) xor 0x5412
    }

    private fun drawFormat(m: Array<BooleanArray>, fn: Array<BooleanArray>, mask: Int) {
        val d = formatBits(mask)
        fun bit(i: Int) = ((d ushr i) and 1) != 0
        for (i in 0..5) set(m, fn, 8, i, bit(i))
        set(m, fn, 8, 7, bit(6))
        set(m, fn, 8, 8, bit(7))
        set(m, fn, 7, 8, bit(8))
        for (i in 9..14) set(m, fn, 14 - i, 8, bit(i))
        for (i in 0..7) set(m, fn, SIZE - 1 - i, 8, bit(i))
        for (i in 8..14) set(m, fn, 8, SIZE - 15 + i, bit(i))
    }

    private fun placeData(m: Array<BooleanArray>, fn: Array<BooleanArray>, bits: BooleanArray) {
        var i = 0
        var right = SIZE - 1
        while (right >= 1) {
            if (right == 6) right = 5
            for (vert in 0 until SIZE) for (j in 0..1) {
                val x = right - j
                val upward = ((right + 1) and 2) == 0
                val y = if (upward) SIZE - 1 - vert else vert
                if (!fn[y][x] && i < bits.size) {
                    m[y][x] = bits[i]
                    i++
                }
            }
            right -= 2
        }
    }

    private fun maskBit(mask: Int, x: Int, y: Int): Boolean = when (mask) {
        0 -> (x + y) % 2 == 0
        1 -> y % 2 == 0
        2 -> x % 3 == 0
        3 -> (x + y) % 3 == 0
        4 -> (y / 2 + x / 3) % 2 == 0
        5 -> (x * y) % 2 + (x * y) % 3 == 0
        6 -> ((x * y) % 2 + (x * y) % 3) % 2 == 0
        else -> ((x + y) % 2 + (x * y) % 3) % 2 == 0
    }

    // ---------- mask penalty (ISO 18004, rules 1-4) ----------

    private fun penalty(m: Array<BooleanArray>): Int {
        var p = 0
        val col = BooleanArray(SIZE)
        for (i in 0 until SIZE) {
            p += linePenalty(m[i])
            for (y in 0 until SIZE) col[y] = m[y][i]
            p += linePenalty(col)
        }
        for (y in 0 until SIZE - 1) for (x in 0 until SIZE - 1) {
            val c = m[y][x]
            if (c == m[y][x + 1] && c == m[y + 1][x] && c == m[y + 1][x + 1]) p += 3
        }
        val dark = m.sumOf { row -> row.count { it } }
        val total = SIZE * SIZE
        p += abs(dark * 100 / total - 50) / 5 * 10
        return p
    }

    private fun linePenalty(line: BooleanArray): Int {
        var p = 0
        var run = 1
        for (i in 1 until line.size) {
            if (line[i] == line[i - 1]) {
                run++
                if (run == 5) p += 3 else if (run > 5) p += 1
            } else {
                run = 1
            }
        }
        for (i in 0..line.size - PAT_A.size) {
            if (matchAt(line, i, PAT_A) || matchAt(line, i, PAT_B)) p += 40
        }
        return p
    }

    private fun matchAt(line: BooleanArray, at: Int, pat: BooleanArray): Boolean {
        for (k in pat.indices) if (line[at + k] != pat[k]) return false
        return true
    }
}
