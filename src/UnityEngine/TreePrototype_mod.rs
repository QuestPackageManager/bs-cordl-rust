use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TreePrototype")]
cordl_type! {
    #[il2cpp("UnityEngine", "TreePrototype", feature = "UnityEngine+TreePrototype")]
    class TreePrototype: __il::Il2CppObject {
        fields {
            pub m_Prefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub m_BendFactor: f32,
            pub m_NavMeshLod: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_TreePrototype1(other: __il::Gc<crate::UnityEngine::TreePrototype>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bendFactor() -> f32;
            inst fn get_navMeshLod() -> i32;
            inst fn get_prefab() -> __il::Gc<crate::UnityEngine::GameObject>;
        }
    }
}
