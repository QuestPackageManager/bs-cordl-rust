use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BpmTimeProcessor")]
cordl_type! {
    #[il2cpp("", "BpmTimeProcessor", feature = "BpmTimeProcessor")]
    class BpmTimeProcessor: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatToTimeConverter,
        }
        fields {
            pub _bpmChangeDataList: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BpmTimeProcessor_BpmChangeData>>,
            pub currentBpmChangesDataIdx: i32,
        }
        types {
            #[cfg(feature = "BpmTimeProcessor+BpmChangeData")]
            pub BpmChangeData = crate::GlobalNamespace::BpmTimeProcessor_BpmChangeData;
        }
        methods {
            static fn CalculateTime(prevBpmChangeData: crate::GlobalNamespace::BpmTimeProcessor_BpmChangeData, beat: f32) -> f32;
            inst fn ConvertBeatToTime(beat: f32) -> f32;
            ctor fn New_AudioSaveData2(audioSaveData: __il::Gc<crate::BeatmapLevelSaveDataVersion4::AudioSaveData>);
            ctor fn New_f32_IReadOnlyList_1_0(startBpm: f32, events: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>);
            ctor fn New_f32_IReadOnlyList_1_1(startBpm: f32, bpmEventsSaveData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::BpmChangeEventData>>>);
            inst fn Reset();
            inst fn _ctor_AudioSaveData2(audioSaveData: __il::Gc<crate::BeatmapLevelSaveDataVersion4::AudioSaveData>) = ".ctor";
            inst fn _ctor_f32_IReadOnlyList_1_0(startBpm: f32, events: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>) = ".ctor";
            inst fn _ctor_f32_IReadOnlyList_1_1(startBpm: f32, bpmEventsSaveData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::BpmChangeEventData>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BpmTimeProcessor+BpmChangeData")]
cordl_type! {
    #[il2cpp("", "BpmTimeProcessor/BpmChangeData", feature = "BpmTimeProcessor+BpmChangeData")]
    struct BpmTimeProcessor_BpmChangeData {
        fields {
            pub bpmChangeStartTime: f32,
            pub bpmChangeStartBpmTime: f32,
            pub bpm: f32,
        }
        methods {
            inst fn _ctor(bpmChangeStartTime: f32, bpmChangeStartBpmTime: f32, bpm: f32) = ".ctor";
        }
    }
}
