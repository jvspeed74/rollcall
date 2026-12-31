//! The [`Host`] that calls Windows: the only code in Rollcall that uses `unsafe`.
//!
//! Pointers that Windows stores inside the buffer passed to `GetAdaptersAddresses` are treated as
//! carrying the provenance of that buffer, which was exposed to Windows by passing it. No such
//! pointer is followed unless [`Region::holds`] shows that it lies inside that buffer.
#![expect(unsafe_code, reason = "this module calls the Windows functions")]

use std::mem::{align_of, offset_of, size_of};
use std::net::Ipv4Addr;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_SUCCESS};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    ConvertInterfaceLuidToGuid, DNS_INTERFACE_SETTINGS, DNS_INTERFACE_SETTINGS_VERSION1,
    FreeInterfaceDnsSettings, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
    GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, GetInterfaceDnsSettings,
    IP_ADAPTER_ADDRESSES_LH, IP_ADAPTER_DNS_SUFFIX, IP_ADAPTER_UNICAST_ADDRESS_LH,
};
use windows_sys::Win32::NetworkManagement::Ndis::{IfOperStatusUp, NET_LUID_LH};
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, AF_UNSPEC, SOCKADDR, SOCKADDR_IN, SOCKET_ADDRESS,
};
use windows_sys::core::GUID;

use crate::host::{self, CallError, Host, ListedAdapter, UnicastAddress};

const _: () = assert!(host::IF_OPER_STATUS_UP == IfOperStatusUp);
const _: () = assert!(host::ERROR_NO_DATA == windows_sys::Win32::Foundation::ERROR_NO_DATA);

// The buffer is a `Vec<u64>`. These assertions tie its start alignment to what the bindings
// declare for the structures that Windows places in it.
const _: () = assert!(align_of::<IP_ADAPTER_ADDRESSES_LH>() <= align_of::<u64>());
const _: () = assert!(align_of::<IP_ADAPTER_UNICAST_ADDRESS_LH>() <= align_of::<u64>());
const _: () = assert!(align_of::<IP_ADAPTER_DNS_SUFFIX>() <= align_of::<u64>());

/// The initial buffer size that Microsoft recommends for `GetAdaptersAddresses`, in bytes.
const WORKING_BUFFER_BYTES: usize = 15_000;

/// The most calls made to `GetAdaptersAddresses`; `ERROR_BUFFER_OVERFLOW` from the last is a
/// failure. The size it needs can grow between calls, when an adapter or address is added.
const MAX_ATTEMPTS: u32 = 3;

/// The most nodes read from one linked list. A longer list is a
/// [`CallError::UnreadableResult`], so a cyclic one cannot hang the inspection.
const MAX_NODES: usize = 4096;

/// The most UTF-16 code units, NUL included, read from a string that `GetInterfaceDnsSettings`
/// returns. It stops a runaway read, but does not make reading an unterminated string sound.
const MAX_DNS_STRING_UNITS: usize = 65_536;

/// The [`Host`] that calls the Windows functions its methods are named after.
pub(crate) struct SystemHost;

impl Host for SystemHost {
    type Luid = NET_LUID_LH;
    type Guid = GUID;

    fn get_adapters_addresses(&mut self) -> Result<Vec<ListedAdapter<NET_LUID_LH>>, CallError> {
        let buffer = AdapterBuffer::fetch()?;
        let region = buffer.region();
        let mut adapters = Vec::new();
        let mut node = buffer.first;
        while !node.is_null() {
            if adapters.len() == MAX_NODES {
                return Err(CallError::UnreadableResult);
            }
            let adapter = read_adapter(&region, node)?;
            node = adapter.Next.cast_const();
            adapters.push(ListedAdapter {
                luid: adapter.Luid,
                oper_status: adapter.OperStatus,
                friendly_name: read_terminated(&region, adapter.FriendlyName)?,
                description: read_terminated(&region, adapter.Description)?,
                dns_suffix: read_terminated(&region, adapter.DnsSuffix)?,
                suffix_list: read_suffix_list(&region, adapter.FirstDnsSuffix)?,
                unicast_addresses: read_unicast_addresses(&region, adapter.FirstUnicastAddress)?,
            });
        }
        Ok(adapters)
    }

    fn convert_interface_luid_to_guid(&mut self, luid: NET_LUID_LH) -> Result<GUID, CallError> {
        let mut guid = GUID::from_u128(0);
        // SAFETY: both pointers refer to live, aligned locals for the whole call. The function
        // reads `luid`, writes only `guid`, and keeps neither pointer after returning.
        let code = unsafe { ConvertInterfaceLuidToGuid(&raw const luid, &raw mut guid) };
        if code == ERROR_SUCCESS {
            Ok(guid)
        } else {
            Err(CallError::from_code(code))
        }
    }

