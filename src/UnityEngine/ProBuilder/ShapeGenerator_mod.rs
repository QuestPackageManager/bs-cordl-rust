use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+ShapeGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "ShapeGenerator", feature = "UnityEngine+ProBuilder+ShapeGenerator")]
    class ShapeGenerator: __il::Il2CppObject {
        methods {
            static fn CreateShape(shape: crate::UnityEngine::ProBuilder::ShapeType, pivotType: crate::UnityEngine::ProBuilder::PivotLocation) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateArch(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, angle: f32, radius: f32, width: f32, depth: f32, radialCuts: i32, insideFaces: bool, outsideFaces: bool, frontFaces: bool, backFaces: bool, endCaps: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateCone(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, radius: f32, height: f32, subdivAxis: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateCube(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, _cordl_size: crate::UnityEngine::Vector3) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateCurvedStair(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, stairWidth: f32, height: f32, innerRadius: f32, circumference: f32, steps: i32, buildSides: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateCylinder(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, axisDivisions: i32, radius: f32, height: f32, heightCuts: i32, smoothing: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateDoor(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, totalWidth: f32, totalHeight: f32, ledgeHeight: f32, legWidth: f32, depth: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateIcosahedron(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, radius: f32, subdivisions: i32, weldVertices: bool, manualUvs: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GeneratePipe(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, radius: f32, height: f32, thickness: f32, subdivAxis: i32, subdivHeight: i32) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GeneratePlane(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, width: f32, height: f32, widthCuts: i32, heightCuts: i32, axis: crate::UnityEngine::ProBuilder::Axis) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GeneratePrism(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, _cordl_size: crate::UnityEngine::Vector3) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GenerateStair_Vector3_i32__cordl_bool0(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, _cordl_size: crate::UnityEngine::Vector3, steps: i32, buildSides: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "GenerateStair";
            static fn GenerateStair_i32_f32_f32_f32__cordl_bool__cordl_bool__cordl_bool1(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, steps: i32, width: f32, height: f32, depth: f32, sidesGoToFloor: bool, generateBack: bool, platformsOnly: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh> = "GenerateStair";
            static fn GenerateTorus(pivotType: crate::UnityEngine::ProBuilder::PivotLocation, rows: i32, columns: i32, innerRadius: f32, outerRadius: f32, smooth: bool, horizontalCircumference: f32, verticalCircumference: f32, manualUvs: bool) -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            static fn GetCirclePoints(segments: i32, radius: f32, circumference: f32, rotation: crate::UnityEngine::Quaternion, offset: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
            static fn SubdivideIcosahedron(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, radius: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>;
        }
    }
}
