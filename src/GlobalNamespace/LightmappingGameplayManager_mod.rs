use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmappingGameplayManager")]
cordl_type! {
    #[il2cpp("", "LightmappingGameplayManager", feature = "LightmappingGameplayManager")]
    class LightmappingGameplayManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
