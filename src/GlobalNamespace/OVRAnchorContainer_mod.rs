use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRAnchorContainer")]
cordl_type! {
    #[il2cpp("", "OVRAnchorContainer", feature = "OVRAnchorContainer")]
    struct OVRAnchorContainer {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRAnchorContainer>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRAnchorContainer>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRAnchorContainer0(other: crate::GlobalNamespace::OVRAnchorContainer) -> bool = "Equals";
            inst fn FetchAnchorsAsync(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>>;
            inst fn FetchChildrenAsync(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRAnchorContainer__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRAnchorContainer = "IOVRAnchorComponent<OVRAnchorContainer>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRAnchorContainer__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRAnchorContainer>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRAnchorContainer__get_Handle() -> u64 = "IOVRAnchorComponent<OVRAnchorContainer>.get_Handle";
            inst fn IOVRAnchorComponent_OVRAnchorContainer__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRAnchorContainer>.get_Type";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            inst fn get_Uuids() -> __il::Gc<__il::Il2CppArray<crate::System::Guid>>;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRAnchorContainer, rhs: crate::GlobalNamespace::OVRAnchorContainer) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRAnchorContainer, rhs: crate::GlobalNamespace::OVRAnchorContainer) -> bool;
        }
    }
}
