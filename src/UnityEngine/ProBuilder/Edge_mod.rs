use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Edge")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Edge", feature = "UnityEngine+ProBuilder+Edge")]
    struct Edge {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::ProBuilder::Edge>,
        }
        fields {
            pub a: i32,
            pub b: i32,
        }
        methods {
            static fn Add(a: crate::UnityEngine::ProBuilder::Edge, b: crate::UnityEngine::ProBuilder::Edge) -> crate::UnityEngine::ProBuilder::Edge;
            inst fn Contains_Edge1(other: crate::UnityEngine::ProBuilder::Edge) -> bool = "Contains";
            inst fn Contains_i32_0(index: i32) -> bool = "Contains";
            inst fn Contains_i32_Dictionary_2_2(index: i32, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> bool = "Contains";
            inst fn Equals_Edge0(other: crate::UnityEngine::ProBuilder::Edge) -> bool = "Equals";
            inst fn Equals_Edge_Dictionary_2_2(other: crate::UnityEngine::ProBuilder::Edge, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetIndices(edges: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::ProBuilder::Edge>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn IsValid() -> bool;
            static fn Subtract(a: crate::UnityEngine::ProBuilder::Edge, b: crate::UnityEngine::ProBuilder::Edge) -> crate::UnityEngine::ProBuilder::Edge;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(a: i32, b: i32) = ".ctor";
            static fn op_Addition_Edge0(a: crate::UnityEngine::ProBuilder::Edge, b: crate::UnityEngine::ProBuilder::Edge) -> crate::UnityEngine::ProBuilder::Edge = "op_Addition";
            static fn op_Addition_i32_1(a: crate::UnityEngine::ProBuilder::Edge, b: i32) -> crate::UnityEngine::ProBuilder::Edge = "op_Addition";
            static fn op_Equality(a: crate::UnityEngine::ProBuilder::Edge, b: crate::UnityEngine::ProBuilder::Edge) -> bool;
            static fn op_Inequality(a: crate::UnityEngine::ProBuilder::Edge, b: crate::UnityEngine::ProBuilder::Edge) -> bool;
            static fn op_Subtraction_Edge0(a: crate::UnityEngine::ProBuilder::Edge, b: crate::UnityEngine::ProBuilder::Edge) -> crate::UnityEngine::ProBuilder::Edge = "op_Subtraction";
            static fn op_Subtraction_i32_1(a: crate::UnityEngine::ProBuilder::Edge, b: i32) -> crate::UnityEngine::ProBuilder::Edge = "op_Subtraction";
        }
    }
}
