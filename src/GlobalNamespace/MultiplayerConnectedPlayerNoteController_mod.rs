use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerNoteController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerNoteController", feature = "MultiplayerConnectedPlayerNoteController")]
    class MultiplayerConnectedPlayerNoteController: crate::GlobalNamespace::NoteController, marker = UnityObject {
        fields {
            pub _visualsWrapperGo: __il::Gc<crate::UnityEngine::GameObject>,
        }
        methods {
            virtual(22) fn HiddenStateDidChange(hide: bool);
            ctor fn New();
            virtual(23) fn Pause(pause: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
