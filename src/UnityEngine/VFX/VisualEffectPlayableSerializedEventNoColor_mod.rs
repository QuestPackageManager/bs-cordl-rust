use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectPlayableSerializedEventNoColor")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectPlayableSerializedEventNoColor", feature = "UnityEngine+VFX+VisualEffectPlayableSerializedEventNoColor")]
    struct VisualEffectPlayableSerializedEventNoColor {
        fields {
            pub _cordl_time: f64,
            pub timeSpace: crate::UnityEngine::VFX::PlayableTimeSpace,
            pub name: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub eventAttributes: crate::UnityEngine::VFX::EventAttributes,
        }
        methods {
            static fn op_Implicit(evt: crate::UnityEngine::VFX::VisualEffectPlayableSerializedEventNoColor) -> crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent;
        }
    }
}
