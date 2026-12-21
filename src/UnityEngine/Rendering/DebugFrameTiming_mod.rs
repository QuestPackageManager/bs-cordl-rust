use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugFrameTiming")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugFrameTiming", feature = "UnityEngine+Rendering+DebugFrameTiming")]
    class DebugFrameTiming: __il::Il2CppObject {
        fields {
            pub m_FrameHistory: __il::Gc<crate::UnityEngine::Rendering::FrameTimeSampleHistory>,
            pub m_BottleneckHistory: __il::Gc<crate::UnityEngine::Rendering::BottleneckHistory>,
            pub _bottleneckHistorySize_k__BackingField: i32,
            pub _sampleHistorySize_k__BackingField: i32,
            pub m_Timing: __il::Gc<__il::Il2CppArray<crate::UnityEngine::FrameTiming>>,
            pub m_Sample: crate::UnityEngine::Rendering::FrameTimeSample,
        }
        consts {
            k_FpsFormatString: &'static str = "{0:F1}";
            k_MsFormatString: &'static str = "{0:F2}ms";
            k_RefreshRate: f32 = 0.2f32;
        }
        methods {
            ctor fn New();
            inst fn RegisterDebugUI(list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>);
            inst fn Reset();
            inst fn UpdateFrameTiming();
            inst fn _RegisterDebugUI_b__17_0() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_0";
            inst fn _RegisterDebugUI_b__17_1() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_1";
            inst fn _RegisterDebugUI_b__17_10() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_10";
            inst fn _RegisterDebugUI_b__17_11() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_11";
            inst fn _RegisterDebugUI_b__17_12() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_12";
            inst fn _RegisterDebugUI_b__17_13() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_13";
            inst fn _RegisterDebugUI_b__17_14() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_14";
            inst fn _RegisterDebugUI_b__17_15() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_15";
            inst fn _RegisterDebugUI_b__17_16() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_16";
            inst fn _RegisterDebugUI_b__17_17() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_17";
            inst fn _RegisterDebugUI_b__17_18() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_18";
            inst fn _RegisterDebugUI_b__17_19() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_19";
            inst fn _RegisterDebugUI_b__17_2() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_2";
            inst fn _RegisterDebugUI_b__17_20() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_20";
            inst fn _RegisterDebugUI_b__17_21() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_21";
            inst fn _RegisterDebugUI_b__17_3() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_3";
            inst fn _RegisterDebugUI_b__17_4() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_4";
            inst fn _RegisterDebugUI_b__17_5() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_5";
            inst fn _RegisterDebugUI_b__17_6() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_6";
            inst fn _RegisterDebugUI_b__17_7() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_7";
            inst fn _RegisterDebugUI_b__17_8() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_8";
            inst fn _RegisterDebugUI_b__17_9() -> __il::Gc<__il::Il2CppObject> = "<RegisterDebugUI>b__17_9";
            inst fn _ctor() = ".ctor";
            inst fn get_bottleneckHistorySize() -> i32;
            inst fn get_sampleHistorySize() -> i32;
            inst fn set_bottleneckHistorySize(value: i32);
            inst fn set_sampleHistorySize(value: i32);
        }
    }
}
