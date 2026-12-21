use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockBeatmapData")]
cordl_type! {
    #[il2cpp("", "MockBeatmapData", feature = "MockBeatmapData")]
    class MockBeatmapData: __il::Il2CppObject {
        fields {
            pub _numberOfLines_k__BackingField: i32,
            pub _songEndTime_k__BackingField: f32,
            pub _leftNotes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>,
            pub _rightNotes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>,
            pub _bombNotes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>,
            pub _obstacles_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockObstacleData>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bombNotes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>;
            inst fn get_leftNotes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>;
            inst fn get_numberOfLines() -> i32;
            inst fn get_obstacles() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockObstacleData>>>;
            inst fn get_rightNotes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>;
            inst fn get_songEndTime() -> f32;
            inst fn set_bombNotes(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>);
            inst fn set_leftNotes(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>);
            inst fn set_numberOfLines(value: i32);
            inst fn set_obstacles(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockObstacleData>>>);
            inst fn set_rightNotes(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MockNoteData>>>);
            inst fn set_songEndTime(value: f32);
        }
    }
}
