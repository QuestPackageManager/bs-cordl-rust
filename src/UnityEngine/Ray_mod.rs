use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Ray")]
cordl_type! {
    #[il2cpp("UnityEngine", "Ray", feature = "UnityEngine+Ray")]
    struct Ray {
        implements {
            crate::System::IFormattable,
        }
        fields {
            pub m_Origin: crate::UnityEngine::Vector3,
            pub m_Direction: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn GetPoint(distance: f32) -> crate::UnityEngine::Vector3;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(origin: crate::UnityEngine::Vector3, direction: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_direction() -> crate::UnityEngine::Vector3;
            inst fn get_origin() -> crate::UnityEngine::Vector3;
            inst fn set_direction(value: crate::UnityEngine::Vector3);
            inst fn set_origin(value: crate::UnityEngine::Vector3);
        }
    }
}
