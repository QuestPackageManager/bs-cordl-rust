use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RotationTimeProcessor")]
cordl_type! {
    #[il2cpp("", "RotationTimeProcessor", feature = "RotationTimeProcessor")]
    class RotationTimeProcessor: __il::Il2CppObject {
        fields {
            pub _rotationChangeDataList: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::RotationTimeProcessor_RotationChangeData>>,
            pub currentBpmChangesDataIdx: i32,
        }
        types {
            #[cfg(feature = "RotationTimeProcessor+RotationChangeData")]
            pub RotationChangeData = crate::GlobalNamespace::RotationTimeProcessor_RotationChangeData;
        }
        methods {
            inst fn ConvertBeatToRotation(beat: f32) -> i32;
            ctor fn New_IReadOnlyList_1_0(events: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>);
            ctor fn New_IReadOnlyList_1_1(rotationEventsSaveData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::RotationEventData>>>);
            inst fn Reset();
            static fn RotationApplies(change: crate::GlobalNamespace::RotationTimeProcessor_RotationChangeData, beat: f32) -> bool;
            static fn SpawnRotationForEventValue(index: i32) -> i32;
            inst fn _ctor_IReadOnlyList_1_0(events: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion2_6_0AndEarlier::EventData>>>) = ".ctor";
            inst fn _ctor_IReadOnlyList_1_1(rotationEventsSaveData: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::BeatmapSaveDataVersion3::RotationEventData>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_RotationTimeProcessor+RotationChangeData")]
cordl_type! {
    #[il2cpp("", "RotationTimeProcessor/RotationChangeData", feature = "RotationTimeProcessor+RotationChangeData")]
    struct RotationTimeProcessor_RotationChangeData {
        fields {
            pub beat: f32,
            pub rotation: i32,
            pub isEarly: bool,
        }
        methods {
            inst fn _ctor(beat: f32, rotation: i32, isEarly: bool) = ".ctor";
        }
    }
}
