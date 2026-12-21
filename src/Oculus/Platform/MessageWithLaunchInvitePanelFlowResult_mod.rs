use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLaunchInvitePanelFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLaunchInvitePanelFlowResult", feature = "Oculus+Platform+MessageWithLaunchInvitePanelFlowResult")]
    class MessageWithLaunchInvitePanelFlowResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>;
            virtual(36) fn GetLaunchInvitePanelFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchInvitePanelFlowResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
