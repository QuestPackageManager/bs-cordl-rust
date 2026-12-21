use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLaunchFriendRequestFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLaunchFriendRequestFlowResult", feature = "Oculus+Platform+MessageWithLaunchFriendRequestFlowResult")]
    class MessageWithLaunchFriendRequestFlowResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchFriendRequestFlowResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LaunchFriendRequestFlowResult>;
            virtual(35) fn GetLaunchFriendRequestFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchFriendRequestFlowResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
