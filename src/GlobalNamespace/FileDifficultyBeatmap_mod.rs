use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileDifficultyBeatmap")]
cordl_type! {
    #[il2cpp("", "FileDifficultyBeatmap", feature = "FileDifficultyBeatmap")]
    class FileDifficultyBeatmap: __il::Il2CppObject {
        fields {
            pub _beatmapPath: __il::Gc<__il::Il2CppString>,
            pub _lightshowPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetBeatmapString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetBeatmapStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn GetLightshowString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetLightshowStringAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New(beatmapPath: __il::Gc<__il::Il2CppString>, lightshowPath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(beatmapPath: __il::Gc<__il::Il2CppString>, lightshowPath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
