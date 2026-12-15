//! The export of kept packets as PCAP, CSV or text, and the packets chosen in the list for it.
//! The file is written in blocks: the packet store is locked only while a block is read, so a
//! running capture goes on, and an export can be stopped between two blocks.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::config::export::{CsvSeparator, ExportConf, ExportFormat};
use crate::engine::Engine;
use crate::engine::packets::{SharedPacketStore, pcap_record};
use crate::view::filter_index::FilterIndex;
use crate::view::i18n::Lang;
use crate::view::packets::{
    PacketRow, Selection, dump_text, for_rows, found_by_form, frame_layer, hex_dump, layers_text,
};

/// Packets read from the store at once
const BLOCK: usize = 1_000;

/// Packets chosen in the list, as ranges of their numbers: the positions in the list move with
/// the filters and when the store drops its oldest packets, the numbers stay
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Picked {
    /// First and last number of each range, the ranges apart from each other
    ranges: BTreeMap<u64, u64>,
    count: u64,
}

impl Picked {
    /// The packets with these numbers, in any order
    pub fn of(numbers: impl IntoIterator<Item = u64>) -> Self {
        let mut picked = Self::default();
        for n in numbers {
            picked.insert(n);
        }
        picked
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn len(&self) -> u64 {
        self.count
    }

    pub fn contains(&self, n: u64) -> bool {
        self.ranges
            .range(..=n)
            .next_back()
            .is_some_and(|(_, last)| *last >= n)
    }

    pub fn insert(&mut self, n: u64) {
        if self.contains(n) {
            return;
        }
        let (mut first, mut last) = (n, n);
        if let Some((&start, &end)) = self.ranges.range(..n).next_back()
            && end.checked_add(1) == Some(n)
        {
            first = start;
        }
        if let Some(end) = n.checked_add(1).and_then(|next| self.ranges.remove(&next)) {
            last = end;
        }
        self.ranges.insert(first, last);
        self.count += 1;
    }

    pub fn remove(&mut self, n: u64) {
        let Some((&first, &last)) = self.ranges.range(..=n).next_back() else {
            return;
        };
        if last < n {
            return;
        }
        self.ranges.remove(&first);
        if first < n {
            self.ranges.insert(first, n - 1);
        }
        if n < last {
            self.ranges.insert(n + 1, last);
        }
        self.count -= 1;
    }

    /// Takes a packet in, or out if it is in
    pub fn toggle(&mut self, n: u64) {
        if self.contains(n) {
            self.remove(n);
        } else {
            self.insert(n);
        }
    }

    /// The numbers, smallest first
    pub fn numbers(&self) -> impl Iterator<Item = u64> + '_ {
        self.ranges.iter().flat_map(|(first, last)| *first..=*last)
    }
}

/// Which packets an export takes
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    /// All packets kept
    All,
    /// Those the filters of the list show
    Shown,
    /// Those chosen in the list (or the packet of the packet page)
    Picked,
}

/// How far an export is, and the wish to stop it; shared with the window
#[derive(Default, Debug)]
pub struct Progress {
    pub done: AtomicU64,
    pub total: AtomicU64,
    pub cancel: AtomicBool,
}

impl Progress {
    /// Done in parts of one, `None` before the packets are counted
    pub fn fraction(&self) -> Option<f32> {
        let total = self.total.load(Ordering::Relaxed);
        #[allow(clippy::cast_precision_loss)]
        (total > 0).then(|| self.done.load(Ordering::Relaxed) as f32 / total as f32)
    }
}

/// The numbers of the packets to export, oldest first; `None` without a packet store or with a
/// filter that cannot be read
pub fn numbers(
    t: Lang,
    engine: &Engine,
    index: &FilterIndex,
    display: &str,
    connections: &str,
    which: Which,
    picked: &Picked,
) -> Option<Vec<u64>> {
    let (store, selection) = {
        let engine = engine.lock();
        let selection =
            (which == Which::Shown).then(|| Selection::read(t, &engine, display, connections));
        (engine.packets.clone()?, selection)
    };
    let all = || store.lock().iter().map(|p| p.number).collect::<Vec<_>>();
    Some(match which {
        Which::All => all(),
        Which::Shown => selection?.ok()?.numbers(index, &store).unwrap_or_else(all),
        Which::Picked => picked.numbers().collect(),
    })
}

/// The numbers of the packets the filters of the list show from packet `a` to packet `b` (either
/// way round), for choosing a range with Shift
pub fn numbers_between(
    t: Lang,
    engine: &Engine,
    index: &FilterIndex,
    display: &str,
    connections: &str,
    a: u64,
    b: u64,
) -> Vec<u64> {
    let (from, to) = (a.min(b), a.max(b));
    let between = |numbers: Vec<u64>| {
        numbers
            .into_iter()
            .filter(|n| (from..=to).contains(n))
            .collect()
    };
    let (store, selection) = {
        let engine = engine.lock();
        let Some(store) = engine.packets.clone() else {
            return Vec::new();
        };
        (store, Selection::read(t, &engine, display, connections))
    };
    // a filter that cannot be read shows no packets
    let Ok(selection) = selection else {
        return Vec::new();
    };
    if let Some(numbers) = selection.numbers(index, &store) {
        return between(numbers);
    }
    // without a filter the numbers in the store have no gaps
    let store = store.lock();
    let Some(first) = store.iter().next().map(|p| p.number) else {
        return Vec::new();
    };
    (from.max(first)..=to)
        .filter(|n| store.get(*n).is_some())
        .collect()
}

