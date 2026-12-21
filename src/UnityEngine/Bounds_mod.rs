use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bounds")]
cordl_type! {
    #[il2cpp("UnityEngine", "Bounds", feature = "UnityEngine+Bounds")]
    struct Bounds {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Bounds>,
            crate::System::IFormattable,
        }
        fields {
            pub m_Center: crate::UnityEngine::Vector3,
            pub m_Extents: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn ClosestPoint(point: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn Contains(point: crate::UnityEngine::Vector3) -> bool;
            inst fn Encapsulate_Bounds2(bounds: crate::UnityEngine::Bounds) = "Encapsulate";
            inst fn Encapsulate_ByRef1(point: __il::ByRef<crate::UnityEngine::Vector3>) = "Encapsulate";
            inst fn Encapsulate_Vector3_0(point: crate::UnityEngine::Vector3) = "Encapsulate";
            inst fn Equals_Bounds1(other: crate::UnityEngine::Bounds) -> bool = "Equals";
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Bounds>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Expand(amount: crate::UnityEngine::Vector3);
            virtual(2) fn GetHashCode() -> i32;
            inst fn Internal_ClosestPoint(point: __il::ByRef<crate::UnityEngine::Vector3>) -> crate::UnityEngine::Vector3;
            static fn Internal_ClosestPoint_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Bounds>, point: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn Internal_Contains(point: __il::ByRef<crate::UnityEngine::Vector3>) -> bool;
            static fn IntersectRayAABB(ray: __il::ByRef<crate::UnityEngine::Ray>, bounds: __il::ByRef<crate::UnityEngine::Bounds>, dist: __il::ByRefMut<f32>) -> bool;
            inst fn IntersectRay_ByRefMut1(ray: crate::UnityEngine::Ray, distance: __il::ByRefMut<f32>) -> bool = "IntersectRay";
            inst fn IntersectRay_Ray0(ray: crate::UnityEngine::Ray) -> bool = "IntersectRay";
            inst fn Intersects(bounds: crate::UnityEngine::Bounds) -> bool;
            inst fn SetMinMax_ByRef_ByRef1(min: __il::ByRef<crate::UnityEngine::Vector3>, max: __il::ByRef<crate::UnityEngine::Vector3>) = "SetMinMax";
            inst fn SetMinMax_Vector3_Vector3_0(min: crate::UnityEngine::Vector3, max: crate::UnityEngine::Vector3) = "SetMinMax";
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor(center: crate::UnityEngine::Vector3, _cordl_size: crate::UnityEngine::Vector3) = ".ctor";
            inst fn get_center() -> crate::UnityEngine::Vector3;
            inst fn get_extents() -> crate::UnityEngine::Vector3;
            inst fn get_max() -> crate::UnityEngine::Vector3;
            inst fn get_min() -> crate::UnityEngine::Vector3;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            static fn op_Equality(lhs: crate::UnityEngine::Bounds, rhs: crate::UnityEngine::Bounds) -> bool;
            static fn op_Inequality(lhs: crate::UnityEngine::Bounds, rhs: crate::UnityEngine::Bounds) -> bool;
            inst fn set_center(value: crate::UnityEngine::Vector3);
            inst fn set_extents(value: crate::UnityEngine::Vector3);
            inst fn set_max(value: crate::UnityEngine::Vector3);
            inst fn set_min(value: crate::UnityEngine::Vector3);
            inst fn set_size(value: crate::UnityEngine::Vector3);
        }
    }
}
