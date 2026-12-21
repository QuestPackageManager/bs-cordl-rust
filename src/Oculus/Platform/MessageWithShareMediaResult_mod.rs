use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithShareMediaResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithShareMediaResult", feature = "Oculus+Platform+MessageWithShareMediaResult")]
    class MessageWithShareMediaResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::ShareMediaResult>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::ShareMediaResult>;
            virtual(65) fn GetShareMediaResult() -> __il::Gc<crate::Oculus::Platform::Models::ShareMediaResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