/// The name of the file of an export, with the time of the export
pub fn file_name(format: ExportFormat) -> String {
    #[allow(clippy::cast_possible_wrap)]
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let (y, mo, d, h, mi, s) = crate::view::format::civil_utc(now);
    format!(
        "openpacketmon-{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}.{}",
        extension(format)
    )
}

pub fn extension(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Pcap => "pcap",
        ExportFormat::Csv => "csv",
        ExportFormat::Text => "txt",
    }
}

/// Writes these packets (those dropped meanwhile are left out); `Ok(false)` when it was stopped
pub fn write(
    t: Lang,
    store: &SharedPacketStore,
    numbers: &[u64],
    choice: ExportConf,
    progress: &Progress,
    out: &mut impl Write,
) -> io::Result<bool> {
    progress
        .total
        .store(numbers.len() as u64, Ordering::Relaxed);
    progress.done.store(0, Ordering::Relaxed);
    let heads = heads(t);
    match choice.format {
        ExportFormat::Pcap => out.write_all(&store.lock().pcap_header())?,
        ExportFormat::Csv => {
            if choice.separator == CsvSeparator::Semicolon {
                // spreadsheets that take the semicolon read a file without it in their own code page
                out.write_all("\u{feff}".as_bytes())?;
            }
            let sep = separator(choice.separator);
            let line: Vec<String> = heads.iter().map(|h| csv_cell(h, false)).collect();
            write!(out, "{}\r\n", line.join(sep))?;
        }
        ExportFormat::Text if !choice.layers && !choice.bytes => {
            writeln!(out, "{}", text_line(&heads))?;
        }
        ExportFormat::Text => {}
    }
    for block in numbers.chunks(BLOCK) {
        if progress.cancel.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let mut buf = Vec::new();
        match choice.format {
            ExportFormat::Pcap => {
                let store = store.lock();
                for p in block.iter().filter_map(|n| store.get(*n)) {
                    pcap_record(p, &mut buf);
                }
            }
            ExportFormat::Csv => {
                let sep = separator(choice.separator);
                for_rows(store, block, |row, _, _, _, _| {
                    buf.extend_from_slice(csv_line(&row, sep).as_bytes());
                });
            }
            ExportFormat::Text => {
                for_rows(store, block, |row, store, packet, d, note| {
                    let mut text = String::new();
                    let details = choice.layers || choice.bytes;
                    if details {
                        text.push_str(&text_line(&heads));
                        text.push('\n');
                    }
                    text.push_str(&text_line(&row_texts(&row)));
                    text.push('\n');
                    if choice.layers {
                        if let Some(note) = note {
                            found_by_form(t, note, d);
                        }
                        let mut layers = vec![frame_layer(store, packet)];
                        layers.append(&mut d.layers);
                        text.push('\n');
                        text.push_str(&layers_text(&layers));
                        text.push('\n');
                    }
                    if choice.bytes {
                        text.push('\n');
                        text.push_str(&dump_text(&hex_dump(&packet.data)));
                        text.push('\n');
                    }
                    if details {
                        text.push('\n');
                    }
                    buf.extend_from_slice(plain(&text).as_bytes());
                });
            }
        }
        out.write_all(&buf)?;
        progress
            .done
            .fetch_add(block.len() as u64, Ordering::Relaxed);
    }
    out.flush()?;
    Ok(true)
}

/// The heads of the columns, as in the list
fn heads(t: Lang) -> [String; 7] {
    [
        t.get("packet-number"),
        t.get("packet-time"),
        t.get("conn-source"),
        t.get("conn-destination"),
        t.get("conn-protocol"),
        t.get("packet-length"),
        t.get("packet-info"),
    ]
}

fn row_texts(row: &PacketRow) -> [String; 7] {
    [
        row.number.to_string(),
        row.time.clone(),
        row.src.clone(),
        row.dst.clone(),
        row.protocol.to_owned(),
        row.length.to_string(),
        row.info.clone(),
    ]
}

fn separator(separator: CsvSeparator) -> &'static str {
    match separator {
        CsvSeparator::Comma => ",",
        CsvSeparator::Semicolon => ";",
    }
}

/// A row as a line of CSV; source, destination, protocol and info come from the network
fn csv_line(row: &PacketRow, sep: &str) -> String {
    let cells: Vec<String> = row_texts(row)
        .iter()
        .enumerate()
        .map(|(i, text)| csv_cell(text, (2..=4).contains(&i) || i == 6))
        .collect();
    format!("{}\r\n", cells.join(sep))
}

/// A field of CSV (RFC 4180), always in quotes. Control characters become ".", so a field is one
/// line. A field from the network that starts like a formula gets a `'` before it: a spreadsheet
/// would otherwise run it (CSV injection)
fn csv_cell(text: &str, from_network: bool) -> String {
    let mut cell: String = text
        .chars()
        .map(|c| if c.is_control() { '.' } else { c })
        .collect();
    if from_network && cell.starts_with(['=', '+', '-', '@']) {
        cell.insert(0, '\'');
    }
    format!("\"{}\"", cell.replace('"', "\"\""))
}

/// A row of the text: the columns at fixed widths, longer texts push the rest along
fn text_line(cells: &[String; 7]) -> String {
    format!(
        "{:>7} {:>13} {:<22} {:<22} {:<9} {:>6} {}",
        cells[0], cells[1], cells[2], cells[3], cells[4], cells[5], cells[6]
    )
    .trim_end()
    .to_owned()
}

/// Text from the network without control characters (they could act in a terminal), lines kept
fn plain(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() && c != '\n' { '.' } else { c })
        .collect()
}

#[cfg(test)]
mod tests;
