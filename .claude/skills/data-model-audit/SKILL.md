---
name: data-model-audit
description: Audits how Rust types represent domain values before names are chosen. Finds one concept held as a newtype in one place and a primitive in another, one rule validated in several functions instead of one type, a parser that keeps text a later step parses again, a parameter that lets a function reach a value it must not use, an error that carries the wrong value, a method choice the types do not enforce, a bool and Option pair that should be an enum, a number without a unit, a sentinel value, a way around a constructor, and a rule across fields that public fields can break. Use when adding, changing, or reviewing a struct's fields, a newtype, an enum, a parser or constructor, or an error enum, before auditing their names, and when the user has rejected two names for one item. Not for database schemas, wire formats, or edits confined to function bodies.
---

# Data model audit in Rust

A name is hard to find when the thing it names is the wrong shape. Audit the representation first, then the names.

## Scope

Audit the types that hold domain values. Leave out:

- raw input before it is parsed, and the error that rejects it, which must hold the raw text;
- serialization and FFI types whose shape a format or another language fixes;
- signatures a trait requires.

## Workflow

1. List each concept the change touches, such as "an email address", "an amount of money", or "a version".
2. Search the whole crate, not only the change, for each concept: its type name and its words, such as `email`. List
   every field, parameter, return type, and error payload that holds it, with its type.
3. List each struct, function, and method the change adds or alters. These are the items.
4. Run every check below against the concepts and items, and note which checks fail.
5. For each failure, write the representation that passes, as an avoid and write pair.
6. Run the checks again on the representation you propose. A new newtype can itself sit beside a raw primitive.
7. Open your reply with the audit table, before any name audit or code.

**Hard stop:** when the user has rejected two names for one item, stop renaming. Run this audit on that item and the
values around it before proposing a third name.

## Checks

### 1. One concept, mixed representations

The same concept is a newtype in some places and a primitive in others.

```rust
// Avoid: two of the four email fields are validated, two are bare strings
pub struct Invite { to: EmailAddress, cc: Vec<EmailAddress> }
pub struct Account { email: String, recovery_email: Option<String> }

// Write
pub struct Account { email: EmailAddress, recovery_email: Option<EmailAddress> }
```

A newtype needs a reason: a rule its constructor enforces, or two values of one type that a caller could swap.
Matching the neighbors is not a reason by itself.

A role newtype prevents a swap only when each value is created already in its role, for example read from one
configuration key or from the current directory. Put the shared rule in one inner type and wrap it once per role:

```rust
struct AbsoluteDir(PathBuf);          // the rule "absolute" is enforced once, here
pub struct ConfigDir(AbsoluteDir);    // built only from the configuration file's location
pub struct WorkingDir(AbsoluteDir);   // built only from the current directory
```

When the role exists only for one call, such as the source and destination of a copy, name the roles in the call
instead: `copy(&draft).to(&published)`.

### 2. One rule validated in several functions

The same rule on the same concept is written in several functions instead of once in a type.

```rust
// Avoid: two copies of one rule that can drift apart
fn charge(amount: i64) -> Result<(), Error> { if amount <= 0 { return Err(Error::NotPositive) } /* ... */ }
fn refund(amount: i64) -> Result<(), Error> { if amount <= 0 { return Err(Error::NotPositive) } /* ... */ }

// Write: the constructor holds the rule, and the field is private so nothing else builds one
#[derive(Deserialize)]
#[serde(try_from = "i64")]
pub struct PositiveAmount(i64);

impl TryFrom<i64> for PositiveAmount {
    type Error = NotPositive;
    fn try_from(amount: i64) -> Result<Self, NotPositive> { /* ... */ }
}

fn charge(amount: PositiveAmount) -> Result<(), Error> { /* ... */ }
fn refund(amount: PositiveAmount) -> Result<(), Error> { /* ... */ }
```

This check passes when:

- the same predicate applies to two different concepts, such as `> 0` on an amount and on a retry count;
- the program validates again a value read from storage that another program can write, because a type only
  protects values this program builds.

### 3. A parser that keeps text a later step parses again

```rust
// Avoid: every reader splits the string again
pub struct Version(String);
impl Version {
    pub fn major(&self) -> u32 { self.0.split('.').next().unwrap().parse().unwrap() }
}

// Write: keep the parts the parser found
pub struct Version { major: u32, minor: u32, patch: u32 }
```

