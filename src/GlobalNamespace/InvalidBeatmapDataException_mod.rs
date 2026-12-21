use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InvalidBeatmapDataException")]
cordl_type! {
    #[il2cpp("", "InvalidBeatmapDataException", feature = "InvalidBeatmapDataException")]
    class InvalidBeatmapDataException: crate::System::Exception {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
