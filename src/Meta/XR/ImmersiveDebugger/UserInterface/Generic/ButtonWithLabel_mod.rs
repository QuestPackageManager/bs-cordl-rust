use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+ButtonWithLabel")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "ButtonWithLabel", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+ButtonWithLabel")]
    class ButtonWithLabel: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Button, marker = UnityObject {
        fields {
            pub _label: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _backgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        methods {
            ctor fn New();
            virtual(9) fn OnHoverChanged();
            virtual(4) fn OnTransparencyChanged();
            inst fn RefreshStyle();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            virtual(11) fn UpdateBackground();
            inst fn _ctor() = ".ctor";
            inst fn get_Background() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>;
            inst fn get_Label() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_Label(value: __il::Gc<__il::Il2CppString>);
            inst fn set_LabelLayoutStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::LayoutStyle>);
            inst fn set_TextStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>);
        }
    }
}
