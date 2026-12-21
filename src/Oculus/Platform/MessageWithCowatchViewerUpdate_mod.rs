use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithCowatchViewerUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithCowatchViewerUpdate", feature = "Oculus+Platform+MessageWithCowatchViewerUpdate")]
    class MessageWithCowatchViewerUpdate: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::CowatchViewerUpdate>> {
        methods {
            virtual(28) fn GetCowatchViewerUpdate() -> __il::Gc<crate::Oculus::Platform::Models::CowatchViewerUpdate>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::CowatchViewerUpdate>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
