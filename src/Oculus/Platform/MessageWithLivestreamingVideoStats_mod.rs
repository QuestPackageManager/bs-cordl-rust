use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLivestreamingVideoStats")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLivestreamingVideoStats", feature = "Oculus+Platform+MessageWithLivestreamingVideoStats")]
    class MessageWithLivestreamingVideoStats: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LivestreamingVideoStats>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingVideoStats>;
            virtual(46) fn GetLivestreamingVideoStats() -> __il::Gc<crate::Oculus::Platform::Models::LivestreamingVideoStats>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
