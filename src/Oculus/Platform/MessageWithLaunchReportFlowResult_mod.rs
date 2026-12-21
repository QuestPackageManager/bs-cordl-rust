use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLaunchReportFlowResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLaunchReportFlowResult", feature = "Oculus+Platform+MessageWithLaunchReportFlowResult")]
    class MessageWithLaunchReportFlowResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LaunchReportFlowResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LaunchReportFlowResult>;
            virtual(37) fn GetLaunchReportFlowResult() -> __il::Gc<crate::Oculus::Platform::Models::LaunchReportFlowResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
