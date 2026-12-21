use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+HandleConstraint2D")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "HandleConstraint2D", feature = "UnityEngine+ProBuilder+HandleConstraint2D")]
    class HandleConstraint2D: __il::Il2CppObject {
        fields {
            pub x: i32,
            pub y: i32,
        }
        methods {
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn Inverse() -> __il::Gc<crate::UnityEngine::ProBuilder::HandleConstraint2D>;
            inst fn InverseMask(v: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            inst fn Mask(v: crate::UnityEngine::Vector2) -> crate::UnityEngine::Vector2;
            ctor fn New(x: i32, y: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(x: i32, y: i32) = ".ctor";
            static fn op_Equality(a: __il::Gc<crate::UnityEngine::ProBuilder::HandleConstraint2D>, b: __il::Gc<crate::UnityEngine::ProBuilder::HandleConstraint2D>) -> bool;
            static fn op_Inequality(a: __il::Gc<crate::UnityEngine::ProBuilder::HandleConstraint2D>, b: __il::Gc<crate::UnityEngine::ProBuilder::HandleConstraint2D>) -> bool;
        }
    }
}
