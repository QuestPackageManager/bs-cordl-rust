use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MaterialPropertyValue")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MaterialPropertyValue", feature = "UnityEngine+UIElements+MaterialPropertyValue")]
    struct MaterialPropertyValue {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::UIElements::MaterialPropertyValue>,
        }
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub _cordl_type: crate::UnityEngine::UIElements::MaterialPropertyValueType,
            pub packedValue: crate::UnityEngine::Vector4,
            pub textureValue: __il::Gc<crate::UnityEngine::Texture>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_MaterialPropertyValue1(other: crate::UnityEngine::UIElements::MaterialPropertyValue) -> bool = "Equals";
            inst fn GetColor() -> crate::UnityEngine::Color;
            inst fn GetFloat() -> f32;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetVector() -> crate::UnityEngine::Vector4;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn op_Inequality(lhs: crate::UnityEngine::UIElements::MaterialPropertyValue, rhs: crate::UnityEngine::UIElements::MaterialPropertyValue) -> bool;
        }
    }
}
