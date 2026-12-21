use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LoadBeatmapLevelDataResult")]
cordl_type! {
    #[il2cpp("", "LoadBeatmapLevelDataResult", feature = "LoadBeatmapLevelDataResult")]
    struct LoadBeatmapLevelDataResult {
        fields {
            pub errorType: crate::System::Nullable_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult_ErrorType>,
            pub beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>,
        }
        types {
            #[cfg(feature = "LoadBeatmapLevelDataResult+ErrorType")]
            pub ErrorType = crate::GlobalNamespace::LoadBeatmapLevelDataResult_ErrorType;
        }
        methods {
            static fn FromValue(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>) -> crate::GlobalNamespace::LoadBeatmapLevelDataResult;
            static fn Success(beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>) -> crate::GlobalNamespace::LoadBeatmapLevelDataResult;
            inst fn _ctor(errorType: crate::System::Nullable_1<crate::GlobalNamespace::LoadBeatmapLevelDataResult_ErrorType>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>) = ".ctor";
            inst fn get_errorMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_isError() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_LoadBeatmapLevelDataResult+ErrorType")]
cordl_type! {
    #[il2cpp("", "LoadBeatmapLevelDataResult/ErrorType")]
    enum LoadBeatmapLevelDataResult_ErrorType: i32 {
        BeatmapLevelDataNotFound = 2i32,
        BeatmapLevelNotFoundInRepository = 0i32,
        BeatmapLevelNotOwned = 1i32,
    }
}
