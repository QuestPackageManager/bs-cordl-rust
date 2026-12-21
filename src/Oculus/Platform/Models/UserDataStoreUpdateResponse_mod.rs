use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+UserDataStoreUpdateResponse")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "UserDataStoreUpdateResponse", feature = "Oculus+Platform+Models+UserDataStoreUpdateResponse")]
    class UserDataStoreUpdateResponse: __il::Il2CppObject {
        fields {
            pub Success: bool,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
