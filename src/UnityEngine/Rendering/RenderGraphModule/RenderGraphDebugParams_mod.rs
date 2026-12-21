use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphDebugParams", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugParams")]
    class RenderGraphDebugParams: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub m_DebugItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>,
            pub m_DebugPanel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>,
            pub clearRenderTargetsAtCreation: bool,
            pub clearRenderTargetsAtRelease: bool,
            pub disablePassCulling: bool,
            pub disablePassMerging: bool,
            pub immediateMode: bool,
            pub logFrameInformation: bool,
            pub logResources: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugParams+Strings")]
            pub Strings = crate::UnityEngine::Rendering::RenderGraphModule::RenderGraphDebugParams_Strings;
        }
        methods {
            inst fn GetWidgetList(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
            inst fn IsImmediateModeSupported() -> bool;
            ctor fn New();
            inst fn RegisterDebug(name: __il::Gc<__il::Il2CppString>, debugPanel: __il::Gc<crate::UnityEngine::Rendering::DebugUI_Panel>);
            inst fn Reset();
            inst fn ResetLogging();
            inst fn UnRegisterDebug(name: __il::Gc<__il::Il2CppString>);
            inst fn _GetWidgetList_b__14_0() -> bool = "<GetWidgetList>b__14_0";
            inst fn _GetWidgetList_b__14_1(value: bool) = "<GetWidgetList>b__14_1";
            inst fn _GetWidgetList_b__14_10(value: bool) = "<GetWidgetList>b__14_10";
            inst fn _GetWidgetList_b__14_11() -> bool = "<GetWidgetList>b__14_11";
            inst fn _GetWidgetList_b__14_12() = "<GetWidgetList>b__14_12";
            inst fn _GetWidgetList_b__14_13() = "<GetWidgetList>b__14_13";
            inst fn _GetWidgetList_b__14_2() -> bool = "<GetWidgetList>b__14_2";
            inst fn _GetWidgetList_b__14_3(value: bool) = "<GetWidgetList>b__14_3";
            inst fn _GetWidgetList_b__14_4() -> bool = "<GetWidgetList>b__14_4";
            inst fn _GetWidgetList_b__14_5(value: bool) = "<GetWidgetList>b__14_5";
            inst fn _GetWidgetList_b__14_6() -> bool = "<GetWidgetList>b__14_6";
            inst fn _GetWidgetList_b__14_7(value: bool) = "<GetWidgetList>b__14_7";
            inst fn _GetWidgetList_b__14_9() -> bool = "<GetWidgetList>b__14_9";
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_enableLogging() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugParams+Strings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphDebugParams/Strings", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphDebugParams+Strings")]
    class RenderGraphDebugParams_Strings: __il::Il2CppObject {}
}
