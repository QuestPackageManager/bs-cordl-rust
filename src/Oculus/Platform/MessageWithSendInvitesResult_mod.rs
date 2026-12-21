use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithSendInvitesResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithSendInvitesResult", feature = "Oculus+Platform+MessageWithSendInvitesResult")]
    class MessageWithSendInvitesResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::SendInvitesResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::SendInvitesResult>;
            virtual(64) fn GetSendInvitesResult() -> __il::Gc<crate::Oculus::Platform::Models::SendInvitesResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
