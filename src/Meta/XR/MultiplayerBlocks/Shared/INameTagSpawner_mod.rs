use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+INameTagSpawner")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "INameTagSpawner", feature = "Meta+XR+MultiplayerBlocks+Shared+INameTagSpawner")]
    interface INameTagSpawner, contract = INameTagSpawner_Methods {
        methods {
            virtual(1) fn Spawn(playerName: __il::Gc<__il::Il2CppString>);
            virtual(0) fn get_IsConnected() -> bool;
        }
    }
}
