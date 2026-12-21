use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BoundsInt")]
cordl_type! {
    #[il2cpp("UnityEngine", "BoundsInt", feature = "UnityEngine+BoundsInt")]
    struct BoundsInt {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::BoundsInt>,
            crate::System::IFormattable,
        }
        fields {
            pub m_Position: crate::UnityEngine::Vector3Int,
            pub m_Size: crate::UnityEngine::Vector3Int,
        }
        methods {
            inst fn Equals_BoundsInt1(other: crate::UnityEngine::BoundsInt) -> bool = "Equals";
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::BoundsInt>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(position: crate::UnityEngine::Vector3Int, _cordl_size: crate::UnityEngine::Vector3Int) = ".ctor";
            inst fn get_position() -> crate::UnityEngine::Vector3Int;
            inst fn get_size() -> crate::UnityEngine::Vector3Int;
            inst fn set_position(value: crate::UnityEngine::Vector3Int);
            inst fn set_size(value: crate::UnityEngine::Vector3Int);
        }
    }
}