    fn get_interface_dns_settings(&mut self, guid: GUID) -> Result<Option<Vec<u16>>, CallError> {
        let mut settings = DNS_INTERFACE_SETTINGS {
            Version: DNS_INTERFACE_SETTINGS_VERSION1,
            ..Default::default()
        };
        // SAFETY: `settings` is a live, aligned DNS_INTERFACE_SETTINGS whose `Version` is set and
        // whose `Flags` is 0, as the function requires; its pointer fields start null. The
        // function writes only into `settings` and allocates the strings that its fields then
        // point to. It keeps no pointer to `settings` after returning.
        let code = unsafe { GetInterfaceDnsSettings(guid, &raw mut settings) };
        if code != ERROR_SUCCESS {
            return Err(CallError::from_code(code));
        }
        DnsSettings(settings).search_list()
    }
}

/// Settings that `GetInterfaceDnsSettings` filled, freed with `FreeInterfaceDnsSettings` on drop.
struct DnsSettings(DNS_INTERFACE_SETTINGS);

impl DnsSettings {
    /// Returns a copy of the search list, or `None` if it is null.
    fn search_list(&self) -> Result<Option<Vec<u16>>, CallError> {
        let start = self.0.SearchList.cast_const();
        if start.is_null() {
            return Ok(None);
        }
        if !start.is_aligned() {
            return Err(CallError::UnreadableResult);
        }
        let mut units = Vec::new();
        let mut next = start;
        while units.len() < MAX_DNS_STRING_UNITS {
            // SAFETY: `GetInterfaceDnsSettings` succeeded, so the non-null `SearchList` points to
            // a NUL-terminated UTF-16 string that stays allocated until `drop` frees it, which
            // cannot happen while `self` is borrowed. `start` is aligned, and `next` advances one
            // unit at a time without passing the terminator, because the loop stops at the first
            // NUL. Every bit pattern is a valid `u16`.
            let unit = unsafe { next.read() };
            if unit == 0 {
                return Ok(Some(units));
            }
            units.push(unit);
            next = next.wrapping_add(1);
        }
        Err(CallError::UnreadableResult)
    }
}

impl Drop for DnsSettings {
    fn drop(&mut self) {
        // SAFETY: `self.0` was filled by a successful `GetInterfaceDnsSettings` and is freed only
        // here, once. No pointer read from it outlives `self`, because `search_list` copies the
        // string it reads.
        unsafe { FreeInterfaceDnsSettings(&raw mut self.0) };
    }
}

/// The byte range of the buffer that `GetAdaptersAddresses` filled.
struct Region {
    start: usize,
    end: usize,
}

impl Region {
    /// Returns `true` if `len` bytes at `p` lie inside the buffer and `p` is aligned for `T`.
    ///
    /// Compares addresses only, and never dereferences `p`.
    fn holds<T>(&self, p: *const T, len: usize) -> bool {
        let address = p.addr();
        address >= self.start
            && address.checked_add(len).is_some_and(|end| end <= self.end)
            && address.is_multiple_of(align_of::<T>())
    }
}

/// A buffer that a successful `GetAdaptersAddresses` filled.
///
/// `words` owns the only memory into which a pointer in the adapter list is followed. After the
/// call it is never indexed, written, or resized; it is only kept alive and asked for its length,
/// which does not create a reference to its elements.
struct AdapterBuffer {
    words: Vec<u64>,
    first: *const IP_ADAPTER_ADDRESSES_LH,
}

