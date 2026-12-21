use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationBeatmapEventDataBox")]
cordl_type! {
    #[il2cpp("", "LightTranslationBeatmapEventDataBox", feature = "LightTranslationBeatmapEventDataBox")]
    class LightTranslationBeatmapEventDataBox: crate::GlobalNamespace::BeatmapEventDataBox {
        fields {
            pub _lightTranslationBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightTranslationBaseData>>>,
            pub _axis: crate::GlobalNamespace::LightAxis,
            pub _translationDirection: f32,
            pub _beatStep: f32,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, axis: crate::GlobalNamespace::LightAxis, flipTranslation: bool, gapDistributionParam: f32, gapDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, gapDistributionShouldAffectFirstBaseEvent: bool, gapDistributionEaseType: crate::GlobalNamespace::EaseType, lightTranslationBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightTranslationBaseData>>>);
            virtual(6) fn Unpack(groupBoxBeat: f32, groupId: i32, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, maxBeat: f32, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn _ctor(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, axis: crate::GlobalNamespace::LightAxis, flipTranslation: bool, gapDistributionParam: f32, gapDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, gapDistributionShouldAffectFirstBaseEvent: bool, gapDistributionEaseType: crate::GlobalNamespace::EaseType, lightTranslationBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightTranslationBaseData>>>) = ".ctor";
            virtual(5) fn get_beatStep() -> f32;
            virtual(4) fn get_subtypeIdentifier() -> i32;
        }
    }
}
