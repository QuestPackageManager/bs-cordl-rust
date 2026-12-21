use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithLinkedAccountList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithLinkedAccountList", feature = "Oculus+Platform+MessageWithLinkedAccountList")]
    class MessageWithLinkedAccountList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::LinkedAccountList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::LinkedAccountList>;
            virtual(42) fn GetLinkedAccountList() -> __il::Gc<crate::Oculus::Platform::Models::LinkedAccountList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
