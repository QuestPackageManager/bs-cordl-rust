use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MakeRunEnvFileCommand")]
cordl_type! {
    #[il2cpp("", "MakeRunEnvFileCommand", feature = "MakeRunEnvFileCommand")]
    class MakeRunEnvFileCommand: crate::GlobalNamespace::MakeRunsongFileBaseCommand {
        fields {
            pub _envId: __il::Gc<crate::GlobalNamespace::RequiredArgument_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn GetAllEnvironmentsSongsFromPack(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, characteristic: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>>>;
            ctor fn New();
            virtual(11) fn TryGetLevelsToPlay(desiredNumberOfLevels: i32, characteristic: __il::Gc<__il::Il2CppString>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, messages: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ConsoleMessage>>>, levelsToPlay: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(7) fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_description() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
