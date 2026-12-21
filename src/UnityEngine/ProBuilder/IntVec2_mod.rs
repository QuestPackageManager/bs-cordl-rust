use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+IntVec2")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "IntVec2", feature = "UnityEngine+ProBuilder+IntVec2")]
    struct IntVec2 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::IntVec2>,
        }
        fields {
            pub value: crate::UnityEngine::Vector2,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject2(b: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_IntVec2_0(p: crate::UnityEngine::ProBuilder::IntVec2) -> bool = "Equals";
            inst fn Equals_Vector2_1(p: crate::UnityEngine::Vector2) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(vector: crate::UnityEngine::Vector2) = ".ctor";
            inst fn get_x() -> f32;
            inst fn get_y() -> f32;
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::IntVec2, b: crate::UnityEngine::ProBuilder::IntVec2) -> bool;
            static fn op_Implicit_IntVec2_0(p: crate::UnityEngine::ProBuilder::IntVec2) -> crate::UnityEngine::Vector2 = "op_Implicit";
            static fn op_Implicit_Vector2_1(p: crate::UnityEngine::Vector2) -> crate::UnityEngine::ProBuilder::IntVec2 = "op_Implicit";
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::IntVec2, b: crate::UnityEngine::ProBuilder::IntVec2) -> bool;
            static fn round(v: f32) -> i32;
        }
    }
}
