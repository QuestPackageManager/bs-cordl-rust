use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarAdapter+AvatarEditor+AvatarEditHistory")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarAdapter.AvatarEditor", "AvatarEditHistory", feature = "BeatSaber+BeatAvatarAdapter+AvatarEditor+AvatarEditHistory")]
    class AvatarEditHistory: __il::Il2CppObject {
        fields {
            pub disableNextSnapshotOverride: bool,
            pub _snapShots: __il::Gc<crate::System::Collections::Generic::List_1<crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::EditAvatarHistorySnapshot>>,
            pub _currentDataId: i32,
        }
        methods {
            inst fn Clear();
            ctor fn New();
            inst fn Redo();
            inst fn Undo();
            inst fn UpdateEditHistory(avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>, avatarEditPart: crate::BeatSaber::BeatAvatarSDK::AvatarPart);
            inst fn _ctor() = ".ctor";
            inst fn get_currentSnapShot() -> crate::BeatSaber::BeatAvatarAdapter::AvatarEditor::EditAvatarHistorySnapshot;
            inst fn get_lastEditedPart() -> crate::BeatSaber::BeatAvatarSDK::AvatarPart;
            inst fn get_redoAvailable() -> bool;
            inst fn get_undoAvailable() -> bool;
        }
    }
}
