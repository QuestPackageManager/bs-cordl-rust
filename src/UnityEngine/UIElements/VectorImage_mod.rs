use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VectorImage")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VectorImage", feature = "UnityEngine+UIElements+VectorImage")]
    class VectorImage: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub version: i32,
            pub atlas: __il::Gc<crate::UnityEngine::Texture2D>,
            pub vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::VectorImageVertex>>,
            pub indices: __il::Gc<__il::Il2CppArray<u16>>,
            pub settings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::GradientSettings>>,
            pub _cordl_size: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            inst fn get_height() -> f32;
            inst fn get_width() -> f32;
        }
    }
}
