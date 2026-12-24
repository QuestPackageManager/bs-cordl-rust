use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+PanelInputModule")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "PanelInputModule", feature = "Meta+XR+ImmersiveDebugger+UserInterface+PanelInputModule")]
    class PanelInputModule: crate::UnityEngine::EventSystems::OVRInputModule, marker = UnityObject {
        fields {
            pub _debugInterface: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Interface>,
            pub _controller: crate::GlobalNamespace::OVRInput_Controller,
        }
        types {
            #[cfg(feature = "Meta+XR+ImmersiveDebugger+UserInterface+PanelInputModule+RaycastComparer")]
            pub RaycastComparer = crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelInputModule_RaycastComparer;
        }
        methods {
            virtual(4) fn Awake();
            static fn ChooseBestController(previousController: crate::GlobalNamespace::OVRInput_Controller) -> crate::GlobalNamespace::OVRInput_Controller;
            static fn ComputeControllerState(controller: crate::GlobalNamespace::OVRInput_Controller) -> crate::UnityEngine::EventSystems::PointerEventData_FramePressState;
            inst fn GetMouseStateFromRaycast(controller: crate::GlobalNamespace::OVRInput_Controller, rayOrigin: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::EventSystems::PointerInputModule_MouseState>;
            virtual(25) fn IsModuleSupported() -> bool;
            ctor fn New();
            virtual(17) fn Process();
            inst fn Raycast(data: __il::Gc<crate::UnityEngine::EventSystems::PointerEventData>, raycast: __il::ByRefMut<crate::UnityEngine::EventSystems::RaycastResult>) -> bool;
            static fn RegisterRaycaster(raycaster: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelRaycaster>);
            inst fn SetDebugInterface(debugInterface: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Interface>);
            virtual(21) fn ShouldActivateModule() -> bool;
            static fn UnregisterRaycaster(raycaster: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelRaycaster>);
            inst fn Update();
            inst fn UpdateRayTransform(rayTransform: __il::Gc<crate::UnityEngine::Transform>, controller: crate::GlobalNamespace::OVRInput_Controller);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+PanelInputModule+RaycastComparer"
)]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "PanelInputModule/RaycastComparer", feature = "Meta+XR+ImmersiveDebugger+UserInterface+PanelInputModule+RaycastComparer")]
    class PanelInputModule_RaycastComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::EventSystems::RaycastResult>,
        }
        methods {
            inst fn Compare(lhs: crate::UnityEngine::EventSystems::RaycastResult, rhs: crate::UnityEngine::EventSystems::RaycastResult) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
