use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxBeatmapEventDataBox")]
cordl_type! {
    #[il2cpp("", "FloatFxBeatmapEventDataBox", feature = "FloatFxBeatmapEventDataBox")]
    class FloatFxBeatmapEventDataBox: crate::GlobalNamespace::FloatFxBeatmapEventDataBox_2<__il::Gc<crate::GlobalNamespace::FloatFxBaseData>, __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>> {
        fields {
            pub _vfxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::FloatFxBaseData>>>,
            pub _beatStep: f32,
        }
        methods {
            virtual(7) fn CreateVfxBeatmapEventData(data: __il::Gc<crate::GlobalNamespace::FloatFxBaseData>, _cordl_time: f32, groupId: i32, elementId: i32, distributionOffset: f32) -> __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>;
            ctor fn New(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType, fxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::FloatFxBaseData>>>);
            inst fn _ctor(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType, fxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::FloatFxBaseData>>>) = ".ctor";
            virtual(5) fn get_beatStep() -> f32;
            virtual(4) fn get_subtypeIdentifier() -> i32;
        }
    }
}
