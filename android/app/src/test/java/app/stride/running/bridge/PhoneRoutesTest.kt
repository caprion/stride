package app.stride.running.bridge

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The route table's rules, tested without a phone.
 *
 * The plan's acceptance check for the Connect screen is one line: *"The key
 * never appears in any WebView-reachable surface: asserted by a test over
 * the bridge's route table."* This is that test.
 */
class PhoneRoutesTest {

    /** The frozen route table, as the plan writes it. */
    private val frozen = listOf(
        "/activities",
        "/activities/{id}",
        "/activities/{id}/fit",
        "/activities/{id}/film",
        "/activities/{id}/note",
        "/activities/{id}/update",
        "/activities/{id}/update/payload",
        "/activities/{id}/update/request",
        "/physiology/daily",
        "/physiology/sleep",
        "/physiology/hrv",
        "/physiology/vitals",
        "/physiology/latest",
        "/physiology/sources",
        "/fitness/fingerprint",
        "/fitness/trends",
        "/fitness/zones",
        "/stats/summary",
        "/stats/weekly",
        "/stats/pace-trends",
        "/stats/elevation",
        "/stats/personal-records",
        "/plan/current",
        "/plan/today",
        "/plan/week",
        "/plan/blocks",
        "/plan/sources",
        "/plan/adherence",
        "/plan/results",
        "/plan/import",
        "/plan/bases",
        "/plan/adopt",
        "/insights/today",
        "/insights/progress",
        "/insights/load",
        "/insights/rolling",
        "/insights/paces",
        "/insights/pacing-curve",
        "/insights/threshold",
        "/insights/stimulus",
        "/insights/challenges",
        "/insights/streaks",
        "/insights/heatmap",
        "/insights/chips",
        "/insights/year",
        "/compare",
        "/compare/candidates",
        "/health",
        "/health/daily",
        "/sync/status",
        "/sync/run",
        "/sync/runs",
        "/sync/history",
        "/sync/settings",
        "/auth/status",
        "/auth/garmin/personal-key",
        "/auth/garmin/personal-key/test",
        "/auth/garmin/fit-import",
        "/auth/garmin/logout",
        "/calendar",
        "/athlete/races",
        "/athlete/threshold",
        "/settings",
        "/settings/export",
        "/settings/import",
        "/settings/delete",
        "/update/settings",
    )

    /**
     * The routes the bridge's table was missing.
     *
     * The table is a copy of the frozen route table, and a copy drifts: a
     * route the router serves and the copy does not name is a 404 on the
     * phone. These are the eleven that were missing, and they are named
     * here so that the table cannot lose one of them again.
     */
    private val added = listOf(
        "/insights/load",
        "/insights/rolling",
        "/insights/challenges",
        "/insights/streaks",
        "/activities/{id}/fit",
        "/activities/{id}/film",
        "/activities/{id}/update",
        "/activities/{id}/update/payload",
        "/activities/{id}/update/request",
        "/update/settings",
    )

    /**
     * The measure route.
     *
     * A route the router serves and the bridge does not name is refused
     * with a 404 before anything is sent, so the phone could not reach the
     * measure at all. The bridge's table is a copy of the frozen route
     * table, and it names every route the router serves.
     */
    private val measures = listOf(
        "/measures/{measure}",
    )

    /**
     * The four insight routes.
     *
     * A route the router serves and the bridge does not name is refused
     * with a 404 before anything is sent, so the phone could not reach
     * them at all. The bridge's table is a copy of the frozen route
     * table, and it names every route the router serves.
     */
    private val insights = listOf(
        "/insights/paces",
        "/insights/pacing-curve",
        "/insights/threshold",
        "/insights/stimulus",
    )

    /**
     * The compression reading.
     *
     * A read of the athlete's own declared races, and a route the router
     * serves: a copy of the frozen route table that does not name it is a
     * 404 on the phone.
     */
    private val compression = listOf(
        "/insights/compression",
    )

    /**
     * The athlete's own facts: the races they typed and the threshold they
     * chose.
     *
     * They are written, not read, and the bridge's lock applies to a
     * write like to a read: the athlete's own history is the athlete's
     * own data.
     */
    private val athlete = listOf(
        "/athlete/races",
        "/athlete/threshold",
    )

    @Test
    fun `every route of the frozen table is known`() {
        for (route in frozen) {
            val decision = PhoneRoutes.decide("GET", route)
            assertTrue("$route is not known", decision.known)
        }
    }

