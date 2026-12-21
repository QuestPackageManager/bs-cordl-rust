use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ShapeFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ShapeFactory", feature = "UnityEngine+ProBuilder+ShapeFactory")]
    class ShapeFactory: __il::Il2CppObject {
        methods {
            static fn Instantiate_PivotLocation0<T>(pivotType: crate::UnityEngine::ProBuilder::PivotLocation) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Instantiate";
            static fn Instantiate_Shape2(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Instantiate";
            static fn Instantiate_Type_PivotLocation1(shapeType: __il::Gc<crate::System::Type>, pivotType: crate::UnityEngine::ProBuilder::PivotLocation) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "Instantiate";
        }
    }
}
