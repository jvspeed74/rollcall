//! Reads the network configuration from Windows and copies it into owned Rust values.
//!
//! [`SystemHost`] is the [`Host`] that asks the real computer. The difficulty is that Windows
//! answers with raw memory: linked lists of structures and NUL-terminated UTF-16 strings, all
//! joined by pointers. Everything that leaves the module is copied out of that memory first, so no
//! caller ever holds a pointer into it.
//!
//! # Windows API usage
//!
//! `GetAdaptersAddresses` writes the whole adapter list into one buffer that the caller supplies.
//! The size it needs is unknown in advance and can grow between calls, so when Windows finds the
//! buffer too small, the call is repeated with a larger one.
//!
//! The adapter list identifies each interface by a LUID, but `GetInterfaceDnsSettings`, which
//! reports an interface's search list, takes a GUID. `ConvertInterfaceLuidToGuid` translates one
//! into the other. Windows allocates the strings that come back with the settings, and
//! `FreeInterfaceDnsSettings` releases them.
//!
//! # Memory safety
//!
//! The adapter buffer belongs to this module, so its bounds are known. Windows writes it once, and
//! it is only read after that. Before a pointer found in it is followed, its target must be aligned
//! and lie wholly inside the buffer. That check compares addresses, so the reads also assume that
//! the pointer has the buffer's provenance. A list longer than a fixed limit is rejected too,
//! because a list that loops would otherwise never end.
//!
//! The adapter and address structures state their own length, and one too short to hold every field
//! that is read is rejected. When you read another field from either, make sure that the required
//! length still covers it.
//!
//! The search list is different. Windows allocates it and reports no length, so its alignment can
//! be checked, but its terminating NUL is taken on trust. The limit on its length stops a runaway
//! read, but reading past the end of an unterminated string would already be undefined behavior.
//!
//! Anything that fails a check makes the whole result unreadable, so every list and string that
//! comes out is complete.

#![expect(unsafe_code, reason = "this module calls the Windows functions")]

use std::marker::PhantomData;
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
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_UNSPEC, SOCKADDR_IN, SOCKET_ADDRESS};
use windows_sys::core::GUID;

use crate::inspect::{self, CallError, Host, ListedAdapter, UnicastAddress};

const _: () = assert!(inspect::IF_OPER_STATUS_UP == IfOperStatusUp);
const _: () = assert!(inspect::ERROR_NO_DATA == windows_sys::Win32::Foundation::ERROR_NO_DATA);

// The buffer is a `Vec<u64>`. These assertions tie its start alignment to what the bindings
// declare for the structures that Windows places in it.
const _: () = assert!(align_of::<IP_ADAPTER_ADDRESSES_LH>() <= align_of::<u64>());
const _: () = assert!(align_of::<IP_ADAPTER_UNICAST_ADDRESS_LH>() <= align_of::<u64>());
const _: () = assert!(align_of::<IP_ADAPTER_DNS_SUFFIX>() <= align_of::<u64>());

/// The size in bytes that Microsoft recommends for the first buffer passed to
/// `GetAdaptersAddresses`.
const WORKING_BUFFER_BYTES: usize = 15_000;

/// The most calls made to `GetAdaptersAddresses`. The adapter list can grow between calls, so a
/// retry can find its larger buffer too small.
const MAX_ATTEMPTS: u32 = 3;

/// The most nodes read from one linked list, so that reading a list that loops ends in an error.
const MAX_NODES: usize = 4096;

/// The most UTF-16 code units read from an interface's search list, counting its NUL.
///
/// The limit stops a runaway read, but it does not make reading an unterminated string sound.
const MAX_DNS_STRING_UNITS: usize = 65_536;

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

/// Owns the settings from `GetInterfaceDnsSettings` and frees them with
/// `FreeInterfaceDnsSettings` on drop, so wrap only a value that a successful call filled.
struct DnsSettings(DNS_INTERFACE_SETTINGS);

