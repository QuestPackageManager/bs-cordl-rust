use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IntVfxBeatmapEventDataBox")]
cordl_type! {
    #[il2cpp("", "IntVfxBeatmapEventDataBox", feature = "IntVfxBeatmapEventDataBox")]
    class IntVfxBeatmapEventDataBox: crate::GlobalNamespace::BeatmapEventDataBox {
        fields {
            pub _vfxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IntFxBaseData>>>,
            pub _beatStep: f32,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType, vfxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IntFxBaseData>>>);
            virtual(6) fn Unpack(groupBoxBeat: f32, groupId: i32, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, maxBeat: f32, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn _ctor(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType, vfxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::IntFxBaseData>>>) = ".ctor";
            virtual(5) fn get_beatStep() -> f32;
            virtual(4) fn get_subtypeIdentifier() -> i32;
        }
    }
}
