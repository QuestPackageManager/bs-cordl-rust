use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRMRAudioFilter")]
cordl_type! {
    #[il2cpp("", "OVRMRAudioFilter", feature = "OVRMRAudioFilter")]
    class OVRMRAudioFilter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub running: bool,
            pub composition: __il::Gc<crate::GlobalNamespace::OVRExternalComposition>,
        }
        methods {
            ctor fn New();
            inst fn OnAudioFilterRead(data: __il::Gc<__il::Il2CppArray<f32>>, channels: i32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
