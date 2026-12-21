use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithNetSyncSessionsChangedNotification")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithNetSyncSessionsChangedNotification", feature = "Oculus+Platform+MessageWithNetSyncSessionsChangedNotification")]
    class MessageWithNetSyncSessionsChangedNotification: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncSessionsChangedNotification>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionsChangedNotification>;
            virtual(50) fn GetNetSyncSessionsChangedNotification() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionsChangedNotification>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
