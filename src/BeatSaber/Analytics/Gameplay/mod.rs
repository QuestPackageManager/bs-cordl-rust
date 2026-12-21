// namespace EventSenders;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventSenders")]
pub mod EventSenders;
// namespace Events;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+Events")]
pub mod Events;
// class EventsBuilderFactory_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventsBuilderFactory")]
mod EventsBuilderFactory_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventsBuilderFactory")]
pub use EventsBuilderFactory_mod::*;
// class EventsBuilderSharedCache_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventsBuilderSharedCache")]
mod EventsBuilderSharedCache_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventsBuilderSharedCache")]
pub use EventsBuilderSharedCache_mod::*;
// class EventsBuilder_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventsBuilder")]
mod EventsBuilder_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+EventsBuilder")]
pub use EventsBuilder_mod::*;
// class GameplayEventsDispatcher_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
mod GameplayEventsDispatcher_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+GameplayEventsDispatcher")]
pub use GameplayEventsDispatcher_mod::*;
// class HMDDeviceDetector_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+HMDDeviceDetector")]
mod HMDDeviceDetector_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+HMDDeviceDetector")]
pub use HMDDeviceDetector_mod::*;
// class IGameplayEventsDispatcher_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+IGameplayEventsDispatcher")]
mod IGameplayEventsDispatcher_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+IGameplayEventsDispatcher")]
pub use IGameplayEventsDispatcher_mod::*;
// class NoopGameplayEventsDispatcher_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+NoopGameplayEventsDispatcher")]
mod NoopGameplayEventsDispatcher_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+NoopGameplayEventsDispatcher")]
pub use NoopGameplayEventsDispatcher_mod::*;
// class SegmentState_mod; export all
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+SegmentState")]
mod SegmentState_mod;
#[cfg(feature = "ns_BeatSaber+Analytics+Gameplay+SegmentState")]
pub use SegmentState_mod::*;
