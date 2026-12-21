use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ActivePlayable")]
cordl_type! {
    #[il2cpp("UnityEngine", "ActivePlayable", feature = "UnityEngine+ActivePlayable")]
    struct ActivePlayable {
        fields {
            pub _settings_k__BackingField: crate::UnityEngine::PlayableSettings,
            pub _clipPlayableHandle_k__BackingField: crate::UnityEngine::Playables::PlayableHandle,
        }
    }
}
