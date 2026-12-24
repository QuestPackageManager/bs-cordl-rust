use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Panel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Panel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Panel")]
    class Panel: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController, marker = UnityObject {
        fields {
            pub _canvas: __il::Gc<crate::UnityEngine::Canvas>,
            pub _canvasScaler: __il::Gc<crate::UnityEngine::UI::CanvasScaler>,
            pub _ovrRaycaster: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::PanelRaycaster>,
            pub _PixelsPerUnit_k__BackingField: f32,
            pub Background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _backgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _sphericalCoordinates: crate::UnityEngine::Vector3,
        }
        methods {
            static fn Init();
            inst fn LateUpdate();
            ctor fn New();
            virtual(10) fn OnDisable();
            virtual(11) fn OnEnable();
            virtual(9) fn OnHoverChanged();
            virtual(4) fn OnTransparencyChanged();
            inst fn RefreshCanvas();
            inst fn RefreshRaycaster();
            inst fn SetExpectedPixelsPerUnit(pixelsPerUnit: f32, dynamicPixelsPerUnit: f32, referencePixelsPerUnit: f32);
            inst fn SetPosition(position: crate::UnityEngine::Vector3);
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            static fn SphericalToCartesian(radius: f32, theta: f32, phi: f32) -> crate::UnityEngine::Vector3;
            inst fn _ctor() = ".ctor";
            static fn get_HapticsClip() -> __il::Gc<crate::GlobalNamespace::OVRHapticsClip>;
            inst fn get_Interface() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Interface>;
            inst fn get_PixelsPerUnit() -> f32;
            inst fn get_SphericalCoordinates() -> crate::UnityEngine::Vector3;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_PixelsPerUnit(value: f32);
            inst fn set_SphericalCoordinates(value: crate::UnityEngine::Vector3);
        }
    }
}
