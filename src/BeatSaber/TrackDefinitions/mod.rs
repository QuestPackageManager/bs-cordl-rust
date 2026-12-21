// namespace DataModels;
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+DataModels")]
pub mod DataModels;
// class EnvironmentTracksDefinitionSO_mod; export all
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO")]
mod EnvironmentTracksDefinitionSO_mod;
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+EnvironmentTracksDefinitionSO")]
pub use EnvironmentTracksDefinitionSO_mod::*;
// class EventTrackDefinitionSO_mod; export all
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+EventTrackDefinitionSO")]
mod EventTrackDefinitionSO_mod;
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+EventTrackDefinitionSO")]
pub use EventTrackDefinitionSO_mod::*;
// class LightGroupDuplicationGroup_mod; export all
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+LightGroupDuplicationGroup")]
mod LightGroupDuplicationGroup_mod;
#[cfg(feature = "ns_BeatSaber+TrackDefinitions+LightGroupDuplicationGroup")]
pub use LightGroupDuplicationGroup_mod::*;
