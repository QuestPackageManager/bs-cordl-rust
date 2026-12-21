use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLaunchBlockFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLaunchBlockFlowResult", feature = "Oculus+Platform+MessageWithLaunchBlockFlowResult")]
    class MessageWithLaunchBlockFlowResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchBlockFlowResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LaunchBlockFlowResult>;
            virtual(34) fn GetLaunchBlockFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchBlockFlowResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
