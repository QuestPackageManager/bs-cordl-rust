use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+LightmapData")]
cordl_type! {
    #[il2cpp("UnityEngine", "LightmapData", feature = "UnityEngine+LightmapData")]
    class LightmapData: __il::Il2CppObject {
        fields {
            pub m_Light: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_Dir: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_ShadowMask: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
