use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BasicBeatmapEventData")]
cordl_type! {
    #[il2cpp("", "BasicBeatmapEventData", feature = "BasicBeatmapEventData")]
    class BasicBeatmapEventData: crate::GlobalNamespace::BeatmapEventData, fields_at = 0x3c {
        fields {
            pub _sameTypeIndex_k__BackingField: i32,
            pub basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub value: i32,
            pub floatValue: f32,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            virtual(8) fn GetDefault() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            ctor fn New(_cordl_time: f32, basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType, value: i32, floatValue: f32);
            inst fn RecalculateSameTypeIndexFromPreviousEvent(basicBeatmapEventData: __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>);
            inst fn SetFirstSameTypeIndex();
            static fn SubtypeIdentifier(_cordl_type: crate::GlobalNamespace::BasicBeatmapEventType) -> i32;
            inst fn _ctor(_cordl_time: f32, basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType, value: i32, floatValue: f32) = ".ctor";
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::BasicBeatmapEventData>;
            inst fn get_sameTypeIndex() -> i32;
            inst fn set_sameTypeIndex(value: i32);
        }
    }
}
