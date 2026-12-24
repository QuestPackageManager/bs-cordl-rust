use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+IAvatarBehaviour")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "IAvatarBehaviour", feature = "Meta+XR+MultiplayerBlocks+Shared+IAvatarBehaviour")]
    interface IAvatarBehaviour, contract = IAvatarBehaviour_Methods {
        methods {
            virtual(3) fn ReceiveStreamData(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(2) fn get_HasInputAuthority() -> bool;
            virtual(1) fn get_LocalAvatarIndex() -> i32;
            virtual(0) fn get_OculusId() -> u64;
        }
    }
}
