use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Plane")]
cordl_type! {
    #[il2cpp("UnityEngine", "Plane", feature = "UnityEngine+Plane")]
    struct Plane {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Plane>,
            crate::System::IFormattable,
        }
        fields {
            pub m_Normal: crate::UnityEngine::Vector3,
            pub m_Distance: f32,
        }
        consts {
            _cordl_size: i32 = 16i32;
        }
        methods {
            inst fn ClosestPointOnPlane(point: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn Equals_ByRef2(other: __il::ByRef<crate::UnityEngine::Plane>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Plane1(other: crate::UnityEngine::Plane) -> bool = "Equals";
            inst fn GetDistanceToPoint_ByRef1(point: __il::ByRef<crate::UnityEngine::Vector3>) -> f32 = "GetDistanceToPoint";
            inst fn GetDistanceToPoint_Vector3_0(point: crate::UnityEngine::Vector3) -> f32 = "GetDistanceToPoint";
            virtual(2) fn GetHashCode() -> i32;
            inst fn Raycast(ray: crate::UnityEngine::Ray, enter: __il::ByRefMut<f32>) -> bool;
            inst fn SameSide(inPt0: crate::UnityEngine::Vector3, inPt1: crate::UnityEngine::Vector3) -> bool;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_Vector3_0(inNormal: crate::UnityEngine::Vector3, inPoint: crate::UnityEngine::Vector3) = ".ctor";
            inst fn _ctor_Vector3_Vector3_2(a: crate::UnityEngine::Vector3, b: crate::UnityEngine::Vector3, c: crate::UnityEngine::Vector3) = ".ctor";
            inst fn _ctor_f32_1(inNormal: crate::UnityEngine::Vector3, d: f32) = ".ctor";
            inst fn get_distance() -> f32;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            static fn op_Equality(lhs: crate::UnityEngine::Plane, rhs: crate::UnityEngine::Plane) -> bool;
        }
    }
}
