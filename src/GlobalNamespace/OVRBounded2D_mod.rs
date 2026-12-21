use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBounded2D")]
cordl_type! {
    #[il2cpp("", "OVRBounded2D", feature = "OVRBounded2D")]
    struct OVRBounded2D {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRBounded2D>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRBounded2D>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            inst fn ConvertRect(openXrRect: crate::GlobalNamespace::OVRPlugin_Rectf) -> crate::UnityEngine::Rect;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRBounded2D0(other: crate::GlobalNamespace::OVRBounded2D) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRBounded2D__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRBounded2D = "IOVRAnchorComponent<OVRBounded2D>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRBounded2D__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRBounded2D>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRBounded2D__get_Handle() -> u64 = "IOVRAnchorComponent<OVRBounded2D>.get_Handle";
            inst fn IOVRAnchorComponent_OVRBounded2D__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRBounded2D>.get_Type";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetBoundaryPoints(positions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector2>) -> bool;
            inst fn TryGetBoundaryPointsCount(count: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_BoundingBox() -> crate::UnityEngine::Rect;
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRBounded2D, rhs: crate::GlobalNamespace::OVRBounded2D) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRBounded2D, rhs: crate::GlobalNamespace::OVRBounded2D) -> bool;
        }
    }
}
