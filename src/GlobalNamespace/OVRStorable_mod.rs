use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRStorable")]
cordl_type! {
    #[il2cpp("", "OVRStorable", feature = "OVRStorable")]
    struct OVRStorable {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRStorable>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRStorable>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRStorable0(other: crate::GlobalNamespace::OVRStorable) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRStorable__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRStorable = "IOVRAnchorComponent<OVRStorable>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRStorable__get_Handle() -> u64 = "IOVRAnchorComponent<OVRStorable>.get_Handle";
            inst fn IOVRAnchorComponent_OVRStorable__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRStorable>.get_Type";
            inst fn SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn SetEnabledSafeAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRStorable, rhs: crate::GlobalNamespace::OVRStorable) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRStorable, rhs: crate::GlobalNamespace::OVRStorable) -> bool;
        }
    }
}
