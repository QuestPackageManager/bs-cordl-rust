use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithNetSyncConnection")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithNetSyncConnection", feature = "Oculus+Platform+MessageWithNetSyncConnection")]
    class MessageWithNetSyncConnection: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncConnection>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::NetSyncConnection>;
            virtual(48) fn GetNetSyncConnection() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncConnection>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
