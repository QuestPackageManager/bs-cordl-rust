use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RenderGraphLogger")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RenderGraphLogger", feature = "UnityEngine+Rendering+RenderGraphModule+RenderGraphLogger")]
    class RenderGraphLogger: __il::Il2CppObject {
        fields {
            pub m_LogMap: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Text::StringBuilder>>>,
            pub m_CurrentBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub m_CurrentIndentation: i32,
        }
        methods {
            inst fn DecrementIndentation(value: i32);
            inst fn GetAllLogs() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLog(logName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn IncrementIndentation(value: i32);
            inst fn Initialize(logName: __il::Gc<__il::Il2CppString>);
            inst fn LogLine(format: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
