use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerDisappearingArrowController")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerDisappearingArrowController", feature = "MultiplayerConnectedPlayerDisappearingArrowController")]
    class MultiplayerConnectedPlayerDisappearingArrowController: crate::GlobalNamespace::DisappearingArrowControllerBase_1<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>>, marker = UnityObject {
        fields {
            pub _gameNoteController: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_gameNoteController() -> __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerGameNoteController>;
        }
    }
}
