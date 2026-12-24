use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+ConsoleLine")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "ConsoleLine", feature = "Meta+XR+ImmersiveDebugger+UserInterface+ConsoleLine")]
    class ConsoleLine: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::InteractableController, marker = UnityObject {
        fields {
            pub _label: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _flex: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Flex>,
            pub _background: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _pill: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _entry: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>,
            pub OnClick: __il::Gc<crate::UnityEngine::Events::UnityEvent_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>>>,
            pub _counterLabel: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Label>,
            pub _counterBackground: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Background>,
            pub _backgroundImageStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>,
        }
        consts {
            DefaultCounterBackgroundWidth: i32 = 16i32;
            MaxCounterBackgroundWidth: i32 = 64i32;
            MaxLabelCharacterSize: i32 = 116i32;
        }
        methods {
            ctor fn New();
            virtual(9) fn OnHoverChanged();
            virtual(8) fn OnPointerClick();
            virtual(4) fn OnTransparencyChanged();
            inst fn RefreshLogCounter();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn ShowCounter(show: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_Entry() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>;
            inst fn get_Label() -> __il::Gc<__il::Il2CppString>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_Entry(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::LogEntry>);
            inst fn set_Label(value: __il::Gc<__il::Il2CppString>);
            inst fn set_PillStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
        }
    }
}
