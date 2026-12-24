use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+CommandEventBase_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "CommandEventBase`1", feature = "UnityEngine+UIElements+CommandEventBase_1")]
    class CommandEventBase_1<T>: crate::UnityEngine::UIElements::EventBase_1<T>, contract = CommandEventBase_1_Methods {
        fields {
            pub m_CommandName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn Dispatch(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            static fn GetPooled_Event0(systemEvent: __il::Gc<crate::UnityEngine::Event>) -> T = "GetPooled";
            static fn GetPooled_Il2CppString1(commandName: __il::Gc<__il::Il2CppString>) -> T = "GetPooled";
            virtual(13) fn Init();
            inst fn LocalInit();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_commandName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
