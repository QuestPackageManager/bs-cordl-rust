use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+InstalledApplicationList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "InstalledApplicationList", feature = "Oculus+Platform+Models+InstalledApplicationList")]
    class InstalledApplicationList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::InstalledApplication>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
