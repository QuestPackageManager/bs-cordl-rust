use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Value")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "Value", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Value")]
    class Value: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _label: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _backgroundStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        methods {
            ctor fn New();
            virtual(4) fn OnTransparencyChanged();
            inst fn RefreshStyle();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            virtual(8) fn UpdateBackground();
            inst fn _ctor() = ".ctor";
            inst fn get_Background() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>;
            virtual(9) fn get_Content() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Label() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>;
            inst fn get_TextStyle() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            virtual(10) fn set_Content(value: __il::Gc<__il::Il2CppString>);
            inst fn set_TextStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>);
        }
    }
}
