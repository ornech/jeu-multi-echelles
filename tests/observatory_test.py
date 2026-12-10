import unittest

from observatory import GatewayResponse, RustGateway, create_app


class Gateway(RustGateway):
    def __init__(self):
        pass

    def get(self, path):
        if path == "world":
            return GatewayResponse(200, {"tick": 4, "region": "r1"})
        if path == "stations":
            return GatewayResponse(200, {"tick": 4, "stations": [{"id": "1", "name": "Kourou"}]})
        if path == "stations/1":
            return GatewayResponse(
                200,
                {
                    "tick": 4,
                    "place": 1,
                    "name": "Kourou",
                    "residents": 10,
                    "market": [{"good": 2, "stock": 3, "price": 4}],
                    "delivery": [],
                },
            )
        return GatewayResponse(200, {"status": "unavailable", "code": "not_implemented"})

    def post(self, path, payload):
        return GatewayResponse(202, {"accepted": True, "payload": payload})


class ObservatoryTest(unittest.TestCase):
    def setUp(self):
        self.client = create_app(Gateway()).test_client()

    def test_home_and_station_pages_are_available(self):
        self.assertEqual(self.client.get("/").status_code, 200)
        self.assertEqual(self.client.get("/stations").status_code, 200)
        self.assertEqual(self.client.get("/stations/1").status_code, 200)
        self.assertEqual(self.client.get("/contracts").status_code, 200)

    def test_data_is_forwarded_without_local_simulation(self):
        response = self.client.get("/api/stations/1")
        self.assertEqual(response.status_code, 200)
        self.assertEqual(response.get_json()["market"][0]["stock"], 3)

    def test_catalogue_goods_is_exposed_for_display(self):
        response = self.client.get("/api/catalogue/goods")
        self.assertEqual(response.status_code, 200)
        goods = response.get_json()["goods"]
        self.assertEqual(goods[0]["code"], 1)
        self.assertEqual(goods[0]["id"], "textile")

    def test_administrative_time_advance_is_forwarded(self):
        response = self.client.post("/api/control/time", json={"action": "advance", "ticks": 1440})
        self.assertEqual(response.status_code, 202)
        self.assertEqual(response.get_json()["payload"]["ticks"], 1440)

    def test_administrative_time_advance_rejects_invalid_ticks(self):
        response = self.client.post("/api/control/time", json={"action": "advance", "ticks": 0})
        self.assertEqual(response.status_code, 400)
        response = self.client.post(
            "/api/control/time", json={"action": "advance", "ticks": 60, "target_tick": "43200"}
        )
        self.assertEqual(response.status_code, 400)

    def test_administrative_time_controls_support_pause_resume_and_target(self):
        for action in ("pause", "resume"):
            response = self.client.post("/api/control/time", json={"action": action})
            self.assertEqual(response.status_code, 202)
            self.assertEqual(response.get_json()["payload"]["action"], action)
        response = self.client.post(
            "/api/control/time", json={"action": "advance", "target_tick": 43200}
        )
        self.assertEqual(response.status_code, 202)
        self.assertEqual(response.get_json()["payload"]["target_tick"], 43200)

    def test_time_status_is_forwarded(self):
        response = self.client.get("/api/control/time")
        self.assertEqual(response.status_code, 200)

    def test_missing_sections_are_explicit(self):
        response = self.client.get("/api/sections/diplomacy")
        self.assertEqual(response.get_json()["status"], "unavailable")

    def test_privileged_endpoint_does_not_write_intentions(self):
        response = self.client.post("/api/intentions", json={"type": "intent.submit"})
        self.assertEqual(response.status_code, 501)
        self.assertEqual(response.get_json()["code"], "observatory.player_transport_required")


if __name__ == "__main__":
    unittest.main()
