use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderTagId")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderTagId", feature = "UnityEngine+Rendering+ShaderTagId")]
    struct ShaderTagId {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::ShaderTagId>,
        }
        fields {
            pub m_Id: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ShaderTagId1(other: crate::UnityEngine::Rendering::ShaderTagId) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_id() -> i32;
            static fn op_Equality(tag1: crate::UnityEngine::Rendering::ShaderTagId, tag2: crate::UnityEngine::Rendering::ShaderTagId) -> bool;
            static fn op_Inequality(tag1: crate::UnityEngine::Rendering::ShaderTagId, tag2: crate::UnityEngine::Rendering::ShaderTagId) -> bool;
            inst fn set_id(value: i32);
        }
    }
}
