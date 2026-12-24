use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_InputValidator")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_InputValidator", feature = "TMPro+TMP_InputValidator")]
    class TMP_InputValidator: crate::UnityEngine::ScriptableObject, contract = TMP_InputValidator_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            abstract(4) fn Validate(text: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, pos: __il::ByRefMut<i32>, ch: __il::Il2CppChar) -> __il::Il2CppChar;
            inst fn _ctor() = ".ctor";
        }
    }
}
