use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "FloatFxBeatmapEventData", feature = "FloatFxBeatmapEventData")]
    class FloatFxBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub groupId: i32,
            pub elementId: i32,
            pub usePreviousEventValue: bool,
            pub _value_k__BackingField: f32,
            pub _easeType_k__BackingField: crate::GlobalNamespace::EaseType,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, value: f32, easeType: crate::GlobalNamespace::EaseType);
            static fn SubtypeIdentifier(groupId: i32, elementId: i32) -> i32;
            inst fn UpdateBy(other: __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>);
            inst fn _ctor(_cordl_time: f32, groupId: i32, elementId: i32, usePreviousEventValue: bool, value: f32, easeType: crate::GlobalNamespace::EaseType) = ".ctor";
            inst fn get_easeType() -> crate::GlobalNamespace::EaseType;
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::FloatFxBeatmapEventData>;
            inst fn get_value() -> f32;
            inst fn set_easeType(value: crate::GlobalNamespace::EaseType);
            inst fn set_value(value: f32);
        }
    }
}