    /**
     * The eleven routes the table was missing are known.
     *
     * A route the router serves and the bridge does not name is refused
     * with a 404 before anything is sent, so the phone's own screens
     * cannot reach it: the Progress wall's cards, the pace page, the run
     * film, the run update and the FIT file all failed that way.
     */
    @Test
    fun `the routes the table was missing are known`() {
        for (route in added) {
            assertTrue("$route is not known", PhoneRoutes.decide("GET", route).known)
        }
    }

    /**
     * A missing route carries the athlete's data, so the bridge's own
     * lock applies to it.
     *
     * The added routes are reads of the athlete's own history, and the
     * ones that are written are writes: a route the bridge refuses to
     * name would be a route the phone cannot see at all, and a route the
     * bridge names as a read would be a route a locked screen could read.
     */
    @Test
    fun `the routes the table was missing carry the athlete's data`() {
        for (route in added) {
            val read = PhoneRoutes.decide("GET", route)
            assertTrue("$route carries no data", read.carriesData)
            assertEquals("$route was classified wrongly", PhoneRoutes.Kind.Data, read.kind)

            val write = PhoneRoutes.decide("POST", route)
            assertTrue("$route carries no data", write.carriesData)
            assertEquals("$route was classified wrongly", PhoneRoutes.Kind.Write, write.kind)
        }
    }

    /**
     * The four insight routes are known, and they carry the athlete's
     * own data.
     *
     * The bridge refuses a path that its table does not name, so a route
     * the router serves and the copy does not name is a 404 on the
     * phone. The insight routes are reads of the athlete's own history,
     * and the bridge's lock applies to them like to any other read.
     */
    @Test
    fun `the insight routes are known and carry the athlete's data`() {
        for (route in insights) {
            val read = PhoneRoutes.decide("GET", route)
            assertTrue("$route is not known", read.known)
            assertTrue("$route carries no data", read.carriesData)
            assertEquals("$route was classified wrongly", PhoneRoutes.Kind.Data, read.kind)
        }
    }

    /**
     * The compression reading is known, and it carries the athlete's own
     * data.
     *
     * The reading is read from the races the athlete typed, so the
     * bridge's lock applies to it like to any other read.
     */
    @Test
    fun `the compression reading is known and carries the athlete's data`() {
        for (route in compression) {
            val read = PhoneRoutes.decide("GET", route)
            assertTrue("$route is not known", read.known)
            assertTrue("$route carries no data", read.carriesData)
            assertEquals("$route was classified wrongly", PhoneRoutes.Kind.Data, read.kind)
        }
    }

    /**
     * The athlete's own facts are known, and they are writes.
     *
     * A route the router serves and the bridge does not name is refused
     * with a 404 before anything is sent, so the phone could not enter a
     * race at all. The bridge treats anything that is not a read as a
     * write, and a write carries the athlete's own data.
     */
    @Test
    fun `the athlete's own facts are known and are writes`() {
        for (route in athlete) {
            val write = PhoneRoutes.decide("POST", route)
            assertTrue("$route is not known", write.known)
            assertTrue("$route carries no data", write.carriesData)
            assertEquals("$route was classified wrongly", PhoneRoutes.Kind.Write, write.kind)
        }
    }

    /**
     * The measure route is known, and it carries the athlete's own data.
     *
     * The measure is a read of the athlete's own history, so the bridge's
     * lock applies to it like to any other read.
     */    @Test
    fun `the measure route is known and carries the athlete's data`() {
        for (route in measures) {
            val read = PhoneRoutes.decide("GET", route)
            assertTrue("$route is not known", read.known)
            assertTrue("$route carries no data", read.carriesData)
            assertEquals("$route was classified wrongly", PhoneRoutes.Kind.Data, read.kind)
        }
        // The route the app asks for: the placeholder stands for the
        // measure's own name.
        val asked = PhoneRoutes.decide("GET", "/measures/steady")
        assertTrue("/measures/steady is not known", asked.known)
        assertTrue("/measures/steady carries no data", asked.carriesData)
    }

    @Test
    fun `a route that is not in the frozen table is refused`() {
        val refused = listOf(
            "/network/settings",
            "/tiles/proxy",
            "/gear",
            "/auth/garmin/login",
            "/auth/garmin/mfa",
            "/auth/garmin/developer-key",
            "/auth/garmin/callback",
            "/auth/pair-code",
            "/auth/pair",
            "/auth/devices",
            "/stats/monthly",
            "/stats/hr-zones",
            "/",
            "",
        )
        for (route in refused) {
            assertFalse("$route is known", PhoneRoutes.decide("GET", route).known)
        }
    }

