use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IConnectedPlayerBeatmapObjectEventManager")]
cordl_type! {
    #[il2cpp("", "IConnectedPlayerBeatmapObjectEventManager", feature = "IConnectedPlayerBeatmapObjectEventManager")]
    interface IConnectedPlayerBeatmapObjectEventManager, contract = IConnectedPlayerBeatmapObjectEventManager_Methods {
        methods {
            virtual(10) fn Pause();
            virtual(11) fn Resume();
            virtual(6) fn add_connectedPlayerNoteWasCutEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            virtual(8) fn add_connectedPlayerNoteWasMissedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            virtual(0) fn add_connectedPlayerNoteWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            virtual(2) fn add_connectedPlayerObstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            virtual(4) fn add_connectedPlayerSliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
            virtual(7) fn remove_connectedPlayerNoteWasCutEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteCutInfoNetSerializable>>>);
            virtual(9) fn remove_connectedPlayerNoteWasMissedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteMissInfoNetSerializable>>>);
            virtual(1) fn remove_connectedPlayerNoteWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::NoteSpawnInfoNetSerializable>>>);
            virtual(3) fn remove_connectedPlayerObstacleWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ObstacleSpawnInfoNetSerializable>>>);
            virtual(5) fn remove_connectedPlayerSliderWasSpawnedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::SliderSpawnInfoNetSerializable>>>);
        }
    }
}
