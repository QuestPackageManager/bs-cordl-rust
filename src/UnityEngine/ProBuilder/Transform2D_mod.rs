use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Transform2D")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Transform2D", feature = "UnityEngine+ProBuilder+Transform2D")]
    class Transform2D: __il::Il2CppObject {
        fields {
            pub position: crate::UnityEngine::Vector2,
            pub rotation: f32,
            pub scale: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New(position: crate::UnityEngine::Vector2, rotation: f32, scale: crate::UnityEngine::Vector2);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TransformPoint(p: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn _ctor(position: crate::UnityEngine::Vector2, rotation: f32, scale: crate::UnityEngine::Vector2) = ".ctor";
        }
    }
}
