use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ToggleGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ToggleGroup", feature = "UnityEngine+UI+ToggleGroup")]
    class ToggleGroup: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        fields {
            pub m_AllowSwitchOff: bool,
            pub m_Toggles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>,
        }
        methods {
            inst fn ActiveToggles() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>;
            inst fn AnyTogglesOn() -> bool;
            inst fn EnsureValidState();
            inst fn GetFirstActiveToggle() -> __il::Gc<crate::UnityEngine::UI::Toggle>;
            ctor fn New();
            inst fn NotifyToggleOn(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>, sendCallback: bool);
            virtual(5) fn OnEnable();
            inst fn RegisterToggle(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>);
            inst fn SetAllTogglesOff(sendCallback: bool);
            virtual(6) fn Start();
            inst fn UnregisterToggle(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>);
            inst fn ValidateToggleIsInGroup(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>);
            inst fn _ctor() = ".ctor";
            inst fn get_allowSwitchOff() -> bool;
            inst fn set_allowSwitchOff(value: bool);
        }
    }
}
