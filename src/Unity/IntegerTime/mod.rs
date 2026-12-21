// class DiscreteTime_mod; export all
#[cfg(feature = "ns_Unity+IntegerTime+DiscreteTime")]
mod DiscreteTime_mod;
#[cfg(feature = "ns_Unity+IntegerTime+DiscreteTime")]
pub use DiscreteTime_mod::*;
// class RationalTimeExtensions_mod; export all
#[cfg(feature = "ns_Unity+IntegerTime+RationalTimeExtensions")]
mod RationalTimeExtensions_mod;
#[cfg(feature = "ns_Unity+IntegerTime+RationalTimeExtensions")]
pub use RationalTimeExtensions_mod::*;
// class RationalTime_mod; export all
#[cfg(feature = "ns_Unity+IntegerTime+RationalTime")]
mod RationalTime_mod;
#[cfg(feature = "ns_Unity+IntegerTime+RationalTime")]
pub use RationalTime_mod::*;
