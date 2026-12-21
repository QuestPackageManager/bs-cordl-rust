use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightColorBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "LightColorBeatmapEventData", feature = "LightColorBeatmapEventData")]
    class LightColorBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub _groupId_k__BackingField: i32,
            pub _elementId_k__BackingField: i32,
            pub _usePreviousValue_k__BackingField: bool,
            pub _easeType_k__BackingField: crate::GlobalNamespace::EaseType,
            pub _colorType_k__BackingField: crate::GlobalNamespace::EnvironmentColorType,
            pub _brightness_k__BackingField: f32,
            pub _strobeBeatFrequency_k__BackingField: i32,
            pub _strobeBrightness_k__BackingField: f32,
            pub _strobeFade_k__BackingField: bool,
        }
        methods {
            inst fn CopyColorDataFrom(lightColorBeatmapEventData: __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>);
            inst fn DisableStrobe();
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousValue: bool, easeType: crate::GlobalNamespace::EaseType, colorType: crate::GlobalNamespace::EnvironmentColorType, brightness: f32, strobeBeatFrequency: i32, strobeBrightness: f32, strobeFade: bool);
            static fn SubtypeIdentifier(groupId: i32, elementId: i32) -> i32;
            inst fn _ctor(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousValue: bool, easeType: crate::GlobalNamespace::EaseType, colorType: crate::GlobalNamespace::EnvironmentColorType, brightness: f32, strobeBeatFrequency: i32, strobeBrightness: f32, strobeFade: bool) = ".ctor";
            inst fn get_brightness() -> f32;
            inst fn get_colorType() -> crate::GlobalNamespace::EnvironmentColorType;
            inst fn get_easeType() -> crate::GlobalNamespace::EaseType;
            inst fn get_elementId() -> i32;
            inst fn get_groupId() -> i32;
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::LightColorBeatmapEventData>;
            inst fn get_strobeBeatFrequency() -> i32;
            inst fn get_strobeBrightness() -> f32;
            inst fn get_strobeFade() -> bool;
            inst fn get_usePreviousValue() -> bool;
            inst fn set_brightness(value: f32);
            inst fn set_colorType(value: crate::GlobalNamespace::EnvironmentColorType);
            inst fn set_easeType(value: crate::GlobalNamespace::EaseType);
            inst fn set_elementId(value: i32);
            inst fn set_groupId(value: i32);
            inst fn set_strobeBeatFrequency(value: i32);
            inst fn set_strobeBrightness(value: f32);
            inst fn set_strobeFade(value: bool);
            inst fn set_usePreviousValue(value: bool);
        }
    }
}
