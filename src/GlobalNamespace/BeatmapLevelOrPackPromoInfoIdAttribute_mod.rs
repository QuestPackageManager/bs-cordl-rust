use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelOrPackPromoInfoIdAttribute")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelOrPackPromoInfoIdAttribute", feature = "BeatmapLevelOrPackPromoInfoIdAttribute")]
    class BeatmapLevelOrPackPromoInfoIdAttribute: crate::UnityEngine::PropertyAttribute, fields_at = 0x15 {
        fields {
            pub allowEmpty: bool,
        }
        methods {
            ctor fn New(allowEmpty: bool);
            inst fn _ctor(allowEmpty: bool) = ".ctor";
        }
    }
}
