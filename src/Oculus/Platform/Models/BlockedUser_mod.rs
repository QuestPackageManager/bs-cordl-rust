use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+BlockedUser")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "BlockedUser", feature = "Oculus+Platform+Models+BlockedUser")]
    class BlockedUser: __il::Il2CppObject {
        fields {
            pub Id: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
