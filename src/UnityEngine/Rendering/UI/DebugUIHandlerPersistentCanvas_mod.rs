use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerPersistentCanvas")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerPersistentCanvas", feature = "UnityEngine+Rendering+UI+DebugUIHandlerPersistentCanvas")]
    class DebugUIHandlerPersistentCanvas: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub panel: __il::Gc<crate::UnityEngine::RectTransform>,
            pub valuePrefab: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Items: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerValue>>>,
            pub m_ValueTupleWidgets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_ValueTuple>>>,
        }
        methods {
            inst fn Clear();
            inst fn IsEmpty() -> bool;
            ctor fn New();
            inst fn Toggle_DebugUI_ValueTuple_Nullable_1_1(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_ValueTuple>, forceTupleIndex: crate::System::Nullable_1<i32>) = "Toggle";
            inst fn Toggle_DebugUI_Value_Il2CppString0(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Value>, displayName: __il::Gc<__il::Il2CppString>) = "Toggle";
            inst fn _ctor() = ".ctor";
        }
    }
}
