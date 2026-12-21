use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRDynamicObject")]
cordl_type! {
    #[il2cpp("", "OVRDynamicObject", feature = "OVRDynamicObject")]
    struct OVRDynamicObject {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRDynamicObject>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRDynamicObject>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRDynamicObject0(other: crate::GlobalNamespace::OVRDynamicObject) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRDynamicObject__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRDynamicObject = "IOVRAnchorComponent<OVRDynamicObject>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRDynamicObject__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRDynamicObject>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRDynamicObject__get_Handle() -> u64 = "IOVRAnchorComponent<OVRDynamicObject>.get_Handle";
            inst fn IOVRAnchorComponent_OVRDynamicObject__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRDynamicObject>.get_Type";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_TrackableType() -> crate::GlobalNamespace::OVRAnchor_TrackableType;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRDynamicObject, rhs: crate::GlobalNamespace::OVRDynamicObject) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRDynamicObject, rhs: crate::GlobalNamespace::OVRDynamicObject) -> bool;
        }
    }
}
