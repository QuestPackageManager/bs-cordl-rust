use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RecordingConverter")]
cordl_type! {
    #[il2cpp("", "RecordingConverter", feature = "RecordingConverter")]
    class RecordingConverter: __il::Il2CppObject {
        fields {
            pub _logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>,
        }
        methods {
            ctor fn New(logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>);
            inst fn SaveToOldFormat(path: __il::Gc<__il::Il2CppString>, data: __il::Gc<crate::GlobalNamespace::PosesRecordingData>);
            inst fn _ctor(logger: __il::Gc<crate::GlobalNamespace::IBeatSaberLogger>) = ".ctor";
        }
    }
}
