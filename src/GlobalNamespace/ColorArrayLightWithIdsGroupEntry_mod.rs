use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ColorArrayLightWithIdsGroupEntry")]
cordl_type! {
    #[il2cpp("", "ColorArrayLightWithIdsGroupEntry", feature = "ColorArrayLightWithIdsGroupEntry")]
    class ColorArrayLightWithIdsGroupEntry: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _colorArrayLightWithIds: __il::Gc<crate::GlobalNamespace::ColorArrayLightWithIds>,
            pub _lightGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
            pub _excludedLightIds: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_lightGroups() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>;
        }
    }
}
