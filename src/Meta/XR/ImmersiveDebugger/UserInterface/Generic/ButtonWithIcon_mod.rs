use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ButtonWithIcon")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ButtonWithIcon", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ButtonWithIcon")]
    class ButtonWithIcon: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Button, marker = UnityObject {
        fields {
            pub _icon: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Icon>,
            pub _background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _backgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
            pub _iconStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        methods {
            ctor fn New();
            virtual(9) fn OnHoverChanged();
            virtual(4) fn OnTransparencyChanged();
            inst fn RefreshStyle();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            virtual(11) fn UpdateBackground();
            virtual(12) fn UpdateIcon();
            inst fn _ctor() = ".ctor";
            inst fn get_BackgroundStyle() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_Icon(value: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn set_IconStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
        }
    }
}
