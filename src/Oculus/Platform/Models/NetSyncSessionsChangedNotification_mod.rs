use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncSessionsChangedNotification")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncSessionsChangedNotification", feature = "Oculus+Platform+Models+NetSyncSessionsChangedNotification")]
    class NetSyncSessionsChangedNotification: __il::Il2CppObject {
        fields {
            pub ConnectionId: i64,
            pub Sessions: __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionList>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
