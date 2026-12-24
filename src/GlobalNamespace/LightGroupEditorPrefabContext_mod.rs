use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupEditorPrefabContext")]
cordl_type! {
    #[il2cpp("", "LightGroupEditorPrefabContext", feature = "LightGroupEditorPrefabContext")]
    class LightGroupEditorPrefabContext: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub lightGroups: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
