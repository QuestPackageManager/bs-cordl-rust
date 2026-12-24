use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+UserInterface+Generic+TextArea")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.UserInterface.Generic", "TextArea", feature = "Meta+XR+ImmersiveDebugger+UserInterface+Generic+TextArea")]
    class TextArea: crate::Meta::XR::ImmersiveDebugger::UserInterface::Value, marker = UnityObject {
        methods {
            inst fn CalculateHeight(textWidth: f32) -> f32;
            ctor fn New();
            virtual(4) fn OnTransparencyChanged();
            virtual(5) fn Setup(owner: __il::Gc<crate::Meta::XR::ImmersiveDebugger::UserInterface::Generic::Controller>);
            inst fn UpdateLayoutSize();
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_Content() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Text() -> __il::Gc<crate::UnityEngine::UI::Text>;
            inst fn get_TextAreaHeight() -> f32;
            virtual(10) fn set_Content(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
