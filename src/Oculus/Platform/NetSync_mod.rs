use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+NetSync")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "NetSync", feature = "Oculus+Platform+NetSync")]
    class NetSync: __il::Il2CppObject {
        methods {
            static fn SetConnectionStatusChangedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::NetSyncConnection>>>);
            static fn SetSessionsChangedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::NetSyncSessionsChangedNotification>>>);
        }
    }
}
