use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Math")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Math", feature = "UnityEngine+ProBuilder+Math")]
    class Math: __il::Il2CppObject {
        consts {
            handleEpsilon: f32 = 0.0001f32;
            k_FltCompareEpsilon: f32 = 0.0001f32;
            k_FltEpsilon: f32 = 0.000000000000000000000000000000000000000000001f32;
            phi: f32 = 1.618034f32;
        }
        methods {
            static fn Abs(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn Approx(a: f32, b: f32, delta: f32) -> bool;
            static fn Approx2(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2, delta: f32) -> bool;
            static fn Approx3(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, delta: f32) -> bool;
            static fn Approx4(a: crate::UnityEngine::Vector4, b: crate::UnityEngine::Vector4, delta: f32) -> bool;
            static fn ApproxC(a: crate::UnityEngine::Color, b: crate::UnityEngine::Color, delta: f32) -> bool;
            static fn Average_IList_1_IList_1_0(array: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector2 = "Average";
            static fn Average_IList_1_IList_1_1(array: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector3 = "Average";
            static fn Average_IList_1_IList_1_2(array: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector4>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector4 = "Average";
            static fn Clamp(value: i32, lowerBound: i32, upperBound: i32) -> i32;
            static fn Cross(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, res: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn DistancePointLineSegment_Vector2_Vector2_Vector2_0(point: crate::UnityEngine::Vector2, lineStart: crate::UnityEngine::Vector2, lineEnd: crate::UnityEngine::Vector2) -> f32 = "DistancePointLineSegment";
            static fn DistancePointLineSegment_Vector3_Vector3_Vector3_1(point: crate::UnityEngine::Vector3, lineStart: crate::UnityEngine::Vector3, lineEnd: crate::UnityEngine::Vector3) -> f32 = "DistancePointLineSegment";
            static fn DivideBy_Vector2_Vector2_0(v: crate::UnityEngine::Vector2, o: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "DivideBy";
            static fn DivideBy_Vector3_Vector3_1(v: crate::UnityEngine::Vector3, o: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "DivideBy";
            static fn EnsureUnitVector_Vector2_0(value: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2 = "EnsureUnitVector";
            static fn EnsureUnitVector_Vector3_1(value: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "EnsureUnitVector";
            static fn EnsureUnitVector_Vector4_2(value: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4 = "EnsureUnitVector";
            static fn FixNaN(value: crate::UnityEngine::Vector4) -> crate::UnityEngine::Vector4;
            static fn GetBounds(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, indices: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Bounds;
            static fn GetLineSegmentIntersect_ByRefMut0(p0: crate::UnityEngine::Vector2, p1: crate::UnityEngine::Vector2, p2: crate::UnityEngine::Vector2, p3: crate::UnityEngine::Vector2, intersect: __il::ByRefMut<crate::UnityEngine::Vector2>) -> bool = "GetLineSegmentIntersect";
            static fn GetLineSegmentIntersect_Vector2_Vector2_Vector2_Vector2_1(p0: crate::UnityEngine::Vector2, p1: crate::UnityEngine::Vector2, p2: crate::UnityEngine::Vector2, p3: crate::UnityEngine::Vector2) -> bool = "GetLineSegmentIntersect";
            static fn GetNearestPointRayRay_Ray_Ray0(a: crate::UnityEngine::Ray, b: crate::UnityEngine::Ray) -> crate::UnityEngine::Vector3 = "GetNearestPointRayRay";
            static fn GetNearestPointRayRay_Vector3_Vector3_Vector3_Vector3_1(ao: crate::UnityEngine::Vector3, ad: crate::UnityEngine::Vector3, bo: crate::UnityEngine::Vector3, bd: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "GetNearestPointRayRay";
            static fn InvertScaleVector(scaleVector: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn IsCardinalAxis(v: crate::UnityEngine::Vector3, epsilon: f32) -> bool;
            static fn IsNumber_Vector2_1(value: crate::UnityEngine::Vector2) -> bool = "IsNumber";
            static fn IsNumber_Vector3_2(value: crate::UnityEngine::Vector3) -> bool = "IsNumber";
            static fn IsNumber_Vector4_3(value: crate::UnityEngine::Vector4) -> bool = "IsNumber";
            static fn IsNumber_f32_0(value: f32) -> bool = "IsNumber";
            static fn LargestValue_Vector2_1(v: crate::UnityEngine::Vector2) -> f32 = "LargestValue";
            static fn LargestValue_Vector3_0(v: crate::UnityEngine::Vector3) -> f32 = "LargestValue";
            static fn LargestVector2_IList_1_1(v: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector2 = "LargestVector2";
            static fn LargestVector2_Il2CppArray0(v: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>) -> crate::UnityEngine::Vector2 = "LargestVector2";
            static fn MakeNonZero(value: f32, min: f32) -> f32;
            static fn Max<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> T;
            static fn Min<T>(array: __il::Gc<__il::Il2CppArray<T>>) -> T;
            static fn NormalTangentBitangent(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> crate::UnityEngine::ProBuilder::Normal;
            static fn Normal_IList_1_IList_1_1(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector3 = "Normal";
            static fn Normal_ProBuilderMesh_Face2(mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, face: __il::Gc<crate::UnityEngine::ProBuilder::Face>) -> crate::UnityEngine::Vector3 = "Normal";
            static fn Normal_Vector3_Vector3_Vector3_0(p0: crate::UnityEngine::Vector3, p1: crate::UnityEngine::Vector3, p2: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3 = "Normal";
            static fn Perpendicular(value: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn PointInCircumference(radius: f32, angleInDegrees: f32, origin: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn PointInEllipseCircumference(xRadius: f32, yRadius: f32, angleInDegrees: f32, origin: crate::UnityEngine::Vector2, tangent: __il::ByRefMut<crate::UnityEngine::Vector2>) -> crate::UnityEngine::Vector2;
            static fn PointInEllipseCircumferenceWithConstantAngle(xRadius: f32, yRadius: f32, angleInDegrees: f32, origin: crate::UnityEngine::Vector2, tangent: __il::ByRefMut<crate::UnityEngine::Vector2>) -> crate::UnityEngine::Vector2;
            static fn PointInPolygon_Bounds2D_Vector2_1(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, polyBounds: __il::Gc<crate::UnityEngine::ProBuilder::Bounds2D>, edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>, point: crate::UnityEngine::Vector2) -> bool = "PointInPolygon";
            static fn PointInPolygon_Bounds2D_Vector2_2(positions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, polyBounds: __il::Gc<crate::UnityEngine::ProBuilder::Bounds2D>, edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>, point: crate::UnityEngine::Vector2) -> bool = "PointInPolygon";
            static fn PointInPolygon_Vector2_0(polygon: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, point: crate::UnityEngine::Vector2, indexes: __il::Gc<__il::Il2CppArray<i32>>) -> bool = "PointInPolygon";
            static fn PointInSphere(radius: f32, latitudeAngle: f32, longitudeAngle: f32) -> crate::UnityEngine::Vector3;
            static fn PolygonArea(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, indexes: __il::Gc<__il::Il2CppArray<i32>>) -> f32;
            static fn RayIntersectsTriangle(InRay: crate::UnityEngine::Ray, InTriangleA: crate::UnityEngine::Vector3, InTriangleB: crate::UnityEngine::Vector3, InTriangleC: crate::UnityEngine::Vector3, OutDistance: __il::ByRefMut<f32>, OutPoint: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn RayIntersectsTriangle2(origin: crate::UnityEngine::Vector3, dir: crate::UnityEngine::Vector3, vert0: crate::UnityEngine::Vector3, vert1: crate::UnityEngine::Vector3, vert2: crate::UnityEngine::Vector3, distance: __il::ByRefMut<f32>, normal: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn RectIntersectsLineSegment_Vector2_Vector2_0(rect: crate::UnityEngine::Rect, a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> bool = "RectIntersectsLineSegment";
            static fn RectIntersectsLineSegment_Vector3_Vector3_1(rect: crate::UnityEngine::Rect, a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> bool = "RectIntersectsLineSegment";
            static fn ReflectPoint(point: crate::UnityEngine::Vector2, lineStart: crate::UnityEngine::Vector2, lineEnd: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn RotateAroundPoint(v: crate::UnityEngine::Vector2, origin: crate::UnityEngine::Vector2, theta: f32) -> crate::UnityEngine::Vector2;
            static fn ScaleAroundPoint(v: crate::UnityEngine::Vector2, origin: crate::UnityEngine::Vector2, scale: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            static fn Secant(x: f32) -> f32;
            static fn Sign(v: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn SignedAngle(a: crate::UnityEngine::Vector2, b: crate::UnityEngine::Vector2) -> f32;
            static fn SmallestVector2_IList_1_1(v: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector2 = "SmallestVector2";
            static fn SmallestVector2_Il2CppArray0(v: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>) -> crate::UnityEngine::Vector2 = "SmallestVector2";
            static fn SqrDistance(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3) -> f32;
            static fn SqrDistanceRayPoint(ray: crate::UnityEngine::Ray, point: crate::UnityEngine::Vector3) -> f32;
            static fn Subtract(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, res: __il::ByRefMut<crate::UnityEngine::Vector3>);
            static fn Sum(v: crate::UnityEngine::Vector3) -> f32;
            static fn TriangleArea(x: crate::UnityEngine::Vector3, y: crate::UnityEngine::Vector3, z: crate::UnityEngine::Vector3) -> f32;
        }
    }
}
