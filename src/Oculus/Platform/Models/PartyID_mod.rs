use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+PartyID")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "PartyID", feature = "Oculus+Platform+Models+PartyID")]
    class PartyID: __il::Il2CppObject {
        fields {
            pub _cordl_ID: u64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
