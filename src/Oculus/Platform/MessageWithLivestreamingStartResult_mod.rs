use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLivestreamingStartResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLivestreamingStartResult", feature = "Oculus+Platform+MessageWithLivestreamingStartResult")]
    class MessageWithLivestreamingStartResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LivestreamingStartResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingStartResult>;
            virtual(44) fn GetLivestreamingStartResult() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingStartResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
