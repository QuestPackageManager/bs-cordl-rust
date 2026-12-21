use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Networking+PlayerConnection+MessageEventArgs")]
cordl_type! {
    #[il2cpp("UnityEngine.Networking.PlayerConnection", "MessageEventArgs", feature = "UnityEngine+Networking+PlayerConnection+MessageEventArgs")]
    class MessageEventArgs: __il::Il2CppObject {
        fields {
            pub playerId: i32,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
