use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerColor")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerColor", feature = "UnityEngine+Rendering+UI+DebugUIHandlerColor")]
    class DebugUIHandlerColor: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueToggle: __il::Gc<crate::UnityEngine::Rendering::UI::UIFoldout>,
            pub colorImage: __il::Gc<crate::UnityEngine::UI::Image>,
            pub fieldR: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub fieldG: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub fieldB: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub fieldA: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_ColorField>,
            pub m_Container: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerContainer>,
        }
        methods {
            ctor fn New();
            virtual(12) fn Next() -> __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>;
            virtual(8) fn OnAction();
            virtual(10) fn OnDecrement(fast: bool);
            virtual(7) fn OnDeselection();
            virtual(9) fn OnIncrement(fast: bool);
            virtual(6) fn OnSelection(fromNext: bool, previous: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget>) -> bool;
            inst fn SetValue(x: f32, r: bool, g: bool, b: bool, a: bool);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn SetupSettings(field: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>);
            inst fn UpdateColor();
            inst fn _SetWidget_b__9_0() -> f32 = "<SetWidget>b__9_0";
            inst fn _SetWidget_b__9_1(x: f32) = "<SetWidget>b__9_1";
            inst fn _SetWidget_b__9_2() -> f32 = "<SetWidget>b__9_2";
            inst fn _SetWidget_b__9_3(x: f32) = "<SetWidget>b__9_3";
            inst fn _SetWidget_b__9_4() -> f32 = "<SetWidget>b__9_4";
            inst fn _SetWidget_b__9_5(x: f32) = "<SetWidget>b__9_5";
            inst fn _SetWidget_b__9_6() -> f32 = "<SetWidget>b__9_6";
            inst fn _SetWidget_b__9_7(x: f32) = "<SetWidget>b__9_7";
            inst fn _SetupSettings_b__11_0() -> f32 = "<SetupSettings>b__11_0";
            inst fn _SetupSettings_b__11_1() -> f32 = "<SetupSettings>b__11_1";
            inst fn _SetupSettings_b__11_2() -> f32 = "<SetupSettings>b__11_2";
            inst fn _ctor() = ".ctor";
        }
    }
}
