use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSharable")]
cordl_type! {
    #[il2cpp("", "OVRSharable", feature = "OVRSharable")]
    struct OVRSharable {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRSharable>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRSharable>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRSharable0(other: crate::GlobalNamespace::OVRSharable) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRSharable__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRSharable = "IOVRAnchorComponent<OVRSharable>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRSharable__get_Handle() -> u64 = "IOVRAnchorComponent<OVRSharable>.get_Handle";
            inst fn IOVRAnchorComponent_OVRSharable__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRSharable>.get_Type";
            inst fn SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            inst fn SetEnabledSafeAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRSharable, rhs: crate::GlobalNamespace::OVRSharable) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRSharable, rhs: crate::GlobalNamespace::OVRSharable) -> bool;
        }
    }
}
