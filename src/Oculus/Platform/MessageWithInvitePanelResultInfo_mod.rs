use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithInvitePanelResultInfo")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithInvitePanelResultInfo", feature = "Oculus+Platform+MessageWithInvitePanelResultInfo")]
    class MessageWithInvitePanelResultInfo: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::InvitePanelResultInfo>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::InvitePanelResultInfo>;
            virtual(33) fn GetInvitePanelResultInfo() -> __il::Gc<crate::Oculus::Platform::Models::InvitePanelResultInfo>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
