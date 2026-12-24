use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaberXRFeature")]
cordl_type! {
    #[il2cpp("", "BeatSaberXRFeature", feature = "BeatSaberXRFeature")]
    class BeatSaberXRFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x6c, marker = UnityObject {
        fields {
            pub _currentSessionState_k__BackingField: crate::GlobalNamespace::BeatSaberXRFeature_SessionState,
            pub sessionStateChangedEvent: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::BeatSaberXRFeature_SessionState, crate::GlobalNamespace::BeatSaberXRFeature_SessionState>>,
        }
        consts {
            featureId: &'static str = "com.beatgames.beatsaber.feature.beatsaberxr";
        }
        types {
            #[cfg(feature = "BeatSaberXRFeature+SessionState")]
            pub SessionState = crate::GlobalNamespace::BeatSaberXRFeature_SessionState;
        }
        methods {
            ctor fn New();
            virtual(13) fn OnSessionStateChange(oldState: i32, newState: i32);
            inst fn _ctor() = ".ctor";
            inst fn add_sessionStateChangedEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::BeatSaberXRFeature_SessionState, crate::GlobalNamespace::BeatSaberXRFeature_SessionState>>);
            inst fn get_currentSessionState() -> crate::GlobalNamespace::BeatSaberXRFeature_SessionState;
            inst fn remove_sessionStateChangedEvent(value: __il::Gc<crate::System::Action_2<crate::GlobalNamespace::BeatSaberXRFeature_SessionState, crate::GlobalNamespace::BeatSaberXRFeature_SessionState>>);
            inst fn set_currentSessionState(value: crate::GlobalNamespace::BeatSaberXRFeature_SessionState);
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaberXRFeature+SessionState")]
cordl_type! {
    #[il2cpp("", "BeatSaberXRFeature/SessionState")]
    enum BeatSaberXRFeature_SessionState: i32 {
        Exiting = 8i32,
        Focused = 5i32,
        Idle = 1i32,
        Pending = 7i32,
        Ready = 2i32,
        Stopping = 6i32,
        Synchronized = 3i32,
        Unknown = 0i32,
        Visible = 4i32,
    }
}
