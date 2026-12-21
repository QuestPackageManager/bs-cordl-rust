use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+Pid")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "Pid", feature = "Oculus+Platform+Models+Pid")]
    class Pid: __il::Il2CppObject {
        fields {
            pub Id: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
