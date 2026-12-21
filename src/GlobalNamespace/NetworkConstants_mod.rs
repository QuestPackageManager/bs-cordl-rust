use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NetworkConstants")]
cordl_type! {
    #[il2cpp("", "NetworkConstants", feature = "NetworkConstants")]
    class NetworkConstants: __il::Il2CppObject {
        consts {
            backgroundedState: &'static str = "backgrounded";
            kProtocolVersion: u32 = 9u32;
            playerState: &'static str = "player";
            spectatingState: &'static str = "spectating";
            terminatingState: &'static str = "terminating";
        }
    }
}
