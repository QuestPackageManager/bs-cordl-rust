use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Interface")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Interface", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Interface")]
    class Interface: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _proxyInputModule: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ProxyInputModule>,
            pub _proxyCameraRig: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::ProxyCameraRig>,
            pub _Cursor_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Cursor>,
            pub _FollowOverride_k__BackingField: bool,
            pub _RotateOverride_k__BackingField: bool,
            pub _positionHasBeenInitialized: bool,
        }
        methods {
            virtual(12) fn Awake();
            virtual(13) fn LateUpdate();
            ctor fn New();
            virtual(6) fn RefreshLayoutPreChildren();
            static fn SetBits(cullingMask: i32, bitPosition1: i32, bitPosition2: i32, state: bool) -> i32;
            inst fn UpdateCulling();
            inst fn UpdateTransform();
            inst fn _ctor() = ".ctor";
            inst fn get_Camera() -> __il::Gc<crate::UnityEngine::Camera>;
            inst fn get_Cursor() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Cursor>;
            virtual(8) fn get_FollowOverride() -> bool;
            virtual(10) fn get_RotateOverride() -> bool;
            inst fn set_Cursor(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Cursor>);
            virtual(9) fn set_FollowOverride(value: bool);
            virtual(11) fn set_RotateOverride(value: bool);
        }
    }
}
