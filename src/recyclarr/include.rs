//! What one include file asks the guides for, read from the part of Recyclarr's YAML
//! the includes the plugin ships use.
//!
//! An include names guide quality profiles by `trash_id` under `quality_profiles`, each
//! with its `reset_unmatched_scores`, and custom format groups under
//! `custom_format_groups`: `add`, each by `trash_id` with what it `select`s and
//! `exclude`s, and `skip`. Anything else changes what Recyclarr syncs in a way this
//! reading does not follow, so it is refused by its line rather than passed over: an answer
//! that leaves part of the configuration out would be wrong.

/// One block of YAML as this reading holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    /// Nothing under a key.
    Empty,
    /// A plain value.
    Scalar(String),
    /// Keys in order.
    Map(Vec<Entry>),
    /// Items in order.
    List(Vec<Node>),
}

/// One key: the line it is on, its name and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    line: u64,
    key: String,
    held: Node,
}

/// What an include holds that this reading does not follow: the line it is on, or the key's
/// it stands under, and why, in words that repeat nothing the include holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unread {
    /// The line, the first being one.
    pub line: u64,
    /// Why it is not read.
    pub why: &'static str,
}

impl Unread {
    /// The key on `line` means nothing this reading follows.
    const fn key(line: u64) -> Self {
        Self {
            line,
            why: "this key is not read",
        }
    }

    /// What stands on `line` is not YAML this reading follows.
    const fn line(line: u64) -> Self {
        Self {
            line,
            why: "this line is not read",
        }
    }
}

/// One line that carries something: its number, its indent and its text, comment gone.
#[derive(Debug, Clone, Copy)]
struct Line<'a> {
    number: u64,
    indent: usize,
    text: &'a str,
}

/// A custom format group the include adds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Added {
    /// The group's `trash_id`.
    pub trash_id: String,
    /// The optional custom formats it turns on, by `trash_id`.
    pub select: Vec<String>,
    /// The default custom formats it turns off, by `trash_id`.
    pub exclude: Vec<String>,
}

/// What an include asks the guides for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Include {
    /// Each guide quality profile, by `trash_id`.
    pub profiles: Vec<String>,
    /// Each custom format group added.
    pub added: Vec<Added>,
    /// Each default custom format group skipped, by `trash_id`.
    pub skipped: Vec<String>,
}

/// What `text`, an include file, asks the guides for.
///
/// # Errors
///
/// The first line of it that this reading does not follow, and why.
pub fn read(text: &str) -> Result<Include, Unread> {
    let lines = lines(text);
    let mut at = 0;
    let top = entries(
        block(&lines, &mut at, 0)?,
        1,
        "an include that is not a map is not read",
    )?;
    if let Some(left) = lines.get(at) {
        return Err(Unread::line(left.number));
    }
    let mut include = Include::default();
    for Entry { line, key, held } in top {
        match key.as_str() {
            "quality_definition" => {}
            "quality_profiles" => include.profiles = profiles(held, line)?,
            "custom_format_groups" => groups(held, line, &mut include)?,
            _ => return Err(Unread::key(line)),
        }
    }
    Ok(include)
}

/// Each guide quality profile `node`, under the key on `at`, names by `trash_id`.
fn profiles(node: Node, at: u64) -> Result<Vec<String>, Unread> {
    items(node, at, "quality_profiles is not a list")?
        .into_iter()
        .map(|item| {
            let mut trash_id = None;
            for Entry { line, key, held } in entries(item, at, "a quality profile is not a map")? {
                match key.as_str() {
                    "trash_id" => trash_id = Some(scalar(held, line, TRASH_ID)?),
                    "reset_unmatched_scores" => {}
                    _ => return Err(Unread::key(line)),
                }
            }
            trash_id.ok_or(Unread {
                line: at,
                why: "a quality profile without a trash_id is not read",
            })
        })
        .collect()
}

/// The groups `node`, under the key on `at`, adds and skips, into `include`.
fn groups(node: Node, at: u64, include: &mut Include) -> Result<(), Unread> {
    for Entry { line, key, held } in entries(node, at, "custom_format_groups is not a map")? {
        match key.as_str() {
            "add" => {
                include.added = items(held, line, "add is not a list")?
                    .into_iter()
                    .map(|item| added(item, line))
                    .collect::<Result<_, _>>()?;
            }
            "skip" => include.skipped = scalars(held, line, "skip is not a list of plain values")?,
            _ => return Err(Unread::key(line)),
        }
    }
    Ok(())
}

/// Why a `trash_id` is not read.
const TRASH_ID: &str = "trash_id is not a plain value";

/// One group `item`, under the key on `at`, adds.
fn added(item: Node, at: u64) -> Result<Added, Unread> {
    let mut group = Added::default();
    for Entry { line, key, held } in entries(item, at, "a custom format group is not a map")? {
        match key.as_str() {
            "trash_id" => group.trash_id = scalar(held, line, TRASH_ID)?,
            "select" => {
                group.select = scalars(held, line, "select is not a list of plain values")?;
            }
            "exclude" => {
                group.exclude = scalars(held, line, "exclude is not a list of plain values")?;
            }
            _ => return Err(Unread::key(line)),
        }
    }
    if group.trash_id.is_empty() {
        return Err(Unread {
            line: at,
            why: "a custom format group without a trash_id is not read",
        });
    }
    Ok(group)
}

/// The items of `node`, a list or nothing, under the key on `line`; `why` where it is another.
fn items(node: Node, line: u64, why: &'static str) -> Result<Vec<Node>, Unread> {
    match node {
        Node::Empty => Ok(Vec::new()),
        Node::List(items) => Ok(items),
        _ => Err(Unread { line, why }),
    }
}

