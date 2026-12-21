use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GetPackIdsConsoleCommand")]
cordl_type! {
    #[il2cpp("", "GetPackIdsConsoleCommand", feature = "GetPackIdsConsoleCommand")]
    class GetPackIdsConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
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
