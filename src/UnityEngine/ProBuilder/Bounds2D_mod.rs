use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Bounds2D")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Bounds2D", feature = "UnityEngine+ProBuilder+Bounds2D")]
    class Bounds2D: __il::Il2CppObject {
        fields {
            pub center: crate::UnityEngine::Vector2,
            pub m_Size: crate::UnityEngine::Vector2,
            pub m_Extents: crate::UnityEngine::Vector2,
        }
        methods {
            static fn Center_IEnumerable_1_2(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector4>>, indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> crate::UnityEngine::Vector2 = "Center";
            static fn Center_IList_1_0(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>) -> crate::UnityEngine::Vector2 = "Center";
            static fn Center_IList_1_1(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector2 = "Center";
            inst fn ContainsPoint(point: crate::UnityEngine::Vector2) -> bool;
            inst fn IntersectsLineSegment(lineStart: crate::UnityEngine::Vector2, lineEnd: crate::UnityEngine::Vector2) -> bool;
            inst fn Intersects_Bounds2D0(bounds: __il::Gc<crate::UnityEngine::ProBuilder::Bounds2D>) -> bool = "Intersects";
            inst fn Intersects_Rect1(rect: crate::UnityEngine::Rect) -> bool = "Intersects";
            ctor fn New_0();
            ctor fn New_IList_1_2(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>);
            ctor fn New_IList_1_IList_1_3(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>);
            ctor fn New_Il2CppArray_Il2CppArray4(points: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>);
            ctor fn New_Il2CppArray_i32_5(points: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, length: i32);
            ctor fn New_Vector2_Vector2_1(center: crate::UnityEngine::Vector2, _cordl_size: crate::UnityEngine::Vector2);
            inst fn SetWithPoints_IList_1_0(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>) = "SetWithPoints";
            inst fn SetWithPoints_IList_1_1(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) = "SetWithPoints";
            static fn Size(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> crate::UnityEngine::Vector2;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IList_1_2(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>) = ".ctor";
            inst fn _ctor_IList_1_IList_1_3(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector2>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray4(points: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>, edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_5(points: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>, length: i32) = ".ctor";
            inst fn _ctor_Vector2_Vector2_1(center: crate::UnityEngine::Vector2, _cordl_size: crate::UnityEngine::Vector2) = ".ctor";
            inst fn get_corners() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            inst fn get_extents() -> crate::UnityEngine::Vector2;
            inst fn get_size() -> crate::UnityEngine::Vector2;
            inst fn set_size(value: crate::UnityEngine::Vector2);
        }
    }
}
