use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithPurchase")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithPurchase", feature = "Oculus+Platform+MessageWithPurchase")]
    class MessageWithPurchase: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::Purchase>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::Purchase>;
            virtual(59) fn GetPurchase() -> __il::Gc<crate::Oculus::Platform::Models::Purchase>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
