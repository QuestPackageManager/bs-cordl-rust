use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GameSettings+ControllerProfilesSaveData")]
cordl_type! {
    #[il2cpp("BeatSaber.GameSettings", "ControllerProfilesSaveData", feature = "BeatSaber+GameSettings+ControllerProfilesSaveData")]
    class ControllerProfilesSaveData: __il::Il2CppObject {
        fields {
            pub version: i32,
            pub profiles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>>>,
        }
        methods {
            ctor fn New(profiles: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>>>);
            inst fn _ctor(profiles: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::BeatSaber::GameSettings::ControllerProfileSaveData>>>) = ".ctor";
        }
    }
}
