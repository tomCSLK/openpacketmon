# Changelog

All notable changes to openpacketmon are documented in this file.

openpacketmon starts from Sniffnet `main` at commit `ab4bf739d464` (2026-10-20, after Sniffnet v1.5.1);
the history of this repository starts with one initial commit of the cleaned-up fork.
The history of Sniffnet itself is in its own changelog: <https://github.com/GyulyVGC/sniffnet/blob/main/CHANGELOG.md>.

## [0.5.6] - 2026-12-15

### Interface

- Export as CSV and text besides PCAP: "Export …" on the packets page and the packet page opens a dialog with the format,
  the packets (all, those of the filters, those selected, or the packet shown) and for CSV the separator (comma, or
  semicolon with a byte order mark for spreadsheets with German settings), for text the layers and the hex dump. CSV
  has the columns of the list; fields from the network that start with `=`, `+`, `-` or `@` get a `'` before them, so a
  spreadsheet does not run them as formulas, and control characters become dots in both formats. The file is written
  in blocks of 1,000 packets in the background, with progress and a way to stop it; a running capture goes on
  meanwhile. The choices are kept in `conf.toml` (`[export]`)
- Several packets can be selected in the list: Ctrl+click adds or removes one, Shift+click and Shift+arrow select a
  range, Ctrl+A all packets shown, Esc clears the selection; a bar shows how many are selected, and the context menu
  of a row exports them. The selection stays when the filter changes
- A capture file is opened, not started: with the source "Capture file" the buttons say "Open file"; while it is read
  the header says "Reading file" and offers no pause; afterwards "Close file" closes it without a question (nothing is
  lost) and "Open another file …" reads the next one with the same settings. Ctrl+O opens a capture file from any page.
  The card shows the time span of the file instead of a duration
- The bar below the packet list says how many packets "match the filter" (it said "selection", which is now the packets
  selected)
- The overview says "1 packet with a finding of the TCP analysis" instead of "1 packets"

### Documentation

- The README shows pictures of the program, made by the GUI tests from a made-up capture (`src/gui/tests/demo.rs`)

### Build

- Windows builds with Rust 1.100 again. With it, the capture helper imported `WaitOnAddress` and `WakeByAddress*` from
  `vertdll.dll` instead of `api-ms-win-core-synch-l1-2-0.dll` and crashed at its first contended lock: pcap 2.5.0 brings
  windows-sys 0.36, whose import library knows these functions only through `vertdll.dll` (windows-rs #2027), and since
  Rust 1.100 the linker reaches it first. `capture/src/link_order.rs` references the three functions from windows-sys 0.61,
  and `dev/build-installer.ps1` refuses programs that import from `vertdll.dll`. The published Windows installers up to 0.5.4
  were built with Rust 1.99.1 and are not affected

### Dependencies

- serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650: stack overflow on deeply nested input, RUSTSEC-2026-0659);
  serde 1.0.230 and pin-project-lite 0.2.19 replace yanked versions

## [0.5.4] - 2026-11-25

### Interface

- The packet page shows the structure of the headers below the bytes: each layer as the RFCs draw it, in rows of 32 bits
  with a ruler, every field at its bits (the IPv4 header length and DSCP/ECN, the single TCP flags, the DNS flags, RTP
  and RTCP …); long fields and the payload take one row with broken edges. It shows the names of the fields or their
  values, and a tooltip both with the bits. A field there marks its bytes in the hex dump and the field around them in
  the layers, and a field or byte chosen there marks the fields in its bytes
- Known layouts: Ethernet, 802.1Q, Linux cooked capture, loopback, ARP, IPv4, IPv6 and its extension headers, TCP, UDP,
  ICMP, ICMPv6, IGMP, DNS, mDNS, LLMNR, TLS records, QUIC, NTP, DHCP, DHCPv6, RTP and RTCP; text protocols and other
  data are one block
- The traffic charts of the overview and the statistics as in opennetmon 0.7.1: incoming and outgoing as solid lines
  (outgoing was dashed), and a third series "Total" (incoming plus outgoing) as a grey area behind them; the legend
  hides and shows each series of its chart until the program ends, and the axis follows the series shown

### Dependencies

- etherparse 0.21.1 (RUSTSEC-2026-0596: out-of-bounds read on malformed IPv6 extension headers in lax parsing, which the
  packet parser uses) and url 2.5.9 (RUSTSEC-2026-0592)
- toml is only used by the tests now; the build checks the service names with rustrict in release builds too, not only
  in debug builds

## [0.5.2] - 2026-11-12

### Interface

- On the capture page the start button of the top bar starts the capture with the choices of the page, like the button at
  its end; before, it only opened the page that was already open

### Capture

