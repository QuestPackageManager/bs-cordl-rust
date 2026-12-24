use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetAnimationPlayAutomatically")]
cordl_type! {
    #[il2cpp("", "SetAnimationPlayAutomatically", feature = "SetAnimationPlayAutomatically")]
    class SetAnimationPlayAutomatically: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animationToPlay: __il::Gc<crate::UnityEngine::Animation>,
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
        }
        methods {
            inst fn Init(determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDeterminismSet(isDeterministic: bool);
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
        }
    }
}
