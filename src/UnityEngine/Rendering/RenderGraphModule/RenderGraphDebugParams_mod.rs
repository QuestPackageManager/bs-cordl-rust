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
            pub immediateMode: bool,
            pub enableLogging: bool,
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
            inst fn UnRegisterDebug(name: __il::Gc<__il::Il2CppString>);
            inst fn _GetWidgetList_b__11_0() -> bool = "<GetWidgetList>b__11_0";
            inst fn _GetWidgetList_b__11_1(value: bool) = "<GetWidgetList>b__11_1";
            inst fn _GetWidgetList_b__11_10(value: bool) = "<GetWidgetList>b__11_10";
            inst fn _GetWidgetList_b__11_11() = "<GetWidgetList>b__11_11";
            inst fn _GetWidgetList_b__11_12() = "<GetWidgetList>b__11_12";
            inst fn _GetWidgetList_b__11_2() -> bool = "<GetWidgetList>b__11_2";
            inst fn _GetWidgetList_b__11_3(value: bool) = "<GetWidgetList>b__11_3";
            inst fn _GetWidgetList_b__11_4() -> bool = "<GetWidgetList>b__11_4";
            inst fn _GetWidgetList_b__11_5(value: bool) = "<GetWidgetList>b__11_5";
            inst fn _GetWidgetList_b__11_6() -> bool = "<GetWidgetList>b__11_6";
            inst fn _GetWidgetList_b__11_7(value: bool) = "<GetWidgetList>b__11_7";
            inst fn _GetWidgetList_b__11_8() -> bool = "<GetWidgetList>b__11_8";
            inst fn _GetWidgetList_b__11_9() -> bool = "<GetWidgetList>b__11_9";
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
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
