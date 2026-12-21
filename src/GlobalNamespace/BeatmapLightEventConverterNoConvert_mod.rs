use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLightEventConverterNoConvert")]
cordl_type! {
    #[il2cpp("", "BeatmapLightEventConverterNoConvert", feature = "BeatmapLightEventConverterNoConvert")]
    class BeatmapLightEventConverterNoConvert: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatmapLightEventConverter,
        }
        fields {
            pub _ignoreColorEvents: bool,
            pub _ignoreRotationLoopCount: bool,
            pub _useRotationDirection: bool,
        }
        methods {
            inst fn ConvertBasicBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType, value: i32, floatValue: f32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn ConvertLightColorBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, groupId: i32, elementId: i32, usePreviousValue: bool, easeType: crate::GlobalNamespace::EaseType, colorType: crate::GlobalNamespace::EnvironmentColorType, brightness: f32, strobeBeatFrequency: i32, strobeBrightness: f32, strobeFade: bool, nextEventBrightness: crate::System::Nullable_1<f32>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn ConvertLightRotationBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, rotation: f32, loopCount: i32, rotationDirection: crate::GlobalNamespace::LightRotationDirection) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn ConvertLightTranslationBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, translation: f32, distribution: f32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            inst fn InsertActivateOnStartEvents(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            ctor fn New(ignoreColorEvents: bool, ignoreRotationLoopCount: bool, useRotationDirection: bool);
            inst fn _ctor(ignoreColorEvents: bool, ignoreRotationLoopCount: bool, useRotationDirection: bool) = ".ctor";
            inst fn get_convertBoxGroups() -> bool;
            inst fn get_convertBoxGroupsEvents() -> bool;
            inst fn get_hasConversions() -> bool;
            inst fn get_useRotationDirection() -> bool;
        }
    }
}
