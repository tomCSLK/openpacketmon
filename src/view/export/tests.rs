use std::sync::atomic::Ordering;

use serial_test::serial;

use super::*;
use crate::config::conf::Conf;
use crate::config::packet_store::PacketStoreConf;
use crate::dissect::tests::{ETH, dns_query, udp_packet};
use crate::utils::types::timestamp::Timestamp;

/// A store with `count` packets: DNS queries for odd numbers, other UDP for even ones
fn store(count: u64) -> SharedPacketStore {
    let store = SharedPacketStore::new(PacketStoreConf::default(), ETH);
    for i in 1..=count {
        let data = if i % 2 == 1 {
            udp_packet(53_000, 53, &dns_query(1, 0x0100, "example.org", 1, 1))
        } else {
            udp_packet(40_000, 9_999, b"\x1b[31mred\x07")
        };
        #[allow(clippy::cast_possible_truncation)]
        let len = data.len() as u32;
        store.lock().push(
            Timestamp::new(1, i64::try_from(i).unwrap()),
            len,
            data.into(),
            None,
        );
    }
    store
}

fn export(store: &SharedPacketStore, numbers: &[u64], choice: ExportConf) -> (String, bool) {
    let mut out = Vec::new();
    let progress = Progress::default();
    let done = write(Lang::En, store, numbers, choice, &progress, &mut out).unwrap();
    (String::from_utf8(out).unwrap(), done)
}

fn choice(format: ExportFormat) -> ExportConf {
    ExportConf {
        format,
        ..ExportConf::default()
    }
}

#[test]
fn picked_packets_are_kept_as_ranges() {
    let mut picked = Picked::of([5, 3, 4, 9, 7]);
    assert_eq!(picked.len(), 5);
    assert_eq!(picked.numbers().collect::<Vec<_>>(), [3, 4, 5, 7, 9]);
    assert_eq!(picked.ranges.len(), 3);
    // 6 and 8 join the ranges into one
    picked.insert(6);
    picked.insert(8);
    assert_eq!(picked.ranges.len(), 1);
    assert_eq!(picked.len(), 7);
    picked.insert(6);
    assert_eq!(picked.len(), 7);
    // taking one out of the middle splits it
    picked.toggle(6);
    assert!(!picked.contains(6));
    assert!(picked.contains(5) && picked.contains(7));
    assert_eq!(picked.ranges.len(), 2);
    picked.remove(3);
    picked.remove(9);
    picked.remove(100);
    assert_eq!(picked.numbers().collect::<Vec<_>>(), [4, 5, 7, 8]);
    assert_eq!(picked.len(), 4);
    for n in [4, 5, 7, 8] {
        picked.toggle(n);
    }
    assert!(picked.is_empty());
    assert!(picked.ranges.is_empty());
    // the largest number has no next one
    let mut edge = Picked::of([u64::MAX, u64::MAX - 1]);
    assert_eq!(edge.len(), 2);
    edge.remove(u64::MAX);
    assert!(edge.contains(u64::MAX - 1));
}

#[test]
fn a_csv_field_cannot_act_in_a_spreadsheet() {
    assert_eq!(csv_cell("DNS", true), "\"DNS\"");
    assert_eq!(csv_cell("say \"hi\", ok", true), "\"say \"\"hi\"\", ok\"");
    assert_eq!(csv_cell("a\r\nb\tc", true), "\"a..b.c\"");
    for formula in ["=1+1", "+1", "-1", "@SUM(A1)"] {
        assert_eq!(csv_cell(formula, true), format!("\"'{formula}\""));
    }
    // a time before the first packet is ours, not the network's: it stays a number
    assert_eq!(csv_cell("-0.000001", false), "\"-0.000001\"");
}

#[test]
fn csv_has_a_head_and_a_line_per_packet() {
    let store = store(3);
    let (csv, done) = export(&store, &[1, 2, 3], choice(ExportFormat::Csv));
    assert!(done);
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(lines.len(), 5, "{csv}");
    assert_eq!(lines[4], "");
    assert_eq!(
        lines[0],
        "\"No.\",\"Time (s)\",\"Source\",\"Destination\",\"Protocol\",\"Length\",\"Info\""
    );
    assert!(lines[1].starts_with("\"1\",\"0.000000\",\"192.168.1.10\",\"192.168.1.1\",\"DNS\","));
    assert!(lines[1].contains("example.org"), "{}", lines[1]);
    assert!(!csv.contains('\u{feff}'));

    // with the semicolon, as a spreadsheet with German settings reads it
    let semicolon = ExportConf {
        separator: CsvSeparator::Semicolon,
        ..choice(ExportFormat::Csv)
    };
    let (csv, _) = export(&store, &[2], semicolon);
    assert!(csv.starts_with("\u{feff}\"No.\";\"Time (s)\";"), "{csv}");
    assert_eq!(csv.lines().count(), 2);
}