/// The entries of `node`, a map or nothing, under the key on `line`; `why` where it is another.
fn entries(node: Node, line: u64, why: &'static str) -> Result<Vec<Entry>, Unread> {
    match node {
        Node::Empty => Ok(Vec::new()),
        Node::Map(entries) => Ok(entries),
        _ => Err(Unread { line, why }),
    }
}

/// The plain value of `node`, under the key on `line`; `why` where it is another.
fn scalar(node: Node, line: u64, why: &'static str) -> Result<String, Unread> {
    match node {
        Node::Scalar(value) => Ok(value),
        _ => Err(Unread { line, why }),
    }
}

/// The plain values listed under the key on `line`; `why` where it holds anything else.
fn scalars(node: Node, line: u64, why: &'static str) -> Result<Vec<String>, Unread> {
    items(node, line, why)?
        .into_iter()
        .map(|item| scalar(item, line, why))
        .collect()
}

/// Every line of `text` that carries something, its comment and trailing space gone.
fn lines(text: &str) -> Vec<Line<'_>> {
    (1..)
        .zip(text.lines())
        .filter_map(|(number, line)| {
            let body = line.trim_start();
            let indent = line.len() - body.len();
            let body = if body.starts_with('#') {
                ""
            } else {
                body.find(" #")
                    .map_or(body, |at| body.get(..at).unwrap_or(body))
            };
            let body = body.trim_end();
            (!body.is_empty()).then_some(Line {
                number,
                indent,
                text: body,
            })
        })
        .collect()
}

/// The text after a list item's dash, where `text` is a list item.
fn item(text: &str) -> Option<&str> {
    if text == "-" {
        Some("")
    } else {
        text.strip_prefix("- ")
    }
}

/// The block of lines at `indent` from `at` on: a list where the first is an item,
/// otherwise a map.
fn block(lines: &[Line<'_>], at: &mut usize, indent: usize) -> Result<Node, Unread> {
    match lines.get(*at) {
        None => Ok(Node::Empty),
        Some(line) if line.indent != indent => Err(Unread::line(line.number)),
        Some(line) if item(line.text).is_some() => list(lines, at, indent),
        Some(_) => map(lines, at, indent, None),
    }
}

/// The list items at `indent` from `at` on.
fn list(lines: &[Line<'_>], at: &mut usize, indent: usize) -> Result<Node, Unread> {
    let mut items = Vec::new();
    while let Some(line) = lines.get(*at).filter(|line| line.indent == indent) {
        let Some(rest) = item(line.text) else {
            break;
        };
        *at += 1;
        if rest.is_empty() {
            items.push(nested(lines, at, indent)?);
        } else if let Some(entry) = entry(rest, line.number)? {
            let column = indent + line.text.len() - rest.len();
            items.push(map(lines, at, column, Some((line.number, entry)))?);
        } else {
            items.push(Node::Scalar(plain(rest, line.number)?));
        }
    }
    Ok(Node::List(items))
}

/// The map entries at `indent` from `at` on, after `first` where an item's dash carried
/// it.
fn map(
    lines: &[Line<'_>],
    at: &mut usize,
    indent: usize,
    first: Option<(u64, (String, Option<String>))>,
) -> Result<Node, Unread> {
    let mut entries = Vec::new();
    let mut pending = first;
    loop {
        let (number, (key, value)) = if let Some(entry) = pending.take() {
            entry
        } else {
            let Some(line) = lines
                .get(*at)
                .filter(|line| line.indent == indent && item(line.text).is_none())
            else {
                break;
            };
            *at += 1;
            let entry = entry(line.text, line.number)?.ok_or(Unread::line(line.number))?;
            (line.number, entry)
        };
        let held = match value {
            Some(value) => Node::Scalar(value),
            None => under(lines, at, indent)?,
        };
        entries.push(Entry {
            line: number,
            key,
            held,
        });
    }
    Ok(Node::Map(entries))
}

/// What a key at `indent` holds on the lines after it: a deeper block, a list at the
/// same indent, or nothing.
fn under(lines: &[Line<'_>], at: &mut usize, indent: usize) -> Result<Node, Unread> {
    match lines.get(*at) {
        Some(next) if next.indent == indent && item(next.text).is_some() => list(lines, at, indent),
        _ => nested(lines, at, indent),
    }
}

/// The block deeper than `indent` from `at` on, or nothing where the next line is not
/// deeper.
fn nested(lines: &[Line<'_>], at: &mut usize, indent: usize) -> Result<Node, Unread> {
    match lines.get(*at) {
        Some(next) if next.indent > indent => block(lines, at, next.indent),
        _ => Ok(Node::Empty),
    }
}

/// The key of `text`, on `line`, and its value, none where it has none there; none at all
/// where `text` is not a key.
fn entry(text: &str, line: u64) -> Result<Option<(String, Option<String>)>, Unread> {
    if let Some(key) = text.strip_suffix(':') {
        return Ok(Some((key.trim().to_owned(), None)));
    }
    let Some((key, value)) = text.split_once(": ") else {
        return Ok(None);
    };
    Ok(Some((
        key.trim().to_owned(),
        Some(plain(value.trim(), line)?),
    )))
}

/// `value`, on `line`, as a plain scalar, its quotes gone; refused where it is anything YAML reads
/// otherwise.
fn plain(value: &str, line: u64) -> Result<String, Unread> {
    let unquoted = ['"', '\'']
        .into_iter()
        .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote));
    if let Some(unquoted) = unquoted {
        return Ok(unquoted.to_owned());
    }
    if value.starts_with(['[', '{', '&', '*', '!', '|', '>', '%', '@', '`']) {
        return Err(Unread {
            line,
            why: "this value is not read",
        });
    }
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests;
