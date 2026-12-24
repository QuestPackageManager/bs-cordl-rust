use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerSessionManager_4")]
cordl_type! {
    #[il2cpp("", "IMultiplayerSessionManager`4", feature = "IMultiplayerSessionManager_4")]
    interface IMultiplayerSessionManager_4<TConnectedPlayerManager, TConnectedPlayer, TConnectedPlayerImpl, TGameSpecificIdentityData>, contract = IMultiplayerSessionManager_4_Methods {
        implements {
            crate::GlobalNamespace::IMultiplayerSessionManager_1<TConnectedPlayer>,
        }
        methods {
            virtual(0) fn StartSession(connectedPlayerManager: TConnectedPlayerManager, multiplayerSessionInitializer: __il::Gc<crate::GlobalNamespace::IMultiplayerSessionManager_1_IMultiplayerSessionInitializer<TConnectedPlayer>>);
        }
    }
}