- Network adapters are opened in promiscuous mode, like Wireshark does; on a mirror port or a network TAP the adapter used
  to drop every frame for other devices. A switch on the capture page turns it off; an adapter that refuses the mode (some
  Wi-Fi adapters under Npcap, `any` under Linux) is opened without it, and the running capture says so

### Dependencies

- rustix 1.1.6 (RUSTSEC-2026-0486 concerns its xattr functions, which openpacketmon does not use)

## [0.5.0] - 2026-11-10

### Interface

- New look in the style of opensecmon: a top bar with the pages and the capture state instead of the violet sidebar, a
  status bar, grey with a calm blue, the fonts Fira Sans and Fira Code instead of Inter, new symbols after Lucide and a new
  logo (a magnifier over packets) with new program icons
- Settings with their own navigation; the release notes of the installed version under Settings → Updates, and a note in
  the status bar when a new version is out

### Calls (VoIP)

- SIP over UDP and TCP (port 5060, and on other ports by its first line), SDP, RTP and RTCP in the packet list, the packet
  details and the display filter (`sip`, `rtp`, `rtcp`, `sip.method`, `sip.from`, `rtp.ssrc`, `voip.call_id` …); RTP is found
  by the session description and, unless turned off, by its form
- Statistics → Calls lists the calls with state, sides, duration, codec and voice quality (loss and jitter after RFC 3550);
  the page of a call shows its facts, its flow as a ladder and its voice streams, and a bad connection also shows on the
  overview
- Listening to G.711 calls (A-law and µ-law), one side or both, and saving them as WAV, after a one-time note on the
  confidentiality of the spoken word (§ 201 of the German criminal code)
- AI assistants get the tool `calls` (list, flow, quality), never the voice; phone numbers keep only their last two digits
  in all answers and packet contents, and keys of SRTP are replaced by `x`

## [0.4.0] - 2026-11-02

First public version. This list describes what differs from Sniffnet.

### Interface

- New native interface (egui, wgpu) in the style of opennetmon instead of Sniffnet's desktop UI: capture page (adapter with
  activity curves, capture file, IPFIX collector, BPF filter, PCAP export), overview with tiles, live chart and top lists,
  connections, hosts, services, programs, notifications with badge and sounds, and settings; light and dark design with a
  violet sidebar; English and German; the font Inter is built in
- The program works like Wireshark: closing the window ends it, with a question while a capture is running; there is no
  background service, tray icon or autostart. Several windows can run side by side
- A back arrow on every page, also with Alt+Left and the back button of the mouse. Statistics, packet list and saving as
  PCAP can take the connection filter, so the Connections page opens the statistics of everything its search selects
- The filter fields suggest fields, operators and connectors while typing, with short explanations, and in the
  connection filter the values of the capture
- AI assistants can read the capture over MCP (`openpacketmon mcp`): state, overview, connections, packets without their contents and statistics, off until turned on in the settings
- Packet contents for AI assistants (follow stream, bytes of a packet) with a switch of their own that ends with the window, secrets in HTTP headers, URL queries and passwords replaced by `x`; the sidebar shows while assistants have access
- The window and `openpacketmon mcp` prove to each other that they know the access token without sending it, and the filters of an assistant see hidden values as hidden
- Adapters without IP traffic (Bluetooth, NFLOG, NFQUEUE) are greyed out on the capture page with a note instead of an
  activity curve and cannot be chosen; a capture on such an adapter or file stops with the reason instead of showing nothing
- Options `--adapter`, `--import` and `--list-adapters`
- Debian package with a start menu entry
- Connections are filtered with one field in the grammar of the display filter, with fields of their own (`ip.addr`,
  `port`, `proto`, `direction`, `service`, `domain`, `as.name`, `country`, `program`, `bytes`, `favorite` …), checked
  while typing and explained in a help section; pages with page numbers and a field to type the page
- The connection page shows the jumps to its packets, statistics and connections next to the values they belong to;
  latency is measured from its line in the remote side card
- Favorites are hosts, programs and IP addresses (typed in the settings or starred on the connection page); services
  can no longer be favorites
- Notifications only report favorites with new traffic
- The top lists of the overview stay inside their cards; program names cut by Linux to 15 characters are completed from
  the path (`evolution-calendar-factory` instead of `evolution-calen`)

### Packet analysis

- Packet store: the packets of a capture are kept in memory (10,000 to 2 million packets, 256 MiB to 2 GiB), whole or as
  headers only, chosen on the capture page or in the settings; live captures then take whole packets
- New page *Packets*: one continuous list, as in Wireshark, that scrolls through all packets matching the display filter,
  loads only the rows in view and follows new packets at the end during a capture; "Go to packet" (Ctrl+G), Ctrl+Home/End,
  Page Up/Down and the arrow keys; back from the packet details the list is where it was
