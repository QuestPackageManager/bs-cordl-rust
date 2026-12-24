use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UI+DebugUIHandlerVector4")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UI", "DebugUIHandlerVector4", feature = "UnityEngine+Rendering+UI+DebugUIHandlerVector4")]
    class DebugUIHandlerVector4: crate::UnityEngine::Rendering::UI::DebugUIHandlerWidget, marker = UnityObject {
        fields {
            pub nameLabel: __il::Gc<crate::UnityEngine::UI::Text>,
            pub valueToggle: __il::Gc<crate::UnityEngine::Rendering::UI::UIFoldout>,
            pub fieldX: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub fieldY: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub fieldZ: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub fieldW: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>,
            pub m_Field: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Vector4Field>,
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
            inst fn SetValue(v: f32, x: bool, y: bool, z: bool, w: bool);
            virtual(5) fn SetWidget(widget: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>);
            inst fn SetupSettings(field: __il::Gc<crate::UnityEngine::Rendering::UI::DebugUIHandlerIndirectFloatField>);
            inst fn _SetWidget_b__8_0() -> f32 = "<SetWidget>b__8_0";
            inst fn _SetWidget_b__8_1(x: f32) = "<SetWidget>b__8_1";
            inst fn _SetWidget_b__8_2() -> f32 = "<SetWidget>b__8_2";
            inst fn _SetWidget_b__8_3(x: f32) = "<SetWidget>b__8_3";
            inst fn _SetWidget_b__8_4() -> f32 = "<SetWidget>b__8_4";
            inst fn _SetWidget_b__8_5(x: f32) = "<SetWidget>b__8_5";
            inst fn _SetWidget_b__8_6() -> f32 = "<SetWidget>b__8_6";
            inst fn _SetWidget_b__8_7(x: f32) = "<SetWidget>b__8_7";
            inst fn _SetupSettings_b__10_0() -> f32 = "<SetupSettings>b__10_0";
            inst fn _SetupSettings_b__10_1() -> f32 = "<SetupSettings>b__10_1";
            inst fn _SetupSettings_b__10_2() -> f32 = "<SetupSettings>b__10_2";
            inst fn _ctor() = ".ctor";
        }
    }
}
