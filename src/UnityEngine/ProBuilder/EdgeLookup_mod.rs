use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+EdgeLookup")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "EdgeLookup", feature = "UnityEngine+ProBuilder+EdgeLookup")]
    struct EdgeLookup {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::EdgeLookup>,
        }
        fields {
            pub m_Local: crate::UnityEngine::ProBuilder::Edge,
            pub m_Common: crate::UnityEngine::ProBuilder::Edge,
        }
        methods {
            inst fn Equals_EdgeLookup0(other: crate::UnityEngine::ProBuilder::EdgeLookup) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            static fn GetEdgeLookup(edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::EdgeLookup>>;
            static fn GetEdgeLookupHashSet(edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::ProBuilder::EdgeLookup>>;
            virtual(2) fn GetHashCode() -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Edge_Edge0(common: crate::UnityEngine::ProBuilder::Edge, local: crate::UnityEngine::ProBuilder::Edge) = ".ctor";
            inst fn _ctor_i32_i32_i32_i32_1(cx: i32, cy: i32, x: i32, y: i32) = ".ctor";
            inst fn get_common() -> crate::UnityEngine::ProBuilder::Edge;
            inst fn get_local() -> crate::UnityEngine::ProBuilder::Edge;
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::EdgeLookup, b: crate::UnityEngine::ProBuilder::EdgeLookup) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::EdgeLookup, b: crate::UnityEngine::ProBuilder::EdgeLookup) -> bool;
            inst fn set_common(value: crate::UnityEngine::ProBuilder::Edge);
            inst fn set_local(value: crate::UnityEngine::ProBuilder::Edge);
        }
    }
}