impl DnsSettings {
    /// Copies the search list, or returns `None` if its pointer is null.
    ///
    /// # Errors
    ///
    /// [`CallError::UnreadableResult`] if the pointer is misaligned, or if no NUL comes within
    /// [`MAX_DNS_STRING_UNITS`] code units.
    fn search_list(&self) -> Result<Option<Vec<u16>>, CallError> {
        let start = self.0.SearchList.cast_const();
        if start.is_null() {
            return Ok(None);
        }
        if !start.is_aligned() {
            return Err(CallError::UnreadableResult);
        }
        // SAFETY: `GetInterfaceDnsSettings` succeeded, so the non-null `SearchList` points to a
        // NUL-terminated UTF-16 string. `self` owns that string, so nothing else writes it, and
        // it stays allocated until `drop` frees it, which cannot happen while `self` is borrowed.
        // `start` is aligned, as checked above.
        unsafe { copy_terminated(start) }.map(Some)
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

/// Copies the UTF-16 text at `start`, without its NUL.
///
/// # Errors
///
/// [`CallError::UnreadableResult`] if no NUL comes within [`MAX_DNS_STRING_UNITS`] code units.
///
/// # Safety
///
/// `start` must be aligned. Every code unit from `start` to the first NUL, or to the limit if that
/// comes first, must be initialized, and nothing may write or free it during the call.
unsafe fn copy_terminated(start: *const u16) -> Result<Vec<u16>, CallError> {
    let mut units = Vec::new();
    let mut next = start;
    while units.len() < MAX_DNS_STRING_UNITS {
        // SAFETY: the caller guarantees that `next` is aligned and initialized, because the loop
        // stops at the first NUL or at the limit. Every bit pattern is a valid `u16`.
        let unit = unsafe { next.read() };
        if unit == 0 {
            return Ok(units);
        }
        units.push(unit);
        next = next.wrapping_add(1);
    }
    Err(CallError::UnreadableResult)
}

/// The byte range of the buffer that `GetAdaptersAddresses` filled.
///
/// Borrows the buffer for `'a`, so safe code cannot free it or write to it while the region is in
/// use.
struct Region<'a> {
    start: usize,
    end: usize,
    buffer: PhantomData<&'a [u64]>,
}

impl Region<'_> {
    /// Returns `true` if `p` is aligned for `T` and a whole `T` at `p` lies inside the region.
    fn holds<T>(&self, p: *const T) -> bool {
        let address = p.addr();
        address >= self.start
            && address
                .checked_add(size_of::<T>())
                .is_some_and(|end| end <= self.end)
            && address.is_multiple_of(align_of::<T>())
    }
}

/// The buffer that a successful `GetAdaptersAddresses` call filled.
///
/// The pointers in the adapter list are followed into `words`, so never index, write, or resize
/// it after the call. Reading its length is fine, because that creates no reference to an
/// element.
struct AdapterBuffer {
    words: Vec<u64>,
    first: *const IP_ADAPTER_ADDRESSES_LH,
}

impl AdapterBuffer {
    /// Asks Windows for the adapters, and retries with a larger buffer while Windows reports that
    /// the buffer is too small.
    ///
    /// # Errors
    ///
    /// [`CallError::Failed`] with the code that Windows returns, which is `ERROR_BUFFER_OVERFLOW` if
    /// the buffer is still too small after [`MAX_ATTEMPTS`] calls.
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

    fn region(&self) -> Region<'_> {
        let start = self.first.addr();
        Region {
            start,
            end: start + self.words.len() * size_of::<u64>(),
            buffer: PhantomData,
        }
    }
}

