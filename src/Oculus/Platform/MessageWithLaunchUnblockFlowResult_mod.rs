use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLaunchUnblockFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLaunchUnblockFlowResult", feature = "Oculus+Platform+MessageWithLaunchUnblockFlowResult")]
    class MessageWithLaunchUnblockFlowResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchUnblockFlowResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LaunchUnblockFlowResult>;
            virtual(38) fn GetLaunchUnblockFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchUnblockFlowResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
