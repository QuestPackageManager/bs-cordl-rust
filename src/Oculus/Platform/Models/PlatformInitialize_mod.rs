use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PlatformInitialize")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PlatformInitialize", feature = "Oculus+Platform+Models+PlatformInitialize")]
    class PlatformInitialize: __il::Il2CppObject {
        fields {
            pub Result: crate::Oculus::Platform::PlatformInitializeResult,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
