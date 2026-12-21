use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WWWForm")]
cordl_type! {
    #[il2cpp("UnityEngine", "WWWForm", feature = "UnityEngine+WWWForm")]
    class WWWForm: __il::Il2CppObject {
        methods {
            static fn get_DefaultEncoding() -> __il::Gc<crate::System::Text::Encoding>;
        }
    }
}
