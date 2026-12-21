use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+NetSyncVoipAttenuationValue")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "NetSyncVoipAttenuationValue", feature = "Oculus+Platform+Models+NetSyncVoipAttenuationValue")]
    class NetSyncVoipAttenuationValue: __il::Il2CppObject {
        fields {
            pub Decibels: f32,
            pub Distance: f32,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
