use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithProductList")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithProductList", feature = "Oculus+Platform+MessageWithProductList")]
    class MessageWithProductList: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::ProductList>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::ProductList>;
            virtual(58) fn GetProductList() -> __il::Gc<crate::Oculus::Platform::Models::ProductList>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
