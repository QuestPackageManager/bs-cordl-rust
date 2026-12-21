use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetGarbageCollectorModeConsoleCommand")]
cordl_type! {
    #[il2cpp("", "SetGarbageCollectorModeConsoleCommand", feature = "SetGarbageCollectorModeConsoleCommand")]
    class SetGarbageCollectorModeConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _mode: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<crate::UnityEngine::Scripting::GarbageCollector_Mode>>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
