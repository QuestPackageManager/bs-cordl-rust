use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithRejoinDialogResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithRejoinDialogResult", feature = "Oculus+Platform+MessageWithRejoinDialogResult")]
    class MessageWithRejoinDialogResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::RejoinDialogResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::RejoinDialogResult>;
            virtual(62) fn GetRejoinDialogResult() -> __il::Gc<crate::Oculus::Platform::Models::RejoinDialogResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
