use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacter")]
cordl_type! {
    #[il2cpp("", "BTSCharacter", feature = "BTSCharacter")]
    class BTSCharacter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _characterName: __il::Gc<__il::Il2CppString>,
            pub _animator: __il::Gc<crate::UnityEngine::Animator>,
            pub _btsCharacterMaterialSwitcher: __il::Gc<crate::GlobalNamespace::BTSCharacterMaterialSwitcher>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _headTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            ctor fn New();
            inst fn SetAlternativeAnimationAndMaterial(animation: __il::Gc<crate::UnityEngine::AnimationClip>, alternativeMaterialOn: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_animator() -> __il::Gc<crate::UnityEngine::Animator>;
            inst fn get_characterName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_headTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_materialPropertyBlockController() -> __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>;
        }
    }
}