impl AdapterBuffer {
    /// Fills a buffer with the adapters of every address family.
    ///
    /// Calls `GetAdaptersAddresses` again with a larger buffer while it returns
    /// `ERROR_BUFFER_OVERFLOW`, up to [`MAX_ATTEMPTS`] calls in all. Each call allocates a zeroed
    /// buffer, at first [`WORKING_BUFFER_BYTES`] long.
    ///
    /// # Errors
    ///
    /// Returns [`CallError::Failed`] with `ERROR_BUFFER_OVERFLOW` if the last call still asked for
    /// more space, and with the returned code for any other failure.
    fn fetch() -> Result<Self, CallError> {
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        let mut request = WORKING_BUFFER_BYTES;
        for _ in 0..MAX_ATTEMPTS {
            let mut words = vec![0u64; request.div_ceil(size_of::<u64>())];
            let capacity = words.len() * size_of::<u64>();
            // Reporting a size smaller than the buffer is safe; reporting a larger one never is.
            let mut size = u32::try_from(capacity).unwrap_or(u32::MAX);
            let first = words.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
            // SAFETY: `first` is the start of the heap buffer of `words`: non-null, aligned for
            // `u64` (the assertions above show that no structure placed there needs more), and
            // `capacity` bytes long. `size` is at most `capacity`, so the function writes only
            // inside the buffer. `words` is neither used nor moved during the call. `Reserved` is
            // null, as the documentation requires. The call is synchronous and keeps no pointer.
            let code = unsafe {
                GetAdaptersAddresses(
                    u32::from(AF_UNSPEC),
                    flags,
                    ptr::null(),
                    first,
                    &raw mut size,
                )
            };
            match code {
                ERROR_SUCCESS => {
                    return Ok(Self {
                        words,
                        first: first.cast_const(),
                    });
                }
                ERROR_BUFFER_OVERFLOW => {
                    // A request that does not grow would retry without progress.
                    request = usize::try_from(size)
                        .unwrap_or(usize::MAX)
                        .max(capacity + 1);
                }
                other => return Err(CallError::from_code(other)),
            }
        }
        Err(CallError::from_code(ERROR_BUFFER_OVERFLOW))
    }

    fn region(&self) -> Region {
        let start = self.first.addr();
        Region {
            start,
            end: start + self.words.len() * size_of::<u64>(),
        }
    }
}

/// Copies the adapter at `p`, after checking that it lies in the buffer and that its `Length`
/// covers the fields up to `FirstDnsSuffix`, the last one read.
fn read_adapter(
    region: &Region,
    p: *const IP_ADAPTER_ADDRESSES_LH,
) -> Result<IP_ADAPTER_ADDRESSES_LH, CallError> {
    if !region.holds(p, size_of::<IP_ADAPTER_ADDRESSES_LH>()) {
        return Err(CallError::UnreadableResult);
    }
    // SAFETY: `holds` showed that `p` is aligned for IP_ADAPTER_ADDRESSES_LH and that all its
    // bytes lie in the live buffer, which is fully initialized (zeroed, then written by Windows).
    // Every field is an integer, an integer array, a raw pointer, or a struct or union of these,
    // so any initialized bytes form a valid value. Nothing writes the buffer meanwhile.
    let adapter = unsafe { p.read() };
    // SAFETY: both variants of this union are plain integers over the same 8 initialized bytes,
    // so reading the {Length, IfIndex} variant yields valid integers.
    let length = unsafe { adapter.Anonymous1.Anonymous.Length };
    let needed = offset_of!(IP_ADAPTER_ADDRESSES_LH, FirstDnsSuffix)
        + size_of::<*mut IP_ADAPTER_DNS_SUFFIX>();
    if usize::try_from(length).is_ok_and(|length| length >= needed) {
        Ok(adapter)
    } else {
        Err(CallError::UnreadableResult)
    }
}

/// Copies the NUL-terminated UTF-16 string at `p` from the buffer. A null `p` gives an empty text.
fn read_terminated(region: &Region, p: *const u16) -> Result<Vec<u16>, CallError> {
    let mut units = Vec::new();
    if p.is_null() {
        return Ok(units);
    }
    let mut next = p;
    loop {
        if !region.holds(next, size_of::<u16>()) {
            return Err(CallError::UnreadableResult);
        }
        // SAFETY: `holds` showed that `next` is aligned for `u16` and that its 2 bytes lie inside
        // the live, fully initialized buffer. Every bit pattern is a valid `u16`. Nothing writes
        // the buffer during the read.
        let unit = unsafe { next.read() };
        if unit == 0 {
            return Ok(units);
        }
        units.push(unit);
        next = next.wrapping_add(1);
    }
}

/// Copies the texts of the `FirstDnsSuffix` list that starts at `p`.
fn read_suffix_list(
    region: &Region,
    mut p: *const IP_ADAPTER_DNS_SUFFIX,
) -> Result<Vec<Vec<u16>>, CallError> {
    let mut suffixes = Vec::new();
    while !p.is_null() {
        if suffixes.len() == MAX_NODES || !region.holds(p, size_of::<IP_ADAPTER_DNS_SUFFIX>()) {
            return Err(CallError::UnreadableResult);
        }
        // SAFETY: `holds` showed that `p` is aligned for IP_ADAPTER_DNS_SUFFIX and that its bytes
        // lie in the live, fully initialized buffer. Its fields are a raw pointer and a
        // `[u16; 256]`, valid for any initialized bytes. Nothing writes the buffer meanwhile.
        let node = unsafe { p.read() };
        let length = node
            .String
            .iter()
            .position(|&unit| unit == 0)
            .ok_or(CallError::UnreadableResult)?;
        suffixes.push(node.String[..length].to_vec());
        p = node.Next.cast_const();
    }
    Ok(suffixes)
}