/// Copies the adapter at `p` out of the buffer.
///
/// # Errors
///
/// [`CallError::UnreadableResult`] if `region` does not hold the whole structure at `p`, or if
/// the structure's `Length` does not cover `FirstDnsSuffix`.
fn read_adapter(
    region: &Region<'_>,
    p: *const IP_ADAPTER_ADDRESSES_LH,
) -> Result<IP_ADAPTER_ADDRESSES_LH, CallError> {
    if !region.holds(p) {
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
    // `FirstDnsSuffix` lies after every other field that is read, so a structure that reaches it
    // has them all.
    let needed = offset_of!(IP_ADAPTER_ADDRESSES_LH, FirstDnsSuffix)
        + size_of::<*mut IP_ADAPTER_DNS_SUFFIX>();
    if usize::try_from(length).is_ok_and(|length| length >= needed) {
        Ok(adapter)
    } else {
        Err(CallError::UnreadableResult)
    }
}

/// Copies the NUL-terminated UTF-16 text at `p`, without the NUL.
///
/// # Errors
///
/// [`CallError::UnreadableResult`] if `p` is misaligned, or if the text leaves `region` before a
/// NUL.
fn read_terminated(region: &Region<'_>, p: *const u16) -> Result<Vec<u16>, CallError> {
    let mut units = Vec::new();
    if p.is_null() {
        return Ok(units);
    }
    let mut next = p;
    loop {
        if !region.holds(next) {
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

/// Copies the entries of the DNS suffix list that starts at `p`.
///
/// # Errors
///
/// [`CallError::UnreadableResult`] in any of these cases:
///
/// - `region` does not hold a node.
/// - The list has more than [`MAX_NODES`] nodes.
/// - An entry has no NUL.
fn read_suffix_list(
    region: &Region<'_>,
    mut p: *const IP_ADAPTER_DNS_SUFFIX,
) -> Result<Vec<Vec<u16>>, CallError> {
    let mut suffixes = Vec::new();
    while !p.is_null() {
        if suffixes.len() == MAX_NODES || !region.holds(p) {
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

/// Reads the addresses of the unicast address list that starts at `p`.
///
/// # Errors
///
/// [`CallError::UnreadableResult`] in any of these cases:
///
/// - `region` does not hold a node.
/// - The list has more than [`MAX_NODES`] nodes.
/// - A node's `Length` does not cover `Address`.
/// - [`read_unicast_address`] rejects an address.
fn read_unicast_addresses(
    region: &Region<'_>,
    mut p: *const IP_ADAPTER_UNICAST_ADDRESS_LH,
) -> Result<Vec<UnicastAddress>, CallError> {
    // `Address` lies after every other field that is read, so a structure that reaches it has
    // them all.
    let needed = offset_of!(IP_ADAPTER_UNICAST_ADDRESS_LH, Address) + size_of::<SOCKET_ADDRESS>();
    let mut addresses = Vec::new();
    while !p.is_null() {
        if addresses.len() == MAX_NODES || !region.holds(p) {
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

/// Reads the family of the socket address that `address` points to, and the address itself if it
/// is IPv4.
///
/// # Errors
///
/// [`CallError::UnreadableResult`] in either of these cases:
///
/// - The pointer is null, or `region` does not hold a `SOCKADDR` there.
/// - The family is `AF_INET`, and either `iSockaddrLength` is shorter than a `SOCKADDR_IN` or
///   `region` does not hold one.
fn read_unicast_address(
    region: &Region<'_>,
    address: &SOCKET_ADDRESS,
) -> Result<UnicastAddress, CallError> {
    let p = address.lpSockaddr.cast_const();
    if p.is_null() || !region.holds(p) {
        return Err(CallError::UnreadableResult);
    }
    // SAFETY: `holds` showed that the 16 bytes at `p` are aligned and inside the buffer, which is
    // fully initialized. SOCKADDR is a `u16` and an `i8` array, valid for any bytes. Reading only
    // the 16-byte SOCKADDR prefix of a longer IPv6 address is in bounds by the same check.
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
    if !long_enough || !region.holds(p) {
        return Err(CallError::UnreadableResult);
    }
    // SAFETY: Windows reports this address as AF_INET with at least `size_of::<SOCKADDR_IN>()`
    // bytes, and `holds` showed that they are aligned and inside the buffer, which is fully
    // initialized. SOCKADDR_IN holds only integers and an integer union.
    let ipv4 = unsafe { p.read() };
    // SAFETY: every variant of the IN_ADDR union is integers over the same 4 initialized bytes.
    let s_addr = unsafe { ipv4.sin_addr.S_un.S_addr };
    // `S_addr` is in network order, so its bytes in memory are the dotted octets in order.
    Ok(UnicastAddress::Ipv4(Ipv4Addr::from(s_addr.to_ne_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region_of<T>(items: &[T]) -> Region<'_> {
        let start = items.as_ptr().addr();
        Region {
            start,
            end: start + size_of_val(items),
            buffer: PhantomData,
        }
    }

    #[test]
    fn holds_accepts_only_aligned_values_inside_the_region() {
        fn holds<T>(address: usize) -> bool {
            let region = Region {
                start: 0x1000,
                end: 0x100E,
                buffer: PhantomData,
            };
            region.holds(ptr::without_provenance::<T>(address))
        }

        assert!(holds::<u16>(0x1000), "at the start");
        assert!(holds::<u16>(0x100C), "up to the end");
        assert!(!holds::<u16>(0x0FFE), "before the start");
        assert!(!holds::<u16>(0x100E), "at the end");
        assert!(!holds::<u16>(0x1001), "misaligned for `u16`");
        assert!(!holds::<u16>(usize::MAX - 1), "past the last address");

        assert!(holds::<u64>(0x1000), "at the start");
        assert!(!holds::<u64>(0x1008), "across the end");
        assert!(!holds::<u64>(0x1002), "aligned only for `u16`");
    }

    #[test]
    fn copy_terminated_stops_at_the_first_nul() {
        let units = [0x0061, 0x002C, 0, 0x0062, 0];

        // SAFETY: `units` is a live, initialized array that contains a NUL.
        let copied = unsafe { copy_terminated(units.as_ptr()) };

        assert_eq!(copied, Ok(vec![0x0061, 0x002C]));
    }

    #[test]
    fn copy_terminated_counts_the_nul_toward_the_limit() {
        // The NUL lies one unit past the limit but inside the array, so a broken limit fails the
        // test without reading out of bounds.
        let mut units = vec![0x0061; MAX_DNS_STRING_UNITS];
        units.push(0);
        let at_the_limit = &units[1..];

        // SAFETY: `units` is live and initialized, and ends with a NUL.
        let past = unsafe { copy_terminated(units.as_ptr()) }.map(|text| text.len());
        // SAFETY: as above, because `at_the_limit` is the end of `units`.
        let within = unsafe { copy_terminated(at_the_limit.as_ptr()) }.map(|text| text.len());

        assert_eq!(past, Err(CallError::UnreadableResult));
        assert_eq!(within, Ok(MAX_DNS_STRING_UNITS - 1));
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
        let p = nodes.as_mut_ptr();
        // SAFETY: `p` points to the only element of `nodes`, which is live, aligned, and not
        // borrowed elsewhere.
        unsafe { (*p).Next = p };

        assert_eq!(
            read_suffix_list(&region_of(&nodes), p),
            Err(CallError::UnreadableResult)
        );
    }
}
