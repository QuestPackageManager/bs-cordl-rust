use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerField`1", feature = "UnityEngine+Rendering+UI+DebugUIHandlerField_1")]
    class DebugUIHandlerField_1<T>: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, contract = DebugUIHandlerField_1_Methods, marker = UnityObject {
        fields {
            pub nextButtonText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub previousButtonText: __il::Gc<crate::UnityEngine::UI::Text>,
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub m_Field: T,
        }
        methods {
            ctor fn New();
            virtual(8) fn OnAction();
            virtual(7) fn OnDeselection();
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            inst fn SetLabelText(text: __il::Gc<__il::Il2CppString>);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            abstract(13) fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
