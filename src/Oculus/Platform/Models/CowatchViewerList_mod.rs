use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+CowatchViewerList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "CowatchViewerList", feature = "Oculus+Platform+Models+CowatchViewerList")]
    class CowatchViewerList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::CowatchViewer>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
