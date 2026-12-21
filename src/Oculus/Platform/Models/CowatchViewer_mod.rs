use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+CowatchViewer")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "CowatchViewer", feature = "Oculus+Platform+Models+CowatchViewer")]
    class CowatchViewer: __il::Il2CppObject {
        fields {
            pub Data: __il::Gc<__il::Il2CppString>,
            pub Id: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
