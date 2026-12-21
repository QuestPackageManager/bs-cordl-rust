use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PurchaseList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PurchaseList", feature = "Oculus+Platform+Models+PurchaseList")]
    class PurchaseList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::Purchase>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
