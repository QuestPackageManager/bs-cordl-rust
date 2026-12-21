use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncConnection")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncConnection", feature = "Oculus+Platform+Models+NetSyncConnection")]
    class NetSyncConnection: __il::Il2CppObject {
        fields {
            pub ConnectionId: i64,
            pub DisconnectReason: crate::Oculus::Platform::NetSyncDisconnectReason,
            pub SessionId: u64,
            pub Status: crate::Oculus::Platform::NetSyncConnectionStatus,
            pub ZoneId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
