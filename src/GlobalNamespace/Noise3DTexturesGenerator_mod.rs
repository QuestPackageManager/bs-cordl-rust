use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Noise3DTexturesGenerator")]
cordl_type! {
    #[il2cpp("", "Noise3DTexturesGenerator", feature = "Noise3DTexturesGenerator")]
    class Noise3DTexturesGenerator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::Noise3DTexturesGenerator_MaterialTextureParamsCouple>>,
        }
        types {
            #[cfg(feature = "Noise3DTexturesGenerator+MaterialPropertyNameCouple")]
            pub MaterialPropertyNameCouple = crate::GlobalNamespace::Noise3DTexturesGenerator_MaterialPropertyNameCouple;
            #[cfg(feature = "Noise3DTexturesGenerator+MaterialTextureParamsCouple")]
            pub MaterialTextureParamsCouple = crate::GlobalNamespace::Noise3DTexturesGenerator_MaterialTextureParamsCouple;
        }
        methods {
            inst fn Awake();
            static fn CreateNoisePixels(width: i32, height: i32, depth: i32, scale: f32, repeat: i32, contrast: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Noise3DTexturesGenerator+MaterialPropertyNameCouple")]
cordl_type! {
    #[il2cpp("", "Noise3DTexturesGenerator/MaterialPropertyNameCouple", feature = "Noise3DTexturesGenerator+MaterialPropertyNameCouple")]
    struct Noise3DTexturesGenerator_MaterialPropertyNameCouple {
        fields {
            pub texturePropertyName: __il::Gc<__il::Il2CppString>,
            pub material: __il::Gc<crate::UnityEngine::Material>,
        }
    }
}
#[cfg(feature = "cordl_class_Noise3DTexturesGenerator+MaterialTextureParamsCouple")]
cordl_type! {
    #[il2cpp("", "Noise3DTexturesGenerator/MaterialTextureParamsCouple", feature = "Noise3DTexturesGenerator+MaterialTextureParamsCouple")]
    struct Noise3DTexturesGenerator_MaterialTextureParamsCouple {
        fields {
            pub globalPropertyName: __il::Gc<__il::Il2CppString>,
            pub materialPropertyNameCouples: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::Noise3DTexturesGenerator_MaterialPropertyNameCouple>>,
        }
    }
}
