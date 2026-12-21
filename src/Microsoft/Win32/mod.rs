// class NativeMethods_mod; export all
#[cfg(feature = "ns_Microsoft+Win32+NativeMethods")]
mod NativeMethods_mod;
#[cfg(feature = "ns_Microsoft+Win32+NativeMethods")]
pub use NativeMethods_mod::*;
// namespace SafeHandles;
#[cfg(feature = "ns_Microsoft+Win32+SafeHandles")]
pub mod SafeHandles;
// class Win32Native_mod; export all
#[cfg(feature = "ns_Microsoft+Win32+Win32Native")]
mod Win32Native_mod;
#[cfg(feature = "ns_Microsoft+Win32+Win32Native")]
pub use Win32Native_mod::*;
