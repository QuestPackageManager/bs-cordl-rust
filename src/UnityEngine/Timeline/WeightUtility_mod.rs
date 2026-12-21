use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+WeightUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "WeightUtility", feature = "UnityEngine+Timeline+WeightUtility")]
    class WeightUtility: __il::Il2CppObject {
        methods {
            static fn NormalizeMixer(mixer: crate::UnityEngine::Playables::Playable) -> f32;
        }
    }
}
