use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NamedPresetsSO")]
cordl_type! {
    #[il2cpp("", "NamedPresetsSO", feature = "NamedPresetsSO")]
    class NamedPresetsSO: crate::GlobalNamespace::PersistentScriptableObject, contract = NamedPresetsSO_Methods, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_namedPresets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::NamedPreset>>>;
        }
    }
}
