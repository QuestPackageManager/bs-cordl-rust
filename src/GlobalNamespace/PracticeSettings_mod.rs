use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PracticeSettings")]
cordl_type! {
    #[il2cpp("", "PracticeSettings", feature = "PracticeSettings")]
    class PracticeSettings: __il::Il2CppObject {
        fields {
            pub _startSongTime: f32,
            pub _songSpeedMul: f32,
            pub _startInAdvanceAndClearNotes: bool,
        }
        consts {
            kDelayBeforeStart: f32 = 1f32;
        }
        methods {
            ctor fn New_0();
            ctor fn New_PracticeSettings1(practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>);
            ctor fn New_f32_f32_2(startSongTime: f32, songSpeedMul: f32);
            inst fn ResetToDefault();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_PracticeSettings1(practiceSettings: __il::Gc<crate::GlobalNamespace::PracticeSettings>) = ".ctor";
            inst fn _ctor_f32_f32_2(startSongTime: f32, songSpeedMul: f32) = ".ctor";
            static fn get_defaultPracticeSettings() -> __il::Gc<crate::GlobalNamespace::PracticeSettings>;
            inst fn get_songSpeedMul() -> f32;
            inst fn get_startInAdvanceAndClearNotes() -> bool;
            inst fn get_startSongTime() -> f32;
            inst fn set_songSpeedMul(value: f32);
            inst fn set_startInAdvanceAndClearNotes(value: bool);
            inst fn set_startSongTime(value: f32);
        }
    }
}
