use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelOrPackIdAttribute")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelOrPackIdAttribute", feature = "BeatmapLevelOrPackIdAttribute")]
    class BeatmapLevelOrPackIdAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter,
        }
        methods {
            ctor fn New(filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter);
            inst fn _ctor(filter: crate::GlobalNamespace::BeatmapLevelOrPackIdFilter) = ".ctor";
            inst fn get_allowEmpty() -> bool;
            inst fn get_allowLevels() -> bool;
            inst fn get_allowPacks() -> bool;
        }
    }
}