#[test]
fn text_has_the_lines_and_on_wish_the_layers_and_bytes() {
    let store = store(2);
    let lines_only = ExportConf {
        layers: false,
        ..choice(ExportFormat::Text)
    };
    let (text, _) = export(&store, &[1, 2], lines_only);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(
        lines[0].starts_with("    No.      Time (s) Source"),
        "{text}"
    );
    assert!(
        lines[1].starts_with("      1      0.000000 192.168.1.10"),
        "{text}"
    );

    let (text, _) = export(&store, &[1, 2], choice(ExportFormat::Text));
    assert_eq!(text.matches("    No.").count(), 2, "{text}");
    assert!(text.contains("\nFrame 1: "), "{text}");
    assert!(text.contains("\n  Arrival Time: "), "{text}");
    assert!(text.contains("\nUser Datagram Protocol"), "{text}");
    assert!(!text.contains("\n0000  "), "{text}");

    let all = ExportConf {
        bytes: true,
        ..choice(ExportFormat::Text)
    };
    let (text, _) = export(&store, &[2], all);
    assert!(text.contains("\n0000  "), "{text}");
    // the escape sequence and the bell of the payload do not reach a terminal
    assert!(!text.contains(['\u{1b}', '\u{7}']), "{text}");
}

#[test]
fn pcap_is_written_as_the_store_writes_it() {
    let store = store(3);
    let mut out = Vec::new();
    write(
        Lang::En,
        &store,
        &[1, 3],
        choice(ExportFormat::Pcap),
        &Progress::default(),
        &mut out,
    )
    .unwrap();
    let expected = {
        let store = store.lock();
        store.to_pcap([1, 3].iter().filter_map(|n| store.get(*n)))
    };
    assert_eq!(out, expected);
}

#[test]
fn an_export_goes_in_blocks_and_can_be_stopped() {
    let store = store(2_500);
    let numbers: Vec<u64> = (1..=2_500).collect();
    let progress = Progress::default();
    let mut out = Vec::new();
    let csv = choice(ExportFormat::Csv);
    assert!(write(Lang::En, &store, &numbers, csv, &progress, &mut out).unwrap());
    assert_eq!(progress.done.load(Ordering::Relaxed), 2_500);
    assert_eq!(progress.fraction(), Some(1.0));
    assert_eq!(String::from_utf8(out).unwrap().lines().count(), 2_501);

    // packets dropped meanwhile are left out
    let (csv_text, _) = export(&store, &[2_499, 2_500, 2_501], csv);
    assert_eq!(csv_text.lines().count(), 3);

    let stopped = Progress::default();
    stopped.cancel.store(true, Ordering::Relaxed);
    let mut out = Vec::new();
    assert!(!write(Lang::En, &store, &numbers, csv, &stopped, &mut out).unwrap());
    // only the head
    assert_eq!(String::from_utf8(out).unwrap().lines().count(), 1);
}

#[test]
#[serial]
fn the_packets_of_an_export_follow_the_choice() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let engine = Engine::new(Conf::default(), runtime.handle().clone());
    let index = FilterIndex::default();
    let picked = Picked::of([2, 3]);
    assert!(numbers(Lang::En, &engine, &index, "", "", Which::All, &picked).is_none());

    engine.lock().packets = Some(store(6));
    let all = numbers(Lang::En, &engine, &index, "", "", Which::All, &picked);
    assert_eq!(all.unwrap(), [1, 2, 3, 4, 5, 6]);
    let shown = numbers(Lang::En, &engine, &index, "dns", "", Which::Shown, &picked);
    assert_eq!(shown.unwrap(), [1, 3, 5]);
    // without a filter all are shown
    let shown = numbers(Lang::En, &engine, &index, "", "", Which::Shown, &picked);
    assert_eq!(shown.unwrap().len(), 6);
    assert!(
        numbers(
            Lang::En,
            &engine,
            &index,
            "dns ==",
            "",
            Which::Shown,
            &picked
        )
        .is_none()
    );
    let chosen = numbers(Lang::En, &engine, &index, "dns", "", Which::Picked, &picked);
    assert_eq!(chosen.unwrap(), [2, 3]);

    // a range chosen with Shift takes what the list shows between the two packets
    let between =
        |display: &str, a, b| numbers_between(Lang::En, &engine, &index, display, "", a, b);
    assert_eq!(between("dns", 5, 2), [3, 5]);
    assert_eq!(between("", 2, 4), [2, 3, 4]);
    assert_eq!(between("", 5, 99), [5, 6]);
    // a filter that cannot be read shows nothing to choose
    assert!(between("dns ==", 1, 6).is_empty());
}

#[test]
fn the_file_name_carries_the_format() {
    let name = file_name(ExportFormat::Csv);
    assert!(
        name.starts_with("openpacketmon-") && name.ends_with(".csv"),
        "{name}"
    );
    assert!(file_name(ExportFormat::Text).ends_with(".txt"));
    assert!(file_name(ExportFormat::Pcap).ends_with(".pcap"));
}