A validated `String` newtype passes when no later step reads its parts. When messages need the input exactly as
written, keep the text beside the parsed parts. The value must be immutable and built in one place, so the two
cannot disagree.

### 4. A parameter that reaches a value the function must not use

A parameter grants access to a value the function must not depend on: a base directory, a clock, a database handle,
or a credential. A parameter that is not used at all is already a compiler warning; this check is about values
reachable through a struct.

```rust
// Avoid: pricing can read the clock and the database through the service
fn price(order: &Order, service: &Service) -> Cents

// Write: the signature names what pricing depends on
fn price(order: &Order, rates: &RateTable) -> Cents
```

When a struct bundles dependencies that each method uses one of, move each method onto the part it uses:
`orders.save(&order)`, not `service.save_order(&order)`.

### 5. An error that carries the wrong value

The error reports the input, but the fault lies with another value.

```rust
// Avoid: the amount is reported, but the missing exchange rate was the fault
#[error("cannot convert `{0}`")]
Unconvertible(String),

// Write: carry the value at fault, and the input when the user needs it to find the entry
#[error("no exchange rate for {currency} to convert `{amount}`")]
MissingRate { amount: String, currency: Currency },
```

An error about a value that is not the input often means that value has no type. Once its constructor enforces the
rule, the failure moves to where the value is built, and this variant disappears.

### 6. A method choice the types do not enforce

Two functions differ only in which base they use, and passing a value to the wrong one compiles.

```rust
// Avoid: either text can go to either function
fn resolve_setting(text: &Text, base: &ConfigDir) -> Dir
fn resolve_argument(text: &Text, base: &WorkingDir) -> Dir

// Write: the origin is a type from the moment the text is parsed, so each value has one resolve
impl Setting  { pub fn resolve(&self, base: &ConfigDir) -> Dir { /* ... */ } }
impl Argument { pub fn resolve(&self, base: &WorkingDir) -> Dir { /* ... */ } }
```

Typing the bases alone stops a wrong base for a given function. Typing the origin also stops a wrong function for a
given value.

### 7. A bool and an Option that together encode a state

```rust
// Avoid: `shipped: false` with `shipped_at: Some(..)` can be built
pub struct Order { shipped: bool, shipped_at: Option<Timestamp> }

// Write
pub enum Shipment { Pending, Shipped { at: Timestamp } }
```

### 8. A number without a unit

```rust
// Avoid
pub struct Policy { timeout_ms: u64, created: i64, fee: f64 }

// Write
pub struct Policy { timeout: Duration, created: Timestamp, fee: Cents }
```

### 9. A sentinel value, or one absence with two meanings

```rust
// Avoid: -1 means unlimited, and None means both "not set" and "disabled"
pub struct Quota { max: i32, warn_at: Option<u32> }

// Write
pub enum Limit { Unlimited, Max(NonZeroU32) }
pub enum Warning { Unset, Disabled, At(NonZeroU32) }
```

### 10. A way around the constructor

A type whose constructor enforces a rule can also be built another way.

```rust
// Avoid: a public field, Deserialize, and Default each skip the validation in `new`
#[derive(Deserialize, Default)]
pub struct Port(pub u16);

// Write
#[derive(Deserialize)]
#[serde(try_from = "u16")]
pub struct Port(u16);   // no Default: 0 is not a valid port
```

### 11. A rule across fields that public fields can break

```rust
// Avoid: `start > end` can be written, and `total` can disagree with `items`
pub struct Span { pub start: u32, pub end: u32 }
pub struct Cart { pub items: Vec<Item>, pub total: Cents }

// Write: private fields and a checked constructor, or compute the derived value
pub struct Span { start: u32, end: u32 }   // Span::new(start, end) -> Result<Span, Inverted>
impl Cart { pub fn total(&self) -> Cents { /* ... */ } }
```

## Report

| Concept or item | Where it appears now | Check it fails | Representation that passes |
|---|---|---|---|
| email address | `Invite.to: EmailAddress`, `Account.email: String` | 1, mixed representations | `Account.email: EmailAddress` |
| amount | `charge(i64)`, `refund(i64)` | 2, one rule validated in several functions | `PositiveAmount` with `TryFrom<i64>` |
| `Order` | `shipped: bool`, `shipped_at: Option<Timestamp>` | 7, bool and Option encode a state | `Shipment` |

No check fails: `UserId`, `Timestamp`.

For a type that already exists, list its call sites, say whether it is public, and change it only when the user
agrees.
