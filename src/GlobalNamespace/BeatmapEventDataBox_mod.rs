use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataBox")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBox", feature = "BeatmapEventDataBox")]
    class BeatmapEventDataBox: __il::Il2CppObject, contract = BeatmapEventDataBox_Methods {
        fields {
            pub _indexFilter_k__BackingField: __il::Gc<crate::GlobalNamespace::IndexFilter>,
            pub _beatDistributionParam: f32,
            pub _beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType,
            pub _eventDistributionCount: i32,
            pub _eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType,
            pub _eventDistributionParam: f32,
            pub _eventDistributionShouldAffectFirstBaseEvent: bool,
            pub _eventDistributionEaseType: crate::GlobalNamespace::EaseType,
        }
        types {
            #[cfg(feature = "BeatmapEventDataBox+DistributionParamType")]
            pub DistributionParamType = crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType;
        }
        methods {
            static fn BeatDistributionParamToStep(distributionParam: f32, distributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, count: i32) -> f32;
            static fn EventDistributionParamToStep(index: i32, distributionParam: f32, distributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, count: i32, easeType: crate::GlobalNamespace::EaseType) -> f32;
            static fn GetBeatStep_IndexFilter_BeatmapEventDataBox_DistributionParamType_f32_f32_1(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, distributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, distributionParam: f32, lastBaseEventRelativeBeat: f32) -> f32 = "GetBeatStep";
            inst fn GetBeatStep_f32_0(lastBaseEventRelativeBeat: f32) -> f32 = "GetBeatStep";
            inst fn GetDistribution(isFirstBaseDataEvent: bool, distributionOrderIndex: i32) -> f32;
            ctor fn New(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType);
            abstract(6) fn Unpack(groupBoxBeat: f32, groupId: i32, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, maxBeat: f32, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn _ctor(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, beatDistributionParam: f32, eventDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, eventDistributionParam: f32, eventDistributionShouldAffectFirstBaseEvent: bool, eventDistributionEaseType: crate::GlobalNamespace::EaseType) = ".ctor";
            abstract(5) fn get_beatStep() -> f32;
            inst fn get_indexFilter() -> __il::Gc<crate::GlobalNamespace::IndexFilter>;
            abstract(4) fn get_subtypeIdentifier() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEventDataBox+DistributionParamType")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBox/DistributionParamType")]
    enum BeatmapEventDataBox_DistributionParamType: i32 {
        Step = 2i32,
        Wave = 1i32,
    }
}
