use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockBeatmapDataConverter")]
cordl_type! {
    #[il2cpp("", "MockBeatmapDataConverter", feature = "MockBeatmapDataConverter")]
    class MockBeatmapDataConverter: __il::Il2CppObject {
        methods {
            static fn ToMockBeatmapData(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>) -> __il::Gc<crate::GlobalNamespace::MockBeatmapData>;
            static fn ToMockNoteData(noteData: __il::Gc<crate::GlobalNamespace::NoteData>) -> __il::Gc<crate::GlobalNamespace::MockNoteData>;
            static fn ToMockObstacleData(obstacleData: __il::Gc<crate::GlobalNamespace::ObstacleData>) -> __il::Gc<crate::GlobalNamespace::MockObstacleData>;
        }
    }
}
