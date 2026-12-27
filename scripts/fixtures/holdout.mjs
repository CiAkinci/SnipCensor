// Held-out scenes: other fonts, themes, sizes and values than scenes.mjs.
// Detector rules must not be tuned by looking at these. If a scene here
// inspires a fix, move it to scenes.mjs and write a new one.
const j = (...p) => p.join("");
const s = (c, t) => `<s data-c="${c}">${t}</s>`;
const lines = (...l) => l.map((x) => `<div>${x || "&nbsp;"}</div>`).join("");
const box = (css, body) => `<div style="height:100vh;padding:26px 30px;${css}">${body}</div>`;
const T = {
  gh: j("gh", "s_", "b8Vn2Kc6Xz4Mq9Lw3Pt7Rj5Yd1Hf0Sg8TaU"),
  gl: j("gl", "pat-", "Yx7Kp2Wn9Rt4Bv6Mz3Qc"),
  aws: j("AK", "IA", "J5XW8QPT3NVR2KDM"),
  google: j("AI", "za", "SyB7n4Kq9Xw2Lm5Rt8Vc3Zp6Hd1Jf0GsQeY"),
  sg: j("S", "G.", "k3Jd8Fh2Lq9Zx4Cv7Bn1Mw.", "t6Yr5Ue3Wq2As9Df8Gh7Jk4Lz1Xc0Vb"),
  jwt: j("ey", "JhbGciOiJSUzI1NiJ9.", "ey", "JpZCI6NDIsInJvbGUiOiJ2aWV3ZXIifQ.", "Pz8Kq3Xv6Wn1Rt5Yb9Mc2Lf7Hd4Js0Ga"),
  npm: j("np", "m_", "V4kT9zQ2xL7mR3wB8nC5yH1jF6dP0sGaEuKo"),
};

