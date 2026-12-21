use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataCommon+EaseTypeConvertor")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataCommon", "EaseTypeConvertor", feature = "BeatmapSaveDataCommon+EaseTypeConvertor")]
    class EaseTypeConvertor: __il::Il2CppObject {
        methods {
            static fn Convert(easeType: crate::GlobalNamespace::EaseType) -> crate::BeatmapSaveDataCommon::EaseType;
        }
    }
}
