use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerIndirectFloatField")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerIndirectFloatField", feature = "UnityEngine+Rendering+UI+DebugUIHandlerIndirectFloatField")]
    class DebugUIHandlerIndirectFloatField: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub getter: __il::Gc<crate::System::Func_1<f32>>,
            pub setter: __il::Gc<crate::System::Action_1<f32>>,
            pub incStepGetter: __il::Gc<crate::System::Func_1<f32>>,
            pub incStepMultGetter: __il::Gc<crate::System::Func_1<f32>>,
            pub decimalsGetter: __il::Gc<crate::System::Func_1<f32>>,
        }
        methods {
            inst fn ChangeValue(fast: bool, multiplier: f32);
            inst fn Init();
            ctor fn New();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(7) fn OnDeselection();
            virtual(9) fn OnIncrement(fast: bool);
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            inst fn UpdateValueLabel();
            inst fn _ctor() = ".ctor";
        }
    }
}
