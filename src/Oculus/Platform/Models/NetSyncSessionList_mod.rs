use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncSessionList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncSessionList", feature = "Oculus+Platform+Models+NetSyncSessionList")]
    class NetSyncSessionList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncSession>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
