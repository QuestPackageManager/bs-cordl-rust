use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneIdAttribute")]
cordl_type! {
    #[il2cpp("", "SceneIdAttribute", feature = "SceneIdAttribute")]
    class SceneIdAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub _filter: crate::GlobalNamespace::BeatmapSceneIdFilter,
        }
        methods {
            ctor fn New(filter: crate::GlobalNamespace::BeatmapSceneIdFilter);
            inst fn _ctor(filter: crate::GlobalNamespace::BeatmapSceneIdFilter) = ".ctor";
            inst fn get_allowAllScenes() -> bool;
            inst fn get_allowEmpty() -> bool;
            inst fn get_allowEnvironmentScenes() -> bool;
            inst fn get_allowGameScenes() -> bool;
            inst fn get_onlyAllowEnvironmentScenes() -> bool;
        }
    }
}
