use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineDebugDisplayStats"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineDebugDisplayStats", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineDebugDisplayStats")]
    class UniversalRenderPipelineDebugDisplayStats: crate::UnityEngine::Rendering::DebugDisplayStats_1<crate::UnityEngine::Rendering::Universal::URPProfileId> {
        fields {
            pub m_DebugFrameTiming: __il::Gc<crate::UnityEngine::Rendering::DebugFrameTiming>,
            pub m_RecordedSamplers: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::Universal::URPProfileId>>,
        }
        methods {
            virtual(5) fn DisableProfilingRecorders();
            virtual(4) fn EnableProfilingRecorders();
            ctor fn New();
            virtual(6) fn RegisterDebugUI(list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            virtual(7) fn Update();
            inst fn _RegisterDebugUI_b__4_0() -> bool = "<RegisterDebugUI>b__4_0";
            inst fn _RegisterDebugUI_b__4_1(value: bool) = "<RegisterDebugUI>b__4_1";
            inst fn _RegisterDebugUI_b__4_2() -> bool = "<RegisterDebugUI>b__4_2";
            inst fn _RegisterDebugUI_b__4_3(value: bool) = "<RegisterDebugUI>b__4_3";
            inst fn _ctor() = ".ctor";
        }
    }
}
