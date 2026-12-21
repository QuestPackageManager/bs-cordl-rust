use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncSetSessionPropertyResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncSetSessionPropertyResult", feature = "Oculus+Platform+Models+NetSyncSetSessionPropertyResult")]
    class NetSyncSetSessionPropertyResult: __il::Il2CppObject {
        fields {
            pub Session: __il::Gc<crate::Oculus::Platform::Models::NetSyncSession>,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
