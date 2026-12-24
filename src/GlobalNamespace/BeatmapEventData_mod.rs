use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventData")]
cordl_type! {
    #[il2cpp("", "BeatmapEventData", feature = "BeatmapEventData")]
    class BeatmapEventData: crate::GlobalNamespace::BeatmapDataItem, contract = BeatmapEventData_Methods {
        fields {
            pub _previousSameTypeEventData_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapEventData>,
            pub _nextSameTypeEventData_k__BackingField: __il::Gc<crate::GlobalNamespace::BeatmapEventData>,
            pub _sourceBoxGroupBeat_k__BackingField: f32,
        }
        consts {
            kGroupIdMultiplier: i32 = 10000i32;
            kNoSourceBoxGroupBeat: f32 = -340282350000000000000000000000000000000f32;
            kSecondaryGroupIdMultiplier: i32 = 10000000i32;
        }
        methods {
            virtual(7) fn CompareToWithSameTimeAndExecutionOrder(other: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) -> i32;
            abstract(8) fn GetDefault_0() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData> = "GetDefault";
            inst fn GetDefault_BeatmapEventData1(nextData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>) -> __il::Gc<crate::GlobalNamespace::BeatmapEventData> = "GetDefault";
            ctor fn New(_cordl_time: f32, executionOrder: i32, subtypeIdentifier: i32);
            inst fn __ConnectWithNextSameTypeEventData(newNextSameTypeEvent: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn __ConnectWithPreviousSameTypeEventData(newPreviousSameTypeEvent: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn __ResetConnections();
            inst fn __SetSourceBoxGroupBeat(beat: f32);
            inst fn _ctor(_cordl_time: f32, executionOrder: i32, subtypeIdentifier: i32) = ".ctor";
            inst fn get_isDefault() -> bool;
            inst fn get_nextSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            inst fn get_previousSameTypeEventData() -> __il::Gc<crate::GlobalNamespace::BeatmapEventData>;
            inst fn get_sourceBoxGroupBeat() -> f32;
            inst fn set_nextSameTypeEventData(value: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn set_previousSameTypeEventData(value: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn set_sourceBoxGroupBeat(value: f32);
        }
    }
}
