use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Ray2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "Ray2D", feature = "UnityEngine+Ray2D")]
    struct Ray2D {
        implements {
            crate::System::IFormattable,
        }
        fields {
            pub m_Origin: crate::UnityEngine::Vector2,
            pub m_Direction: crate::UnityEngine::Vector2,
        }
        methods {
            inst fn GetPoint(distance: f32) -> crate::UnityEngine::Vector2;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2) = ".ctor";
            inst fn get_direction() -> crate::UnityEngine::Vector2;
            inst fn get_origin() -> crate::UnityEngine::Vector2;
        }
    }
}
