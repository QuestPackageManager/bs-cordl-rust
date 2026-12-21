use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+SdkAccountList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "SdkAccountList", feature = "Oculus+Platform+Models+SdkAccountList")]
    class SdkAccountList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::SdkAccount>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
