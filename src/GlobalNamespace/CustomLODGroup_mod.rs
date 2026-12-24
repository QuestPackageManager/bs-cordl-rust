use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CustomLODGroup")]
cordl_type! {
    #[il2cpp("", "CustomLODGroup", feature = "CustomLODGroup")]
    class CustomLODGroup: crate::UnityEngine::MonoBehaviour, contract = CustomLODGroup_Methods, marker = UnityObject {
        fields {
            pub _levels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>,
            pub _activeLevel: i32,
        }
        consts {
            kHDLevel: i32 = 0i32;
            kLWLevel: i32 = 1i32;
            kLodPrefix: &'static str = "LOD";
        }
        methods {
            inst fn Awake();
            inst fn DetectLODs() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GameObject>>>;
            inst fn DisableAllLevels();
            inst fn GetActiveLevel() -> __il::Gc<crate::UnityEngine::GameObject>;
            abstract(4) fn GetStartupLevel() -> i32;
            ctor fn New();
            inst fn SetActiveLevel(level: i32);
            inst fn SetLevels(levels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GameObject>>>);
            inst fn ToggleLevel();
            inst fn _ctor() = ".ctor";
        }
    }
}
