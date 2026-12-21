use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectPlayableSerializedEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectPlayableSerializedEvent", feature = "UnityEngine+VFX+VisualEffectPlayableSerializedEvent")]
    struct VisualEffectPlayableSerializedEvent {
        fields {
            pub editorColor: crate::UnityEngine::Color,
            pub _cordl_time: f64,
            pub timeSpace: crate::UnityEngine::VFX::PlayableTimeSpace,
            pub name: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub eventAttributes: crate::UnityEngine::VFX::EventAttributes,
        }
    }
}
