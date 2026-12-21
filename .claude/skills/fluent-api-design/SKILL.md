---
name: fluent-api-design
description: Designs Rust APIs whose calls read as sentences, covering module paths, receivers, method names, readable arguments, chaining, builders, extension traits, and typestate. Audits the names involved and proposes renames. Use when implementing, adding, changing, moving, or reviewing a function, method, type, or module, even when the task does not mention naming.
---

# Fluent API design in Rust

A call is fluent when it reads as a phrase in the problem's words. Chaining is one tool for that, not the goal.

## Workflow

1. Write each new call, with its `use` lines, as you want to read it.
2. Run the `data-model-audit` skill on the types those calls touch, so the names are chosen for the right shapes.
3. Run the name audit on the items those calls touch, before writing any signature, even when the task says nothing
   about names.
4. Write the signatures that make the calls compile. Keep the calls to public items as doc examples.
5. Open your reply with the audit table, before you describe the code.

## Name audit

Do not take a name as given because it already exists, is scaffolded, or appears in the task. A reply without the audit
result is incomplete.

1. List the items whose name or signature you add or change, this crate's items that your code calls, and the other
   items in their `impl` blocks. Include parameters. Leave out items from other crates and methods a trait requires.
2. Write each one as its caller writes it, such as `users.get_user_by_id(id)`. Judge a parameter as it reads in the
   signature.
3. Run every test below against each one, and note which it fails.
4. For each failure, write a call that passes every test. Keep a failing name only when a Rust convention requires it,
   and name the convention.
5. Report each failure in the table, and list the rest on one line.

A name fails when any of these holds:

- It is a word that fits anything: `Manager`, `Helper`, `Util`, `Common`, `Data`, `Info`, `process`, `handle`, `do_`.
- It repeats the module, the receiver, or the argument type.
- The call does not read as a phrase with the receiver doing the verb.
- The body overwrites, deletes, changes something, or does I/O, and the name does not say so.
- The call does not suggest what comes back, such as a unit or a count.
- A neighbor uses a different word for the same thing, or this word for a different thing.
- It says how the work is done instead of what the caller gets.
- It returns `bool` and does not read as a yes-or-no question.
- Its call passes a bare `bool`, number, or `None` whose role the call does not show.

| Element | Call now | Fails because | Rename to |
|---|---|---|---|
| `UserManager` | `UserManager::new(db)` | "Manager" fits anything | `Users` |
| `get_user_by_id` | `users.get_user_by_id(id)` | Repeats the receiver | `get(id)`, the standard word for a keyed lookup |
| `expired` | `session.expired()` | Returns `bool` but reads as a list | `is_expired()` |
| `delete_all` | `users.delete_all()` | Its neighbor says `remove` | `clear()`, the standard word |

No test fails: `insert`, `remove`, `UserId`.

Use the better name directly for items you are creating. For items that already exist, list the call sites, say whether
the item is public, and rename only when the user agrees.

## The path is part of the phrase

```rust
// Avoid: "config" is said three times
let config = config::ConfigLoader::load_config(path)?;

// Write
let config = Config::load(path)?;
```

Import a type by name and a free function through its module, so the call keeps its context. A generic type name such as
`Error` or `Result` also goes through its module.

```rust
use std::{collections::HashMap, fs, io};

let mut seen = HashMap::new(); // not collections::HashMap::new()
let text = fs::read_to_string(path)?; // not read_to_string(path)
fn save(path: &Path) -> io::Result<()> // not a bare Result
```

Name items for how they read behind that path: `json::parse`, not `json::parse_json`.

## The receiver is the subject

```rust
// Avoid
publish_article(&mut feed, article);
if check_permission(&user, &document, Action::Edit) {}

// Write
feed.publish(article);
if user.can_edit(&document) {}
```

## The name and the argument finish the sentence

A preposition tells the reader what the argument is: `starts_with`, `copy_from_slice`, `split_at`. When two arguments
share a type, so neither their types nor one preposition tells them apart, let a second call name one:

```rust
// Avoid: which path is overwritten?
copy_file(&draft, &published)?;

// Write
copy(&draft).to(&published)?;
```

```rust
#[must_use = "nothing is copied until `to` is called"]
pub struct PendingCopy<'a> {
    source: &'a Path,
}

pub fn copy(source: &Path) -> PendingCopy<'_> {
    PendingCopy { source }
}

impl PendingCopy<'_> {
    pub fn to(self, destination: &Path) -> io::Result<u64> {
        fs::copy(self.source, destination)
    }
}
```

`account.send_to(&recipient, amount)` needs no second step, because the types already differ.

## Arguments read as words

```rust
// Avoid
server.listen(8080, true, 30);

// Write
server.listen(Port(8080), Tls::Required, IdleTimeout(Duration::from_secs(30)));
```

Take the forms callers already hold, so the phrase is not broken by `.to_string()` or `&vec[..]`:

```rust
pub fn tag(mut self, name: impl Into<String>) -> Self // .tag("urgent")
pub fn attach(mut self, path: impl AsRef<Path>) -> Self // .attach("report.pdf")
pub fn cc(mut self, people: impl IntoIterator<Item = Address>) -> Self // .cc(team)
```

## Chaining

Chain when each step returns the subject of the next.

```rust
let response = client
    .get(url)
    .header("accept", "application/json")
    .timeout(Duration::from_secs(5))
    .send()?;
```

- The last call is the verb that does the work (`send`, `save`, `spawn`). Earlier steps only describe it.
- A step that can be invalid records the problem and the last call returns it, so `?` appears once.
- Pick the receiver by how callers hold the value:

```rust
// `self`: the finished chain can be bound. Mark the type #[must_use], so a dropped chain warns.
let request = client.get(url).timeout(limit);

// `&mut self`: steps work in an `if` or a loop without reassigning.
let mut command = Command::new("ls");
if long {
    command.arg("-l");
}
// But `let command = Command::new("ls").arg("-l");` fails to compile once `command` is used:
// the chain returns a reference to a temporary.
```

## Words for types you do not own

```rust
pub trait Seconds {
    fn seconds(self) -> Duration;
}

impl Seconds for u64 {
    fn seconds(self) -> Duration {
        Duration::from_secs(self)
    }
}

// client.timeout(30.seconds())
```

Callers must import the trait, so add one only when the phrase appears at three or more call sites.

## Order the words with types

When one step must come before another, give each stage its own type. The wrong order then has no such method.

```rust
let email = Email::to(recipient).subject("Invoice").body(text);
```

```rust
impl Email {
    pub fn to(recipient: Address) -> Addressed { Addressed { recipient } }
}

impl Addressed {
    pub fn subject(self, subject: impl Into<String>) -> Titled {
        Titled { recipient: self.recipient, subject: subject.into() }
    }
}

impl Titled {
    pub fn body(self, body: impl Into<String>) -> Email {
        Email { recipient: self.recipient, subject: self.subject, body: body.into() }
    }
}
```

Use this only when the order is required. Optional steps in any order belong on one builder type.

## Where fluency goes wrong

- Filler methods that only join words, such as `.and()` or `.then_please()`.
- A chain that reaches through internals, `order.customer().address().city()`. Add `order.shipping_city()`.
- A familiar name replaced by a prettier one. Keep `new`, `len`, `iter`, `as_`, `to_`, and `into_`. Use `get` and
  `get_mut` for keyed or indexed lookup, never as a getter prefix.
