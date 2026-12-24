use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Values")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface", "Values", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Values")]
    class Values: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _values: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Value>>>,
            pub _Watch_k__BackingField: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>,
        }
        methods {
            ctor fn New();
            inst fn Setup(watch: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_GetValues() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Value>>>;
            inst fn get_Watch() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>;
            inst fn set_BackgroundStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::ImageStyle>);
            inst fn set_TextStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>);
            inst fn set_Watch(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::Manager::Watch>);
        }
    }
}
