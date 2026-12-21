use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalScreenSpaceSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalScreenSpaceSettings", feature = "UnityEngine+Rendering+Universal+DecalScreenSpaceSettings")]
    class DecalScreenSpaceSettings: __il::Il2CppObject {
        fields {
            pub normalBlend: crate::UnityEngine::Rendering::Universal::DecalNormalBlend,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
