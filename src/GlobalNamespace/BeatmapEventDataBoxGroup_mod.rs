use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapEventDataBoxGroup")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBoxGroup", feature = "BeatmapEventDataBoxGroup")]
    class BeatmapEventDataBoxGroup: __il::Il2CppObject {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>>,
        }
        fields {
            pub _beat: f32,
            pub _elementDataDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_3<i32, __il::Gc<crate::System::Type>, i32>, __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>>>,
            pub _beatmapEventDataBoxList: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>>>,
        }
        types {
            #[cfg(feature = "BeatmapEventDataBoxGroup+ElementData")]
            pub ElementData = crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData;
        }
        methods {
            inst fn CompareTo(b: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>) -> i32;
            inst fn GetCopyWithNewBeat(newBeat: f32) -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>;
            ctor fn New(beat: f32, beatmapEventDataBoxList: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>>>);
            inst fn RemoveBeatmapEventDataFromBeatmapData(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            inst fn SyncElementWithBeatmapData(elementData: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>, groupId: i32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>);
            inst fn SyncWithBeatmapData(groupId: i32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>);
            inst fn _ctor(beat: f32, beatmapEventDataBoxList: __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>>>) = ".ctor";
            inst fn get_beatmapEventDataBoxList() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>>>;
            inst fn get_elementDataDict() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::System::ValueTuple_3<i32, __il::Gc<crate::System::Type>, i32>, __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapEventDataBoxGroup+ElementData")]
cordl_type! {
    #[il2cpp("", "BeatmapEventDataBoxGroup/ElementData", feature = "BeatmapEventDataBoxGroup+ElementData")]
    class BeatmapEventDataBoxGroup_ElementData: __il::Il2CppObject {
        fields {
            pub startBeat: f32,
            pub elementId: i32,
            pub durationOrderIndex: i32,
            pub distributionOrderIndex: i32,
            pub eventBoxType: __il::Gc<crate::System::Type>,
            pub eventBoxSubtypeIdentifier: i32,
            pub eventBox: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>,
            pub boxGroup: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>,
            pub _next: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>,
            pub _previous: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>,
            pub _unpackedBeatmapEventData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapEventData>>>,
        }
        methods {
            inst fn ConnectWithNext(nextElementData: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>);
            inst fn ConnectWithPrevious(prevElementData: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>);
            ctor fn New(boxGroup: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>, eventBox: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, startBeat: f32);
            inst fn RemoveFromBeatmapData(beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>);
            inst fn ResetConnections();
            inst fn SyncWithBeatmapData(boxGroupBeat: f32, groupId: i32, beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>, beatToTimeConverter: __il::Gc<crate::GlobalNamespace::IBeatToTimeConverter>, lightEventConverter: __il::Gc<crate::GlobalNamespace::IBeatmapLightEventConverter>);
            inst fn _ctor(boxGroup: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup>, eventBox: __il::Gc<crate::GlobalNamespace::BeatmapEventDataBox>, elementId: i32, durationOrderIndex: i32, distributionOrderIndex: i32, startBeat: f32) = ".ctor";
            inst fn get_next() -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>;
            inst fn get_previous() -> __il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroup_ElementData>;
        }
    }
}
