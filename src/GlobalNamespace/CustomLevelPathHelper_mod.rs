use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomLevelPathHelper")]
cordl_type! {
    #[il2cpp("", "CustomLevelPathHelper", feature = "CustomLevelPathHelper")]
    class CustomLevelPathHelper: __il::Il2CppObject {
        consts {
            kStandardLevelInfoFilename: &'static str = "Info.dat";
        }
        methods {
            static fn IsHiddenDirectory(beatmapDirectory: __il::Gc<crate::System::IO::DirectoryInfo>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
