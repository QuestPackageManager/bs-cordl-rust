use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ConnectedPlayerHelpers")]
cordl_type! {
    #[il2cpp("", "ConnectedPlayerHelpers", feature = "ConnectedPlayerHelpers")]
    class ConnectedPlayerHelpers: __il::Il2CppObject {
        methods {
            static fn HasFinishedLevel(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
            static fn IsActive(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
            static fn IsActiveOrFinished(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
            static fn IsFailed(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
            static fn WantsToPlayNextLevel(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
            static fn WasActiveAtLevelStart(connectedPlayer: __il::Gc<crate::GlobalNamespace::IConnectedPlayer>) -> bool;
        }
    }
}
