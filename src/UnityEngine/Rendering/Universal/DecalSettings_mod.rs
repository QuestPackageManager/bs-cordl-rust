use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalSettings", feature = "UnityEngine+Rendering+Universal+DecalSettings")]
    class DecalSettings: __il::Il2CppObject {
        fields {
            pub technique: crate::UnityEngine::Rendering::Universal::DecalTechniqueOption,
            pub maxDrawDistance: f32,
            pub decalLayers: bool,
            pub dBufferSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DBufferSettings>,
            pub screenSpaceSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalScreenSpaceSettings>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
