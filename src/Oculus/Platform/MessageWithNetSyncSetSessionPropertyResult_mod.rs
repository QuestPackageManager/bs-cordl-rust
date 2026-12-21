use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithNetSyncSetSessionPropertyResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithNetSyncSetSessionPropertyResult", feature = "Oculus+Platform+MessageWithNetSyncSetSessionPropertyResult")]
    class MessageWithNetSyncSetSessionPropertyResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncSetSessionPropertyResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSetSessionPropertyResult>;
            virtual(51) fn GetNetSyncSetSessionPropertyResult() -> __il::Gc<crate::Oculus::Platform::Models::NetSyncSetSessionPropertyResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
