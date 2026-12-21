use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AssetDetailsList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AssetDetailsList", feature = "Oculus+Platform+Models+AssetDetailsList")]
    class AssetDetailsList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetails>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
