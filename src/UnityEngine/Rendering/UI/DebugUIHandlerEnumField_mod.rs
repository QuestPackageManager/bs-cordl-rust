use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerEnumField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerEnumField", feature = "UnityEngine+Rendering+UI+DebugUIHandlerEnumField")]
    class DebugUIHandlerEnumField: crate::UnityEngine::Rendering::UI::DebugUIHandlerField_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_EnumField>>, marker = UnityObject {
        methods {
            ctor fn New();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(9) fn OnIncrement(fast: bool);
            virtual(13) fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
