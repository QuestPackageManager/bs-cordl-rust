use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithNetSyncSessionList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithNetSyncSessionList", feature = "Oculus+Platform+MessageWithNetSyncSessionList")]
    class MessageWithNetSyncSessionList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncSessionList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionList>;
            virtual(49) fn GetNetSyncSessionList() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSessionList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