    @Test
    fun `an id is one path segment and nothing more`() {
        assertTrue(PhoneRoutes.decide("GET", "/activities/17").known)
        assertFalse(PhoneRoutes.decide("GET", "/activities/17/laps").known)
        assertFalse(PhoneRoutes.decide("GET", "/activities/17/17").known)
        assertTrue(PhoneRoutes.decide("POST", "/activities/17/note").known)
        assertFalse(PhoneRoutes.decide("POST", "/activities//note").known)
        assertFalse(PhoneRoutes.decide("POST", "/activities/17/note/other").known)
    }

    @Test
    fun `settings and notes retain data and write lock classification`() {
        for (path in listOf("/settings", "/settings/export", "/settings/import", "/settings/delete", "/activities/17/note")) {
            for (method in listOf("GET", "POST")) {
                val decision = PhoneRoutes.decide(method, "/api/v1$path?source=phone")
                assertTrue(decision.known)
                assertTrue(decision.carriesData)
                assertEquals(if (method == "GET") PhoneRoutes.Kind.Data else PhoneRoutes.Kind.Write, decision.kind)
            }
        }
    }

    /**
     * The key routes are refused whatever the method is, and whatever is
     * appended to the path.
     *
     * **The query string is the whole point.** A guard that is decided on the
     * raw path is a guard that `/auth/garmin/personal-key?x=1` turns off:
     * the router splits the path at the `?` and matches what is left, so
     * the request would reach the key route while the guard thought it was
     * looking at something else.
     */
    @Test
    fun `the key routes are refused, including the query-string forms`() {
        val keyRoutes = listOf(
            "/auth/garmin/personal-key",
            "/auth/garmin/personal-key/test",
        )
        for (route in keyRoutes) {
            for (method in listOf("GET", "POST", "PUT", "DELETE")) {
                for (path in listOf(
                    route,
                    "$route?x=1",
                    "$route?",
                    "$route?key=abc",
                    "/api/v1$route",
                    "/api/v1$route?x=1",
                )) {
                    val decision = PhoneRoutes.decide(method, path)
                    assertTrue("$method $path carries the key", decision.carriesKey)
                    assertEquals(
                        "$method $path was classified wrongly",
                        PhoneRoutes.Kind.GarminKey,
                        decision.kind,
                    )
                }
            }
        }
    }

    @Test
    fun `the query string is not part of the route`() {
        assertEquals("/activities", PhoneRoutes.routeOf("/activities?limit=10"))
        assertEquals("/activities", PhoneRoutes.routeOf("/activities?"))
        assertEquals("/activities", PhoneRoutes.routeOf("/activities#top"))
        assertEquals("/activities", PhoneRoutes.routeOf("/api/v1/activities"))
        assertEquals("/activities", PhoneRoutes.routeOf("/api/v1/activities?limit=10"))
    }

    @Test
    fun `the api prefix is only a prefix when it is a whole segment`() {
        assertEquals("/activities", PhoneRoutes.routeOf("/api/v1/activities"))
        assertEquals("/api/v10/activities", PhoneRoutes.routeOf("/api/v10/activities"))
    }

    /** The plan's acceptance check, over the whole table. */
    @Test
    fun `no route of the frozen table carries the key to the page`() {
        for (route in frozen) {
            for (method in listOf("GET", "POST", "PUT", "DELETE")) {
                val decision = PhoneRoutes.decide(method, route)
                val carriesKey = decision.carriesKey
                val isKeyRoute = route.startsWith("/auth/garmin/personal-key")
                assertEquals(
                    "$method $route was classified wrongly",
                    isKeyRoute,
                    carriesKey,
                )
            }
        }
    }

    @Test
    fun `a pull is a pull and a logout is a logout`() {
        assertEquals(
            PhoneRoutes.Kind.Pull,
            PhoneRoutes.decide("POST", "/sync/run").kind,
        )
        assertEquals(
            PhoneRoutes.Kind.Logout,
            PhoneRoutes.decide("POST", "/auth/garmin/logout").kind,
        )
        assertEquals(
            PhoneRoutes.Kind.Data,
            PhoneRoutes.decide("GET", "/activities").kind,
        )
        assertEquals(
            PhoneRoutes.Kind.Write,
            PhoneRoutes.decide("POST", "/plan/import").kind,
        )
    }

    @Test
    fun `a status route carries no athlete data`() {
        val decision = PhoneRoutes.decide("GET", "/health")
        assertEquals(PhoneRoutes.Kind.Status, decision.kind)
        assertFalse(decision.carriesData)
    }

    @Test
    fun `a read of the athlete's own history carries data`() {
        val decision = PhoneRoutes.decide("GET", "/activities")
        assertTrue(decision.carriesData)
    }
}
