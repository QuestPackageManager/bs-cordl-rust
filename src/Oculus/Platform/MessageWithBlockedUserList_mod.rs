use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithBlockedUserList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithBlockedUserList", feature = "Oculus+Platform+MessageWithBlockedUserList")]
    class MessageWithBlockedUserList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::BlockedUserList>> {
        methods {
            virtual(22) fn GetBlockedUserList() -> __il::Gc<crate::Oculus::Platform::Models::BlockedUserList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::BlockedUserList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
