use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+ConstrainedPointSet")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "ConstrainedPointSet", feature = "UnityEngine+ProBuilder+Poly2Tri+ConstrainedPointSet")]
    class ConstrainedPointSet: crate::UnityEngine::ProBuilder::Poly2Tri::PointSet {
        fields {
            pub _EdgeIndex_k__BackingField: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New(points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>, index: __il::Gc<__il::Il2CppArray<i32>>);
            virtual(12) fn Prepare(tcx: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationContext>);
            inst fn _ctor(points: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationPoint>>>, index: __il::Gc<__il::Il2CppArray<i32>>) = ".ctor";
            inst fn get_EdgeIndex() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(11) fn get_TriangulationMode() -> crate::UnityEngine::ProBuilder::Poly2Tri::TriangulationMode;
            inst fn set_EdgeIndex(value: __il::Gc<__il::Il2CppArray<i32>>);
        }
    }
}