- Fields, layers and bytes of the packet details can be copied with Ctrl+C or the context menu; control characters from the
  packets are replaced in what is copied
- Packet details: layer tree and hex dump, a field marks its bytes and a byte selects its field. Layers: Ethernet, VLAN,
  Linux cooked capture, ARP, IPv4, IPv6, TCP, UDP, ICMP, ICMPv6, IGMP, DNS, mDNS, LLMNR, DHCP, DHCPv6, TLS (with server
  name, ALPN and versions, also over several TCP segments), HTTP/1, SSDP, NTP and the QUIC header
- Display filter with about 90 fields, e.g. `dns`, `tls.sni contains amazon`, `ip.addr == 192.168.1.0/24 and not arp`,
  `dns.time > 100ms`; checked while typing and explained when wrong
- Coloring rules in the packet list (errors and resets, TCP setup and teardown, DNS, local services, TLS/QUIC, HTTP …)
- Follow stream: the payload of a TCP or UDP connection in both directions as text or hex; for long connections it reads only the
  headers of each packet
- Saving the stored packets (all or the filtered ones) as a PCAP file
- TCP analysis of the stored packets: retransmissions, gaps, segments out of order, duplicate ACKs, zero windows,
  keep-alives and window updates are marked and can be filtered (`tcp.analysis.flags`, `tcp.analysis.retransmission` …);
  round trip times of ACKs, handshake times and DNS response times, with links between a packet and the one it
  acknowledges or answers
- New page *Statistics*: for all stored packets, a display filter or one connection a traffic chart, the protocol hierarchy,
  the findings of the TCP analysis and the response times, each linked to its packets

### Changed from Sniffnet

- Capture rights moved to the small helper `openpacketmon-capture`: it opens the adapter, drops its rights for good and
  passes the packets on without looking into them, so the program that parses foreign traffic runs without special rights.
  Even the capture filter is compiled after the rights are gone.
  The helper ends with the program. The package sets the capabilities on the helper instead of on `openpacketmon`
- Service names come from the IANA Service Name and Transport Protocol Port Number Registry (public domain) instead of
  nmap; `dev/update-services.py` regenerates the list. Some names changed (`bootps`/`bootpc` instead of `dhcps`/`dhcpc`,
  `ssdp` instead of `upnp`, `submissions` for port 465), and nmap's names for trojans and unofficial ports are gone:
  such connections show the service `?` or the name IANA registered for the port
- No built-in MaxMind GeoLite2 databases (the binary is about 20 MB smaller): *Settings → Geolocation* downloads the free
  DB-IP Lite databases (country and ASN, CC BY 4.0) on request, shows their date and warns after 60 days; MaxMind files of
  `geoipupdate` in `/var/lib/GeoIP` and own MMDB files still work. New databases apply without a restart to the addresses
  found afterwards. Without a database, overview and hosts point to the settings; with DB-IP data the sidebar links to
  db-ip.com, as its license asks
- The update check looks at the releases of this repository
- New name and logo; package, binary and configuration directory are called `openpacketmon`, independent of Sniffnet

### Removed from Sniffnet

- Sniffnet's desktop UI (iced), charts (plotters), fonts, icons, flags, themes, sound files and the 14 UI translations; the
  sounds are now generated by the program
- The IP blacklist, and the data threshold and blacklist notifications and their forwarding to a URL
- Sniffnet's Windows (MSI) and macOS packaging. Windows has its own signed installer instead (Inno Setup,
  `dev/build-installer.ps1`, needs Npcap), added to the 0.4.0 release on 2026-11-03; no macOS version
- Files that only apply to the Sniffnet project (funding, website, audits, upstream CI)
- Program icons are not looked up (the icon crate depended on the old UI toolkit)

### Project

- `NOTICE` lists the files of Sniffnet changed for openpacketmon, and each of them says so at its top (Apache License
  section 4(b)); `dev/check-notices.sh` finds changed files of Sniffnet without such a notice
- `THIRD-PARTY-LICENSES.txt` lists the licenses of all compiled-in crates (with those of the fallback fonts built into
  egui), the font Inter, the service names and the geolocation and test data (generated by `dev/third-party-licenses.py`); the package installs it with NOTICE to
  `/usr/share/doc/openpacketmon/`, and the sidebar links to both (*Licenses*)
- `cargo deny` checks licenses, sources and RustSec advisories of all dependencies (`deny.toml`), also in the CI
- `SECURITY.md`, `CONTRIBUTING.md`, templates for pull requests and issues, and a DCO sign-off check for pull requests
- `dev/build-deb.sh` builds the package; `dev/release.sh` checks, builds and publishes a release
