use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+IntVec3")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "IntVec3", feature = "UnityEngine+ProBuilder+IntVec3")]
    struct IntVec3 {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::IntVec3>,
        }
        fields {
            pub value: crate::UnityEngine::Vector3,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject2(b: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_IntVec3_0(p: crate::UnityEngine::ProBuilder::IntVec3) -> bool = "Equals";
            inst fn Equals_Vector3_1(p: crate::UnityEngine::Vector3) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(vector: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_x() -> f32;
            inst fn get_y() -> f32;
            inst fn get_z() -> f32;
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::IntVec3, b: crate::UnityEngine::ProBuilder::IntVec3) -> bool;
            static fn op_Implicit_IntVec3_0(p: crate::UnityEngine::ProBuilder::IntVec3) -> crate::UnityEngine::Vector3 = "op_Implicit";
            static fn op_Implicit_Vector3_1(p: crate::UnityEngine::Vector3) -> crate::UnityEngine::ProBuilder::IntVec3 = "op_Implicit";
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::IntVec3, b: crate::UnityEngine::ProBuilder::IntVec3) -> bool;
            static fn round(v: f32) -> i32;
        }
    }
}
