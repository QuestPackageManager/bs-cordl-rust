use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+OrgScopedID")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "OrgScopedID", feature = "Oculus+Platform+Models+OrgScopedID")]
    class OrgScopedID: __il::Il2CppObject {
        fields {
            pub _cordl_ID: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
