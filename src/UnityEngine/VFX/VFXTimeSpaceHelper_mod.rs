use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VFXTimeSpaceHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VFXTimeSpaceHelper", feature = "UnityEngine+VFX+VFXTimeSpaceHelper")]
    class VFXTimeSpaceHelper: __il::Il2CppObject {
        methods {
            static fn CollectClipEvents(source: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlClip>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>>;
            static fn GetEventNormalizedSpace_IEnumerable_1_f64_f64_2(space: crate::UnityEngine::VFX::PlayableTimeSpace, events: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>>, clipStart: f64, clipEnd: f64) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>> = "GetEventNormalizedSpace";
            static fn GetEventNormalizedSpace_VisualEffectControlClip__cordl_bool1(space: crate::UnityEngine::VFX::PlayableTimeSpace, source: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlClip>, clipEvents: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>> = "GetEventNormalizedSpace";
            static fn GetEventNormalizedSpace_VisualEffectControlPlayableBehaviour0(space: crate::UnityEngine::VFX::PlayableTimeSpace, source: __il::Gc<crate::UnityEngine::VFX::VisualEffectControlPlayableBehaviour>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>> = "GetEventNormalizedSpace";
            static fn GetTimeInSpace(srcSpace: crate::UnityEngine::VFX::PlayableTimeSpace, srcTime: f64, dstSpace: crate::UnityEngine::VFX::PlayableTimeSpace, clipStart: f64, clipEnd: f64) -> f64;
        }
    }
}
