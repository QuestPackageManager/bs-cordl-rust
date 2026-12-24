use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILobbyGameStateControllerBase")]
cordl_type! {
    #[il2cpp("", "ILobbyGameStateControllerBase", feature = "ILobbyGameStateControllerBase")]
    interface ILobbyGameStateControllerBase, contract = ILobbyGameStateControllerBase_Methods {
        methods {
            virtual(0) fn Activate();
            virtual(1) fn Deactivate();
        }
    }
}
