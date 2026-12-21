use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SecondarySpriteTexture")]
cordl_type! {
    #[il2cpp("UnityEngine", "SecondarySpriteTexture", feature = "UnityEngine+SecondarySpriteTexture")]
    struct SecondarySpriteTexture {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::SecondarySpriteTexture>,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub texture: __il::Gc<crate::UnityEngine::Texture2D>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_SecondarySpriteTexture0(other: crate::UnityEngine::SecondarySpriteTexture) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn op_Equality(lhs: crate::UnityEngine::SecondarySpriteTexture, rhs: crate::UnityEngine::SecondarySpriteTexture) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::SecondarySpriteTexture, rhs: crate::UnityEngine::SecondarySpriteTexture) -> bool;
        }
    }
}
