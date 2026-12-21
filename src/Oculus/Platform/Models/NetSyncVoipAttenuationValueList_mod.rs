use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncVoipAttenuationValueList")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncVoipAttenuationValueList", feature = "Oculus+Platform+Models+NetSyncVoipAttenuationValueList")]
    class NetSyncVoipAttenuationValueList: crate::Oculus::Platform::Models::DeserializableList_1<__il::Gc<crate::Oculus::Platform::Models::NetSyncVoipAttenuationValue>> {
        methods {
            ctor fn New(a: crate::System::IntPtr);
            inst fn _ctor(a: crate::System::IntPtr) = ".ctor";
        }
    }
}
