use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLivestreamingApplicationStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLivestreamingApplicationStatus", feature = "Oculus+Platform+MessageWithLivestreamingApplicationStatus")]
    class MessageWithLivestreamingApplicationStatus: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LivestreamingApplicationStatus>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingApplicationStatus>;
            virtual(43) fn GetLivestreamingApplicationStatus() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingApplicationStatus>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
