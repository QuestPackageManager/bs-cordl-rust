use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLivestreamingStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLivestreamingStatus", feature = "Oculus+Platform+MessageWithLivestreamingStatus")]
    class MessageWithLivestreamingStatus: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LivestreamingStatus>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingStatus>;
            virtual(45) fn GetLivestreamingStatus() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingStatus>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
