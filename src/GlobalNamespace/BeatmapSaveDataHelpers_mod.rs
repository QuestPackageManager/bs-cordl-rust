use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataHelpers")]
cordl_type! {
    #[il2cpp("", "BeatmapSaveDataHelpers", feature = "BeatmapSaveDataHelpers")]
    class BeatmapSaveDataHelpers: __il::Il2CppObject {
        types {
            #[cfg(feature = "BeatmapSaveDataHelpers+VersionSerializedData")]
            pub VersionSerializedData = crate::GlobalNamespace::BeatmapSaveDataHelpers_VersionSerializedData;
        }
        methods {
            static fn GetVersion(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Version>;
            static fn GetVersionAsync(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Version>>>;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapSaveDataHelpers+VersionSerializedData")]
cordl_type! {
    #[il2cpp("", "BeatmapSaveDataHelpers/VersionSerializedData", feature = "BeatmapSaveDataHelpers+VersionSerializedData")]
    class BeatmapSaveDataHelpers_VersionSerializedData: __il::Il2CppObject {
        fields {
            pub _version: __il::Gc<__il::Il2CppString>,
            pub version: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_v() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
