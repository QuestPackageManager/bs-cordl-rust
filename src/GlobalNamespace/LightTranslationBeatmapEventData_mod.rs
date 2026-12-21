use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "LightTranslationBeatmapEventData", feature = "LightTranslationBeatmapEventData")]
    class LightTranslationBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub groupId: i32,
            pub elementId: i32,
            pub usePreviousEventValue: bool,
            pub easeType: crate::GlobalNamespace::EaseType,
            pub axis: crate::GlobalNamespace::LightAxis,
            pub _translation_k__BackingField: f32,
            pub _distribution_k__BackingField: f32,
        }
        methods {
            inst fn ChangeTranslation(translation: f32, distribution: f32);
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, translation: f32, distribution: f32);
            static fn SubtypeIdentifier(groupId: i32, elementId: i32, axis: crate::GlobalNamespace::LightAxis) -> i32;
            inst fn _ctor(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, translation: f32, distribution: f32) = ".ctor";
            inst fn get_distribution() -> f32;
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::LightTranslationBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::LightTranslationBeatmapEventData>;
            inst fn get_translation() -> f32;
            inst fn set_distribution(value: f32);
            inst fn set_translation(value: f32);
        }
    }
}
