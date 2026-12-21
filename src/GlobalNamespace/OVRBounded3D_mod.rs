use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRBounded3D")]
cordl_type! {
    #[il2cpp("", "OVRBounded3D", feature = "OVRBounded3D")]
    struct OVRBounded3D {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRBounded3D>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRBounded3D>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            inst fn ConvertBounds(openXrBounds: crate::GlobalNamespace::OVRPlugin_Boundsf) -> crate::UnityEngine::Bounds;
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRBounded3D0(other: crate::GlobalNamespace::OVRBounded3D) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRBounded3D__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRBounded3D = "IOVRAnchorComponent<OVRBounded3D>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRBounded3D__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRBounded3D>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRBounded3D__get_Handle() -> u64 = "IOVRAnchorComponent<OVRBounded3D>.get_Handle";
            inst fn IOVRAnchorComponent_OVRBounded3D__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRBounded3D>.get_Type";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_BoundingBox() -> crate::UnityEngine::Bounds;
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRBounded3D, rhs: crate::GlobalNamespace::OVRBounded3D) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRBounded3D, rhs: crate::GlobalNamespace::OVRBounded3D) -> bool;
        }
    }
}
