use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxBeatmapEventDataBox_2")]
cordl_type! {
    #[il2cpp("", "FloatFxBeatmapEventDataBox`2", feature = "FloatFxBeatmapEventDataBox_2")]
    class FloatFxBeatmapEventDataBox_2<TIn, TOut>: crate::GlobalNamespace::BeatmapEventDataBox, fields_at = 0x34, contract = FloatFxBeatmapEventDataBox_2_Methods {
        fields {
            pub _beatStep: f32,
            pub _fxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TIn>>,
        }
        methods {
            abstract(7) fn CreateVfxBeatmapEventData(data: TIn, _cordl_time: f32, groupId: i32, elementId: i32, distributionOffset: f32) -> TOut;
            ctor fn New(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType, fxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TIn>>);
            virtual(6) fn Unpack(groupBoxBeat: f32, groupId: i32, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, maxBeat: f32, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn _ctor(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType, fxBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<TIn>>) = ".ctor";
        }
    }
}
