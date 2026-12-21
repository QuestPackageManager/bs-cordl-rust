use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+CowatchingState")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "CowatchingState", feature = "Oculus+Platform+Models+CowatchingState")]
    class CowatchingState: __il::Il2CppObject {
        fields {
            pub InSession: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
