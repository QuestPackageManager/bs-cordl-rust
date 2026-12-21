use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DBufferSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DBufferSettings", feature = "UnityEngine+Rendering+Universal+DBufferSettings")]
    class DBufferSettings: __il::Il2CppObject {
        fields {
            pub surfaceData: crate::UnityEngine::Rendering::Universal::DecalSurfaceData,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