/// Copies the addresses of the unicast address list that starts at `p`.
fn read_unicast_addresses(
    region: &Region,
    mut p: *const IP_ADAPTER_UNICAST_ADDRESS_LH,
) -> Result<Vec<UnicastAddress>, CallError> {
    let needed = offset_of!(IP_ADAPTER_UNICAST_ADDRESS_LH, Address) + size_of::<SOCKET_ADDRESS>();
    let mut addresses = Vec::new();
    while !p.is_null() {
        if addresses.len() == MAX_NODES
            || !region.holds(p, size_of::<IP_ADAPTER_UNICAST_ADDRESS_LH>())
        {
            return Err(CallError::UnreadableResult);
        }
        // SAFETY: `holds` showed that `p` is aligned for IP_ADAPTER_UNICAST_ADDRESS_LH and that
        // all its bytes lie in the live, fully initialized buffer. Its fields are integers, `i32`
        // enumeration aliases, raw pointers, and structs and unions of these. Nothing writes the
        // buffer meanwhile.
        let node = unsafe { p.read() };
        // SAFETY: both variants of this union are plain integers over the same 8 initialized
        // bytes.
        let length = unsafe { node.Anonymous.Anonymous.Length };
        if !usize::try_from(length).is_ok_and(|length| length >= needed) {
            return Err(CallError::UnreadableResult);
        }
        addresses.push(read_unicast_address(region, &node.Address)?);
        p = node.Next.cast_const();
    }
    Ok(addresses)
}