export const holdout = [
  { name: "h-booking-mail", size: [820, 460], scale: 2, html: box("background:#fff7ed;color:#431407;font:17px/1.7 Palatino,serif", `<h2>Your booking</h2><div>Guest: Robin Placeholder</div>
    <div>Contact: ${s("email", "robin.booking@example.org")}</div><div>Phone: ${s("phone", "+1 617-555-0186")}</div><div>Door code and password: ${s("password", "Walnut-7731-bay")}</div>
    <div>Check-in 14 May 2027 from 15:00, room 212</div>`) },
  { name: "h-request-wrap", size: [620, 440], scale: 2, html: box("background:#0b1021;color:#c8d3f5;font:15px/1.65 Menlo,monospace", `<div>GET /v2/orders HTTP/1.1</div><div>Host: shop.example.com</div>
    <div style="word-break:break-all;width:540px">Authorization: Bearer ${s("api_key", T.jwt)}</div><div>X-Forwarded-For: ${s("ip_address", "203.0.113.201")}</div><div>Cache-Control: no-store</div>`) },
  { name: "h-kube-secret", size: [980, 440], scale: 2, html: box("background:#002b36;color:#93a1a1;font:15px/1.7 'Courier New',monospace", lines(
    "$ kubectl describe pod checkout-6f9", "Name: &nbsp; &nbsp; checkout-6f9", `Node: &nbsp; &nbsp; ${s("hostname", "worker-3.cluster.local")}`, `IP: &nbsp; &nbsp; &nbsp; ${s("ip_address", "10.42.7.19")}`,
    `Env: &nbsp; &nbsp; &nbsp;API_SECRET=${s("password", "Tulip-Engine-406")}`, `&nbsp; &nbsp; &nbsp; &nbsp; &nbsp;GITLAB_TOKEN=${s("api_key", T.gl)}`, "Restarts: 2", "Age: &nbsp; &nbsp; &nbsp;14d")) },
  { name: "h-python-code", size: [1040, 440], scale: 2, html: box("background:#282a36;color:#f8f8f2;font:14px/1.75 Monaco,monospace", lines(
    "import httpx", "", `client = httpx.Client(base_url="http://${s("ip_address", "172.18.0.5:9000")}")`, `headers = {"Authorization": "Bearer ${s("api_key", T.jwt.slice(0, 74))}"}`,
    `maps_key = "${s("api_key", T.google)}"`, `OWNER = "${s("email", "noor.fixture@example.org")}"`, "for page in range(1, 12):", "&nbsp; &nbsp; client.get(f'/items/{page}', headers=headers)")) },
  { name: "h-crm-light", size: [1100, 420], scale: 1, html: box("background:#fff;color:#374151;font:14px/1.6 Tahoma,sans-serif", `<h3>Open tickets</h3>
    <div>#5521 Robin Sample, ${s("email", "robin.sample@example.net")}, ${s("phone", "+1 503-555-0128")}</div><div>#5522 Sky Testcase, ${s("email", "sky@example.io")}, ${s("phone", "+44 20 7946 0123")}</div>
    <div>#5523 Kai Dummy, card ${s("card", "3782 822463 10005")}, IBAN ${s("iban", "FR14 2004 1010 0505 0001 3M02 606")}</div><div>Average reply time 3.4 hours over 28 days</div>`) },
  { name: "h-windows-shell", size: [980, 380], scale: 1, html: box("background:#0c0c0c;color:#ccc;font:16px/1.5 'Lucida Console',monospace", lines(
    `C:\\Users\\${s("user_path", "FrankieStub")}> ping ${s("ip_address", "192.168.40.21")}`, "Reply: bytes=32 time=4ms TTL=64", `C:\\Users\\${s("user_path", "FrankieStub")}> set AWS_ACCESS_KEY_ID=${s("api_key", T.aws)}`, "Packets: Sent = 4, Received = 4, Lost = 0")) },
  { name: "h-changelog", size: [900, 460], scale: 2, negative: true, html: box("background:#f8fafc;color:#0f172a;font:15px/1.7 Verdana,sans-serif", `<h2>Changelog</h2><p><b>6.3.0</b>, 2026-11-19. Password reset emails now expire after 20 minutes.</p>
    <p><b>6.2.4</b>, 2026-10-02. Fixed 17 bugs, closed issues 4410 to 4427.</p><p>Token refresh: retries 3 times. Phone field: optional. Port 8080 stays the default.</p>`) },
  { name: "h-profile-card", size: [820, 440], scale: 2, html: box("background:#0f766e;color:#f0fdfa;font:17px/1.7 'Trebuchet MS',sans-serif", `<h2>Pat Nobody</h2>
    <div>Home: ${s("phone", "+1 (646) 555-0117")}</div><div>UK office: ${s("phone", "+44 1632 960 455")}</div><div>${s("email", "pat_nobody@example.co.uk")}</div>
    <div>Gateway ${s("ip_address", "172.20.1.254")}</div><div>Joined 02/11/2019, badge 77120</div>`) },
  { name: "h-receipt-serif", size: [800, 520], scale: 2, html: box("background:#fffef9;color:#222;font:17px/1.6 Georgia,serif", `<h2>Payment receipt</h2>
    <p>Paid with card ${s("card", "5555 5555 5555 4444")} on 3 November 2026.</p><p>Refunds go to IBAN ${s("iban", "DE89 3704 0044 0532 0130 00")}.</p>
    <p>Receipt no. 88-20261103-7. Amount: 312.40 EUR.</p><p>Contact ${s("email", "billing-desk@example.org")}</p>`) },
  { name: "h-contacts-dark", size: [900, 420], scale: 2, html: box("background:#101418;color:#e5e7eb;font:15px/1.9 Arial,sans-serif", `<b>Emergency contacts</b><br>Alex Example, ${s("phone", "+1 415-555-0132")}, ${s("email", "alex@example.edu")}<br>
    Jamie Specimen, ${s("phone", "+49 30 23125 000")}, ${s("email", "j.specimen@example.de")}<br>Office hours 09:00 to 17:00, room 4.12`) },
];
