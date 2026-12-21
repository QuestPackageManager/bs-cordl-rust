use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+UserProof")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "UserProof", feature = "Oculus+Platform+Models+UserProof")]
    class UserProof: __il::Il2CppObject {
        fields {
            pub Value: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
