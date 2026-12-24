use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+Label")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "Label", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+Label")]
    class Label: crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller, marker = UnityObject {
        fields {
            pub _Text_k__BackingField: __il::Gc<crate::UnityEngine::UI::Text>,
            pub _textStyle: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>,
        }
        methods {
            ctor fn New();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn _ctor() = ".ctor";
            inst fn get_Content() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Text() -> __il::Gc<crate::UnityEngine::UI::Text>;
            inst fn get_TextStyle() -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>;
            inst fn set_Content(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Text(value: __il::Gc<crate::UnityEngine::UI::Text>);
            inst fn set_TextStyle(value: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::TextStyle>);
        }
    }
}
