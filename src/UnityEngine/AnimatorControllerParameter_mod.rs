use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimatorControllerParameter")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimatorControllerParameter", feature = "UnityEngine+AnimatorControllerParameter")]
    class AnimatorControllerParameter: __il::Il2CppObject {
        fields {
            pub m_Name: __il::Gc<__il::Il2CppString>,
            pub m_Type: crate::UnityEngine::AnimatorControllerParameterType,
            pub m_DefaultFloat: f32,
            pub m_DefaultInt: i32,
            pub m_DefaultBool: bool,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