fn read_unicast_address(
    region: &Region,
    address: &SOCKET_ADDRESS,
) -> Result<UnicastAddress, CallError> {
    let p = address.lpSockaddr.cast_const();
    if p.is_null() || !region.holds(p, size_of::<SOCKADDR>()) {
        return Err(CallError::UnreadableResult);
    }
    // SAFETY: `holds` showed 16 in-buffer, aligned, initialized bytes at `p`. SOCKADDR is a `u16`
    // and an `i8` array, valid for any bytes. Reading only the 16-byte SOCKADDR prefix of a
    // longer IPv6 address is in bounds by the same check.
    let family = unsafe { p.read() }.sa_family;
    if family != AF_INET {
        return Ok(UnicastAddress::Other { family });
    }
    #[expect(
        clippy::cast_ptr_alignment,
        reason = "`Region::holds` checks the alignment for `SOCKADDR_IN` before the read"
    )]
    let p = p.cast::<SOCKADDR_IN>();
    let long_enough = usize::try_from(address.iSockaddrLength)
        .is_ok_and(|length| length >= size_of::<SOCKADDR_IN>());
    if !long_enough || !region.holds(p, size_of::<SOCKADDR_IN>()) {
        return Err(CallError::UnreadableResult);
    }
    // SAFETY: Windows reports this address as AF_INET with at least `size_of::<SOCKADDR_IN>()`
    // bytes, and `holds` showed that they are in the buffer, aligned, and initialized. SOCKADDR_IN
    // holds only integers and an integer union.
    let ipv4 = unsafe { p.read() };
    // SAFETY: every variant of the IN_ADDR union is integers over the same 4 initialized bytes.
    let s_addr = unsafe { ipv4.sin_addr.S_un.S_addr };
    // `S_addr` is in network order, so its bytes in memory are the dotted octets in order.
    Ok(UnicastAddress::Ipv4(Ipv4Addr::from(s_addr.to_ne_bytes())))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::process::Command;

    use rollcall_detection::snapshot::{Inspection, OsText};

    use super::*;

    fn text(text: &OsText) -> String {
        format!("{:?}", String::from_utf16_lossy(text.units()))
    }

    fn region_of<T>(items: &[T]) -> Region {
        let start = items.as_ptr().addr();
        Region {
            start,
            end: start + size_of_val(items),
        }
    }

    #[test]
    fn holds_accepts_only_aligned_ranges_inside_the_region() {
        let region = Region {
            start: 0x1000,
            end: 0x1010,
        };
        for (address, len, expected) in [
            (0x1000, 16, true),
            (0x100E, 2, true),
            (0x0FFE, 2, false),
            (0x1010, 2, false),
            (0x100E, 4, false),
            (0x1001, 2, false),
            (0x1000, usize::MAX, false),
        ] {
            let p = ptr::without_provenance::<u16>(address);
            assert_eq!(region.holds(p, len), expected, "{address:#x} + {len}");
        }

        let aligned_for_u16_only = ptr::without_provenance::<u64>(0x1002);
        assert!(!region.holds(aligned_for_u16_only, 8));
    }

    #[test]
    fn read_terminated_rejects_text_without_a_terminator_in_the_region() {
        // The NUL lies outside the shorter region but inside the array, so a broken check fails the
        // test without reading out of bounds.
        let units = [0x0061, 0x0062, 0];
        let whole = region_of(&units);
        let unterminated = region_of(&units[..2]);

        assert_eq!(
            read_terminated(&whole, units.as_ptr()),
            Ok(vec![0x0061, 0x0062])
        );
        assert_eq!(
            read_terminated(&unterminated, units.as_ptr()),
            Err(CallError::UnreadableResult)
        );
    }

    #[test]
    fn read_suffix_list_rejects_a_cyclic_list() {
        let mut nodes = [IP_ADAPTER_DNS_SUFFIX::default()];
        let region = region_of(&nodes);
        let p = nodes.as_mut_ptr();
        // SAFETY: `p` points to the only element of `nodes`, which is live, aligned, and not
        // borrowed elsewhere.
        unsafe { (*p).Next = p };

        assert_eq!(
            read_suffix_list(&region, p),
            Err(CallError::UnreadableResult)
        );
    }

    /// Run with `--nocapture` to compare the printed snapshot with `ipconfig /all`.
    #[test]
    fn inspect_completes_on_this_host() {
        let inspection = crate::inspect();

        let Inspection::Completed(snapshot) = inspection else {
            panic!("the inspection failed: {inspection:?}");
        };
        for adapter in snapshot.adapters() {
            println!("{} ({})", text(adapter.name()), text(adapter.description()));
            for candidate in adapter.candidates() {
                println!("  {:?} {}", candidate.source(), text(candidate.value()));
            }
            println!("  IPv4 {:?}", adapter.ipv4());
        }
        assert_ne!(snapshot.adapters(), []);
    }

    /// Returns the connection-specific suffix and the search list that the CIM class
    /// `MSFT_DNSClient` reports for each interface, by interface name.
    fn msft_dnsclient() -> HashMap<String, (String, Vec<String>)> {
        // `Get-DnsClient` reads the same class, but PowerShell must first load the cmdlet's module,
        // which makes the query slower.
        const SCRIPT: &str = "$ErrorActionPreference = 'Stop'; \
            [Console]::OutputEncoding = [Text.UTF8Encoding]::new(); \
            Get-CimInstance -Namespace root/StandardCimv2 -ClassName MSFT_DNSClient | \
            ForEach-Object { \
            ($_.InterfaceAlias, $_.ConnectionSpecificSuffix, \
            ($_.ConnectionSpecificSuffixSearchList -join ' ')) -join [char]9 }";
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "the MSFT_DNSClient query failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|line| {
                let [name, suffix, search_list] = line.split('\t').collect::<Vec<_>>()[..] else {
                    panic!("expected three fields, got {line:?}");
                };
                let search_list = search_list.split_whitespace().map(str::to_owned).collect();
                (name.to_owned(), (suffix.to_owned(), search_list))
            })
            .collect()
    }

    #[test]
    fn inspect_agrees_with_get_dnsclient() {
        let inspection = crate::inspect();
        let reported = msft_dnsclient();

        let Inspection::Completed(snapshot) = inspection else {
            panic!("the inspection failed: {inspection:?}");
        };
        for adapter in snapshot.adapters() {
            let name = adapter.name().to_utf8().unwrap();
            let candidates: Vec<String> = adapter
                .candidates()
                .iter()
                .map(|candidate| candidate.value().to_utf8().unwrap())
                .collect();
            let (suffix, search_list) = reported
                .get(&name)
                .unwrap_or_else(|| panic!("MSFT_DNSClient does not report {name:?}"));

            assert_eq!(&candidates[0], suffix, "primary suffix of {name:?}");
            // Names from the `FirstDnsSuffix` list can follow the search list, so only the start is
            // compared.
            assert!(
                candidates[1..].starts_with(search_list),
                "search list of {name:?}: inspected {:?}, reported {search_list:?}",
                &candidates[1..]
            );
        }
    }
}
