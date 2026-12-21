use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithPurchaseList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithPurchaseList", feature = "Oculus+Platform+MessageWithPurchaseList")]
    class MessageWithPurchaseList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::PurchaseList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::PurchaseList>;
            virtual(60) fn GetPurchaseList() -> __il::Gc<crate::Oculus::Platform::Models::PurchaseList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
