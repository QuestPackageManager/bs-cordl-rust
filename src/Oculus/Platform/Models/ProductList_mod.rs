use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ProductList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ProductList", feature = "Oculus+Platform+Models+ProductList")]
    class ProductList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::Product>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
