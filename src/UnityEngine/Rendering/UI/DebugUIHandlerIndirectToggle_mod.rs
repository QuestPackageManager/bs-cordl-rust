use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerIndirectToggle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerIndirectToggle", feature = "UnityEngine+Rendering+UI+DebugUIHandlerIndirectToggle")]
    class DebugUIHandlerIndirectToggle: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub checkmarkImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub getter: __il::Gc<crate::System::Func_2<i32, bool>>,
            pub setter: __il::Gc<crate::System::Action_2<i32, bool>>,
            pub index: i32,
        }
        methods {
            inst fn Init();
            ctor fn New();
            virtual(8) fn OnAction();
            virtual(7) fn OnDeselection();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            inst fn OnToggleValueChanged(value: bool);
            inst fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
