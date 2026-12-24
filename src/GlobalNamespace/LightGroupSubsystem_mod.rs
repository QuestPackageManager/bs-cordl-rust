use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupSubsystem")]
cordl_type! {
    #[il2cpp("", "LightGroupSubsystem", feature = "LightGroupSubsystem")]
    class LightGroupSubsystem: crate::UnityEngine::MonoBehaviour, contract = LightGroupSubsystem_Methods, marker = UnityObject {
        fields {
            pub _lightGroup: __il::Gc<crate::GlobalNamespace::LightGroup>,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_groupId() -> i32;
            inst fn get_lightGroup() -> __il::Gc<crate::GlobalNamespace::LightGroup>;
        }
    }
}
