use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRRoomLayout")]
cordl_type! {
    #[il2cpp("", "OVRRoomLayout", feature = "OVRRoomLayout")]
    struct OVRRoomLayout {
        implements {
            crate::GlobalNamespace::IOVRAnchorComponent_1<crate::GlobalNamespace::OVRRoomLayout>,
            crate::System::IEquatable_1<crate::GlobalNamespace::OVRRoomLayout>,
        }
        fields {
            pub _Handle_k__BackingField: u64,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_OVRRoomLayout0(other: crate::GlobalNamespace::OVRRoomLayout) -> bool = "Equals";
            inst fn FetchAnchorsAsync(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>, crate::GlobalNamespace::OVRAnchor_FetchResult>>;
            inst fn FetchLayoutAnchorsAsync(anchors: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::OVRAnchor>>) -> crate::GlobalNamespace::OVRTask_1<bool>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IOVRAnchorComponent_OVRRoomLayout__FromAnchor(anchor: crate::GlobalNamespace::OVRAnchor) -> crate::GlobalNamespace::OVRRoomLayout = "IOVRAnchorComponent<OVRRoomLayout>.FromAnchor";
            inst fn IOVRAnchorComponent_OVRRoomLayout__SetEnabledAsync(enabled: bool, timeout: f64) -> crate::GlobalNamespace::OVRTask_1<bool> = "IOVRAnchorComponent<OVRRoomLayout>.SetEnabledAsync";
            inst fn IOVRAnchorComponent_OVRRoomLayout__get_Handle() -> u64 = "IOVRAnchorComponent<OVRRoomLayout>.get_Handle";
            inst fn IOVRAnchorComponent_OVRRoomLayout__get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType = "IOVRAnchorComponent<OVRRoomLayout>.get_Type";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetRoomLayout(ceiling: __il::ByRefMut<crate::System::Guid>, floor: __il::ByRefMut<crate::System::Guid>, walls: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::System::Guid>>>) -> bool;
            inst fn _ctor(anchor: crate::GlobalNamespace::OVRAnchor) = ".ctor";
            inst fn get_Handle() -> u64;
            inst fn get_IsEnabled() -> bool;
            inst fn get_IsNull() -> bool;
            inst fn get_Type() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            static fn op_Equality(lhs: crate::GlobalNamespace::OVRRoomLayout, rhs: crate::GlobalNamespace::OVRRoomLayout) -> bool;
            static fn op_Inequality(lhs: crate::GlobalNamespace::OVRRoomLayout, rhs: crate::GlobalNamespace::OVRRoomLayout) -> bool;
        }
    }
}
