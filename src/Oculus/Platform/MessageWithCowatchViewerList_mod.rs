use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithCowatchViewerList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithCowatchViewerList", feature = "Oculus+Platform+MessageWithCowatchViewerList")]
    class MessageWithCowatchViewerList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>> {
        methods {
            virtual(27) fn GetCowatchViewerList() -> __il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
