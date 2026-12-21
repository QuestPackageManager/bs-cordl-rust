use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+TriangulationPoint")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "TriangulationPoint", feature = "UnityEngine+ProBuilder+Poly2Tri+TriangulationPoint")]
    class TriangulationPoint: __il::Il2CppObject {
        fields {
            pub _Edges_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>>>,
            pub X: f64,
            pub Y: f64,
            pub Index: i32,
        }
        consts {
            INSERTED_INDEX: i32 = -1i32;
            INVALID_INDEX: i32 = -2i32;
        }
        methods {
            inst fn AddEdge(e: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>);
            ctor fn New(x: f64, y: f64, index: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(x: f64, y: f64, index: i32) = ".ctor";
            inst fn get_Edges() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>>>;
            inst fn get_HasEdges() -> bool;
            inst fn get_Xf() -> f32;
            inst fn get_Yf() -> f32;
            inst fn set_Edges(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::DTSweepConstraint>>>);
            inst fn set_Xf(value: f32);
            inst fn set_Yf(value: f32);
        }
    }
}
