use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerEnumHistory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerEnumHistory", feature = "UnityEngine+Rendering+UI+DebugUIHandlerEnumHistory")]
    class DebugUIHandlerEnumHistory: crate::UnityEngine::Rendering::UI::DebugUIHandlerEnumField, marker = UnityObject {
        fields {
            pub historyValues: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UI::Text>>>,
        }
        consts {
            k_XOffset: f32 = 230f32;
        }
        methods {
            ctor fn New();
            inst fn RefreshAfterSanitization() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            virtual(13) fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
