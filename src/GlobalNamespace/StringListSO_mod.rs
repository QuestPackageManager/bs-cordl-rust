use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StringListSO")]
cordl_type! {
    #[il2cpp("", "StringListSO", feature = "StringListSO")]
    class StringListSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _strings: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_strings() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
