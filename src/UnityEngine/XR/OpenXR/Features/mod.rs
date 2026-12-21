// namespace ConformanceAutomation;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+ConformanceAutomation")]
pub mod ConformanceAutomation;
// namespace Extensions;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+Extensions")]
pub mod Extensions;
// class FoveatedRenderingFeature_mod; export all
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+FoveatedRenderingFeature")]
mod FoveatedRenderingFeature_mod;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+FoveatedRenderingFeature")]
pub use FoveatedRenderingFeature_mod::*;
// namespace Interactions;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+Interactions")]
pub mod Interactions;
// namespace MetaQuestSupport;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+MetaQuestSupport")]
pub mod MetaQuestSupport;
// namespace Mock;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+Mock")]
pub mod Mock;
// namespace OculusQuestSupport;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+OculusQuestSupport")]
pub mod OculusQuestSupport;
// class OpenXRFeature_mod; export all
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+OpenXRFeature")]
mod OpenXRFeature_mod;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+OpenXRFeature")]
pub use OpenXRFeature_mod::*;
// class OpenXRInteractionFeature_mod; export all
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature")]
mod OpenXRInteractionFeature_mod;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+OpenXRInteractionFeature")]
pub use OpenXRInteractionFeature_mod::*;
// namespace RuntimeDebugger;
#[cfg(feature = "ns_UnityEngine+XR+OpenXR+Features+RuntimeDebugger")]
pub mod RuntimeDebugger;
