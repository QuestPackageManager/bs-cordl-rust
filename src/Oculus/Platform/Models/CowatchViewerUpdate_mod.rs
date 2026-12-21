use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+CowatchViewerUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "CowatchViewerUpdate", feature = "Oculus+Platform+Models+CowatchViewerUpdate")]
    class CowatchViewerUpdate: __il::Il2CppObject {
        fields {
            pub DataList: __il::Gc<crate::Oculus::Platform::Models::CowatchViewerList>,
            pub Id: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
