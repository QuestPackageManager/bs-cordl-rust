use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayableSettings")]
cordl_type! {
    #[il2cpp("UnityEngine", "PlayableSettings", feature = "UnityEngine+PlayableSettings")]
    struct PlayableSettings {
        fields {
            pub _element_k__BackingField: __il::Gc<crate::UnityEngine::Audio::AudioContainerElement>,
            pub _scheduledTime_k__BackingField: f64,
            pub _pitchOffset_k__BackingField: f32,
            pub _volumeOffset_k__BackingField: f32,
            pub _triggerTimeOffset_k__BackingField: f64,
        }
    }
}
