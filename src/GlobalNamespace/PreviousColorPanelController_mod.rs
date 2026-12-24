use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PreviousColorPanelController")]
cordl_type! {
    #[il2cpp("", "PreviousColorPanelController", feature = "PreviousColorPanelController")]
    class PreviousColorPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _graphics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Graphic>>>,
            pub _button: __il::Gc<crate::UnityEngine::UI::Button>,
            pub colorWasSelectedEvent: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>,
            pub _buttonBinder: __il::Gc<crate::HMUI::ButtonBinder>,
            pub _color: crate::UnityEngine::Color,
            pub _graphicsColor: crate::UnityEngine::Color,
        }
        consts {
            kMaxColors: i32 = 2i32;
        }
        methods {
            inst fn AddColor(color: crate::UnityEngine::Color);
            inst fn Awake();
            inst fn DiscardUpcomingColor();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _Awake_b__9_0() = "<Awake>b__9_0";
            inst fn _ctor() = ".ctor";
            inst fn add_colorWasSelectedEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
            inst fn remove_colorWasSelectedEvent(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::Color>>);
        }
    }
}
