use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlphabetScrollbarInfoBeatmapLevelHelper")]
cordl_type! {
    #[il2cpp("", "AlphabetScrollbarInfoBeatmapLevelHelper", feature = "AlphabetScrollbarInfoBeatmapLevelHelper")]
    class AlphabetScrollbarInfoBeatmapLevelHelper: __il::Il2CppObject {
        consts {
            kFirstAlphabet: &'static str = "A";
            kLastAlphabet: &'static str = "Z";
            kMaxCharactersCount: i32 = 28i32;
            kNonAlphabetChar: __il::Il2CppChar = __il::Il2CppChar('#' as u16);
        }
        methods {
            static fn CreateData(beatmapLevels: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, sortBeatmapLevels: bool, sortedBeatmapLevels: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>>) -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::AlphabetScrollInfo_Data>>>;
            static fn IsNumericOrSpecial(comparedChar: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
