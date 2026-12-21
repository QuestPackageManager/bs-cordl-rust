use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncSession")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncSession", feature = "Oculus+Platform+Models+NetSyncSession")]
    class NetSyncSession: __il::Il2CppObject {
        fields {
            pub ConnectionId: i64,
            pub Muted: bool,
            pub SessionId: u64,
            pub UserId: u64,
            pub VoipGroup: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
