use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+EntityId")]
cordl_type! {
    #[il2cpp("UnityEngine", "EntityId", feature = "UnityEngine+EntityId")]
    struct EntityId {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::EntityId>,
            crate::System::IEquatable_1<crate::UnityEngine::EntityId>,
        }
        fields {
            pub m_Data: i32,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::EntityId) -> i32;
            inst fn Equals_EntityId1(other: crate::UnityEngine::EntityId) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn From(input: i32) -> crate::UnityEngine::EntityId;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn get_None() -> crate::UnityEngine::EntityId;
            static fn op_Equality(left: crate::UnityEngine::EntityId, right: crate::UnityEngine::EntityId) -> bool;
            static fn op_GreaterThan(left: crate::UnityEngine::EntityId, right: crate::UnityEngine::EntityId) -> bool;
            static fn op_GreaterThanOrEqual(left: crate::UnityEngine::EntityId, right: crate::UnityEngine::EntityId) -> bool;
            static fn op_Implicit_EntityId0(entityId: crate::UnityEngine::EntityId) -> i32 = "op_Implicit";
            static fn op_Implicit_i32_1(intValue: i32) -> crate::UnityEngine::EntityId = "op_Implicit";
            static fn op_Inequality(left: crate::UnityEngine::EntityId, right: crate::UnityEngine::EntityId) -> bool;
            static fn op_LessThan(left: crate::UnityEngine::EntityId, right: crate::UnityEngine::EntityId) -> bool;
            static fn op_LessThanOrEqual(left: crate::UnityEngine::EntityId, right: crate::UnityEngine::EntityId) -> bool;
        }
    }
}
