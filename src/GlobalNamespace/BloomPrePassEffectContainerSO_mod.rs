use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassEffectContainerSO")]
cordl_type! {
    #[il2cpp("", "BloomPrePassEffectContainerSO", feature = "BloomPrePassEffectContainerSO")]
    class BloomPrePassEffectContainerSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _bloomPrePassEffect: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
        }
        methods {
            inst fn Init(bloomPrePassEffect: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bloomPrePassEffect() -> __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>;
        }
    }
}
