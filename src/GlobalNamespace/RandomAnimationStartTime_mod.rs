use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_RandomAnimationStartTime")]
cordl_type! {
    #[il2cpp("", "RandomAnimationStartTime", feature = "RandomAnimationStartTime")]
    class RandomAnimationStartTime: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _animation: __il::Gc<crate::UnityEngine::Animation>,
            pub _random: __il::Gc<crate::GlobalNamespace::IRandom>,
        }
        methods {
            ctor fn New();
            inst fn PlayAnimation();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
