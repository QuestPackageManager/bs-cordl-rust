use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+ObjectId")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "ObjectId", feature = "UnityEngine+Timeline+ObjectId")]
    struct ObjectId, default = zeroed {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::Timeline::ObjectId>,
            crate::System::IEquatable_1<crate::UnityEngine::Timeline::ObjectId>,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            unsafe fn m_Data, set_m_Data: crate::UnityEngine::EntityId = 0x0;
            safe fn m_IntData, set_m_IntData: i32 = 0x0;
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::Timeline::ObjectId) -> i32;
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_ObjectId1(other: crate::UnityEngine::Timeline::ObjectId) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(data: crate::UnityEngine::EntityId) = ".ctor";
            static fn op_Equality(left: crate::UnityEngine::Timeline::ObjectId, right: crate::UnityEngine::Timeline::ObjectId) -> bool;
            static fn op_GreaterThan(left: crate::UnityEngine::Timeline::ObjectId, right: crate::UnityEngine::Timeline::ObjectId) -> bool;
            static fn op_GreaterThanOrEqual(left: crate::UnityEngine::Timeline::ObjectId, right: crate::UnityEngine::Timeline::ObjectId) -> bool;
            static fn op_Implicit_EntityId0(entityId: crate::UnityEngine::EntityId) -> crate::UnityEngine::Timeline::ObjectId = "op_Implicit";
            static fn op_Implicit_ObjectId1(objectId: crate::UnityEngine::Timeline::ObjectId) -> crate::UnityEngine::EntityId = "op_Implicit";
            static fn op_Implicit_ObjectId2(objectId: crate::UnityEngine::Timeline::ObjectId) -> i32 = "op_Implicit";
            static fn op_Implicit_i32_3(instanceId: i32) -> crate::UnityEngine::Timeline::ObjectId = "op_Implicit";
            static fn op_Inequality(left: crate::UnityEngine::Timeline::ObjectId, right: crate::UnityEngine::Timeline::ObjectId) -> bool;
            static fn op_LessThan(left: crate::UnityEngine::Timeline::ObjectId, right: crate::UnityEngine::Timeline::ObjectId) -> bool;
            static fn op_LessThanOrEqual(left: crate::UnityEngine::Timeline::ObjectId, right: crate::UnityEngine::Timeline::ObjectId) -> bool;
        }
    }
}
