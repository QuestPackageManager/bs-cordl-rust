use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+ButtonSpriteSwapToggle")]
cordl_type! {
    #[il2cpp("HMUI", "ButtonSpriteSwapToggle", feature = "HMUI+ButtonSpriteSwapToggle")]
    class ButtonSpriteSwapToggle: crate::HMUI::ButtonSpriteSwap, fields_at = 0x51, marker = UnityObject {
        fields {
            pub _resetToggleOnEnable: bool,
            pub _ignoreHighlight: bool,
            pub _isToggled: bool,
        }
        methods {
            virtual(5) fn HandleButtonSelectionStateDidChange(state: crate::HMUI::NoTransitionsButton_SelectionState);
            ctor fn New();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_isToggled() -> bool;
            inst fn set_isToggled(value: bool);
        }
    }
}
