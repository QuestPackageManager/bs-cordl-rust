use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapLightEventConverter")]
cordl_type! {
    #[il2cpp("", "IBeatmapLightEventConverter", feature = "IBeatmapLightEventConverter")]
    interface IBeatmapLightEventConverter, contract = IBeatmapLightEventConverter_Methods {
        methods {
            virtual(4) fn ConvertBasicBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType, value: i32, floatValue: f32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            virtual(5) fn ConvertLightColorBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, groupId: i32, elementId: i32, usePreviousValue: bool, easeType: crate::GlobalNamespace::EaseType, colorType: crate::GlobalNamespace::EnvironmentColorType, brightness: f32, strobeBeatFrequency: i32, strobeBrightness: f32, strobeFade: bool, nextEventBrightness: crate::System::Nullable_1<f32>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            virtual(6) fn ConvertLightRotationBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, rotation: f32, loopCount: i32, rotationDirection: crate::GlobalNamespace::LightRotationDirection) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            virtual(7) fn ConvertLightTranslationBeatmapEvent(subtypeIdentifier: i32, _cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, easeType: crate::GlobalNamespace::EaseType, axis: crate::GlobalNamespace::LightAxis, translation: f32, distribution: f32) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>;
            virtual(8) fn InsertActivateOnStartEvents(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            virtual(2) fn get_convertBoxGroups() -> bool;
            virtual(1) fn get_convertBoxGroupsEvents() -> bool;
            virtual(0) fn get_hasConversions() -> bool;
            virtual(3) fn get_useRotationDirection() -> bool;
        }
    }
}
