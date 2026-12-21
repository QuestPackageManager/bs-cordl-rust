use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Poly2Tri+PolygonSet")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Poly2Tri", "PolygonSet", feature = "UnityEngine+ProBuilder+Poly2Tri+PolygonSet")]
    class PolygonSet: __il::Il2CppObject {
        fields {
            pub _polygons: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>>>,
        }
        methods {
            inst fn Add(p: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>);
            ctor fn New_0();
            ctor fn New_Polygon1(poly: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Polygon1(poly: __il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>) = ".ctor";
            inst fn get_Polygons() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Poly2Tri::Polygon>>>;
        }
    }
}
