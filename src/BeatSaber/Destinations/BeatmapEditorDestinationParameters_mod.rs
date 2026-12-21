use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+BeatmapEditorDestinationParameters")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "BeatmapEditorDestinationParameters", feature = "BeatSaber+Destinations+BeatmapEditorDestinationParameters")]
    class BeatmapEditorDestinationParameters: __il::Il2CppObject {
        fields {
            pub projectPath: __il::Gc<__il::Il2CppString>,
            pub ignoreTempFolder: bool,
            pub startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString__cordl_bool_Nullable_1_1(projectPath: __il::Gc<__il::Il2CppString>, ignoreTempFolder: bool, startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_Nullable_1_1(projectPath: __il::Gc<__il::Il2CppString>, ignoreTempFolder: bool, startLevel: crate::System::Nullable_1<crate::System::ValueTuple_2<crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>>) = ".ctor";
        }
    }
}
