use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiClickButtonController")]
cordl_type! {
    #[il2cpp("", "MultiClickButtonController", feature = "MultiClickButtonController")]
    class MultiClickButtonController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _numberOfClicksRequired: i32,
            pub wasTriggeredEvent: __il::Gc<crate::System::Action>,
            pub _currentNumberOfClicks: i32,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
        }
        methods {
            inst fn HandleButtonClicked();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn add_wasTriggeredEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_wasTriggeredEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
