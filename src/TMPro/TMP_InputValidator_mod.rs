use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_InputValidator")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputValidator", feature = "TMPro+TMP_InputValidator")]
    class TMP_InputValidator: crate::UnityEngine::ScriptableObject {
        methods {
            ctor fn New();
            virtual(4) fn Validate(text: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, pos: __il::ByRefMut<i32>, ch: char) -> char;
            inst fn _ctor() = ".ctor";
        }
    }
}
