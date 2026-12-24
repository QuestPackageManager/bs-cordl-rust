use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerContainer", feature = "UnityEngine+Rendering+UI+DebugUIHandlerContainer")]
    class DebugUIHandlerContainer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub contentHolder: __il::Gc<crate::UnityEngine::RectTransform>,
        }
        methods {
            inst fn GetActiveChildren() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>>>;
            inst fn GetFirstItem() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn GetLastItem() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            inst fn IsDirectChild(widget: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
