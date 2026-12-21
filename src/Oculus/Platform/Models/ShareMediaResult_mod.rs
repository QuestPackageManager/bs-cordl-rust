use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+ShareMediaResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "ShareMediaResult", feature = "Oculus+Platform+Models+ShareMediaResult")]
    class ShareMediaResult: __il::Il2CppObject {
        fields {
            pub Status: crate::Oculus::Platform::ShareMediaStatus,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
