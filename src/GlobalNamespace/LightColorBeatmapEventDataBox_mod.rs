use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorBeatmapEventDataBox")]
cordl_type! {
    #[il2cpp("", "LightColorBeatmapEventDataBox", feature = "LightColorBeatmapEventDataBox")]
    class LightColorBeatmapEventDataBox: crate::GlobalNamespace::BeatmapEventDataBox {
        fields {
            pub _lightColorBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightColorBaseData>>>,
            pub _brightnessStep: f32,
            pub _beatStep: f32,
            pub _brightnessDistributionShouldAffectFirstBaseEvent: bool,
        }
        methods {
            ctor fn New(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, brightnessDistributionParam: f32, brightnessDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, brightnessDistributionShouldAffectFirstBaseEvent: bool, brightnessDistributionEaseType: crate::GlobalNamespace::EaseType, lightColorBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightColorBaseData>>>);
            virtual(6) fn Unpack(groupBoxBeat: f32, groupId: i32, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, maxBeat: f32, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn _ctor(indexFilter: __il::Gc<crate::GlobalNamespace::IndexFilter>, beatDistributionParam: f32, beatDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, brightnessDistributionParam: f32, brightnessDistributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType, brightnessDistributionShouldAffectFirstBaseEvent: bool, brightnessDistributionEaseType: crate::GlobalNamespace::EaseType, lightColorBaseDataList: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::LightColorBaseData>>>) = ".ctor";
            virtual(5) fn get_beatStep() -> f32;
            virtual(4) fn get_subtypeIdentifier() -> i32;
        }
    }
}
