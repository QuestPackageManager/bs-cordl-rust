use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PlayerPrefsException")]
cordl_type! {
    #[il2cpp("UnityEngine", "PlayerPrefsException", feature = "UnityEngine+PlayerPrefsException")]
    class PlayerPrefsException: crate::System::Exception {
        methods {
            ctor fn New(error: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(error: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
