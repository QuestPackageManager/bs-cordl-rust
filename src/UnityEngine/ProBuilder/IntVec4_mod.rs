use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+IntVec4")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "IntVec4", feature = "UnityEngine+ProBuilder+IntVec4")]
    struct IntVec4 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::IntVec4>,
        }
        fields {
            pub value: crate::UnityEngine::Vector4,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject2(b: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_IntVec4_0(p: crate::UnityEngine::ProBuilder::IntVec4) -> bool = "Equals";
            inst fn Equals_Vector4_1(p: crate::UnityEngine::Vector4) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(vector: crate::UnityEngine::Vector4) = ".ctor";
            inst fn get_w() -> f32;
            inst fn get_x() -> f32;
            inst fn get_y() -> f32;
            inst fn get_z() -> f32;
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::IntVec4, b: crate::UnityEngine::ProBuilder::IntVec4) -> bool;
            static fn op_Implicit_IntVec4_0(p: crate::UnityEngine::ProBuilder::IntVec4) -> crate::UnityEngine::Vector4 = "op_Implicit";
            static fn op_Implicit_Vector4_1(p: crate::UnityEngine::Vector4) -> crate::UnityEngine::ProBuilder::IntVec4 = "op_Implicit";
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::IntVec4, b: crate::UnityEngine::ProBuilder::IntVec4) -> bool;
            static fn round(v: f32) -> i32;
        }
    }
}
