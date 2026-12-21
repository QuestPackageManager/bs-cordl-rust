use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPlacementErrorCodeMethods")]
cordl_type! {
    #[il2cpp("", "MultiplayerPlacementErrorCodeMethods", feature = "MultiplayerPlacementErrorCodeMethods")]
    class MultiplayerPlacementErrorCodeMethods: __il::Il2CppObject {
        methods {
            static fn ToConnectionFailedReason(errorCode: crate::GlobalNamespace::MultiplayerPlacementErrorCode) -> crate::GlobalNamespace::ConnectionFailedReason;
        }
    }
}
