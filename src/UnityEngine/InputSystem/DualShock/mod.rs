// class DualShockGamepad_mod; export all
#[cfg(feature = "ns_UnityEngine+InputSystem+DualShock+DualShockGamepad")]
mod DualShockGamepad_mod;
#[cfg(feature = "ns_UnityEngine+InputSystem+DualShock+DualShockGamepad")]
pub use DualShockGamepad_mod::*;
// class DualShockSupport_mod; export all
#[cfg(feature = "ns_UnityEngine+InputSystem+DualShock+DualShockSupport")]
mod DualShockSupport_mod;
#[cfg(feature = "ns_UnityEngine+InputSystem+DualShock+DualShockSupport")]
pub use DualShockSupport_mod::*;
// class IDualShockHaptics_mod; export all
#[cfg(feature = "ns_UnityEngine+InputSystem+DualShock+IDualShockHaptics")]
mod IDualShockHaptics_mod;
#[cfg(feature = "ns_UnityEngine+InputSystem+DualShock+IDualShockHaptics")]
pub use IDualShockHaptics_mod::*;
