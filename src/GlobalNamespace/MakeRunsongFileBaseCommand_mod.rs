use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MakeRunsongFileBaseCommand")]
cordl_type! {
    #[il2cpp("", "MakeRunsongFileBaseCommand", feature = "MakeRunsongFileBaseCommand")]
    class MakeRunsongFileBaseCommand: crate::GlobalNamespace::ConsoleCommandBase, contract = MakeRunsongFileBaseCommand_Methods {
        fields {
            pub _songRunningHelper: __il::Gc<crate::GlobalNamespace::SongRunningHelper>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _filePath: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _difficulty: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<crate::GlobalNamespace::BeatmapDifficulty>>,
            pub _characteristic: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<__il::Gc<__il::Il2CppString>>>,
            pub _maxNumberOfLevels: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<i32>>,
            pub _exec: __il::Gc<crate::GlobalNamespace::OptionalArgument_1<bool>>,
        }
        methods {
            inst fn CollectFirstNLongestLevels(fromLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, numberOfLevels: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
            virtual(9) fn ExecuteAsync(messages: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn GenerateCommandFile(messages: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>>, levelsToPlay: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>) -> bool;
            ctor fn New();
            inst fn TryGetLevelCharacteristic(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, characteristic: __il::Gc<__il::Il2CppString>, characteristicEnum: __il::ByRefMut<crate::GlobalNamespace::BeatmapCharacteristic>) -> bool;
            abstract(11) fn TryGetLevelsToPlay(desiredNumberOfLevels: i32, characteristic: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, messages: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>>, levelsToPlay: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_AllowsUnknownArguments() -> bool;
        }
    }
}
