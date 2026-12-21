use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+LinkedAccountList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "LinkedAccountList", feature = "Oculus+Platform+Models+LinkedAccountList")]
    class LinkedAccountList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::LinkedAccount>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
