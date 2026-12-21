use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GetLevelIdsConsoleCommand")]
cordl_type! {
    #[il2cpp("", "GetLevelIdsConsoleCommand", feature = "GetLevelIdsConsoleCommand")]
    class GetLevelIdsConsoleCommand: crate::GlobalNamespace::ConsoleCommandBase {
        fields {
            pub _songRunningHelper: __il::Gc<crate::GlobalNamespace::SongRunningHelper>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _packId: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(6) fn Initialize();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
