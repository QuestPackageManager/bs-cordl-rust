use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithHttpTransferUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithHttpTransferUpdate", feature = "Oculus+Platform+MessageWithHttpTransferUpdate")]
    class MessageWithHttpTransferUpdate: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::HttpTransferUpdate>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::HttpTransferUpdate>;
            virtual(5) fn GetHttpTransferUpdate() -> __il::Gc<crate::Oculus::Platform::Models::HttpTransferUpdate>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
