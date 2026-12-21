use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+AnimationTriggers")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "AnimationTriggers", feature = "UnityEngine+UI+AnimationTriggers")]
    class AnimationTriggers: __il::Il2CppObject {
        fields {
            pub m_NormalTrigger: __il::Gc<__il::Il2CppString>,
            pub m_HighlightedTrigger: __il::Gc<__il::Il2CppString>,
            pub m_PressedTrigger: __il::Gc<__il::Il2CppString>,
            pub m_SelectedTrigger: __il::Gc<__il::Il2CppString>,
            pub m_DisabledTrigger: __il::Gc<__il::Il2CppString>,
        }
        consts {
            kDefaultDisabledAnimName: &'static str = "Disabled";
            kDefaultHighlightedAnimName: &'static str = "Highlighted";
            kDefaultNormalAnimName: &'static str = "Normal";
            kDefaultPressedAnimName: &'static str = "Pressed";
            kDefaultSelectedAnimName: &'static str = "Selected";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_disabledTrigger() -> __il::Gc<__il::Il2CppString>;
            inst fn get_highlightedTrigger() -> __il::Gc<__il::Il2CppString>;
            inst fn get_normalTrigger() -> __il::Gc<__il::Il2CppString>;
            inst fn get_pressedTrigger() -> __il::Gc<__il::Il2CppString>;
            inst fn get_selectedTrigger() -> __il::Gc<__il::Il2CppString>;
            inst fn set_disabledTrigger(value: __il::Gc<__il::Il2CppString>);
            inst fn set_highlightedTrigger(value: __il::Gc<__il::Il2CppString>);
            inst fn set_normalTrigger(value: __il::Gc<__il::Il2CppString>);
            inst fn set_pressedTrigger(value: __il::Gc<__il::Il2CppString>);
            inst fn set_selectedTrigger(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
